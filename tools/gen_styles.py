#!/usr/bin/env python3
"""Generates flatlaf-core/src/ui/styles.rs from the @Styleable fields of the Java sources.

usage: gen_styles.py <flatlaf checkout> > flatlaf-core/src/ui/styles.rs
"""
import re, sys, pathlib

root = pathlib.Path(sys.argv[1])
base = root / 'flatlaf-core/src/main/java/com/formdev/flatlaf'

TYPES = {'int': 'i32', 'float': 'f32', 'boolean': 'bool', 'Boolean': 'Option<bool>', 'Integer': 'Option<i32>',
         'Float': 'Option<f32>', 'Color': 'Option<UIColor>', 'String': 'Option<String>', 'Insets': 'Option<Insets>',
         'Dimension': 'Option<Dimension>', 'Font': 'Option<Font>', 'Icon': 'Option<Rc<dyn Icon>>'}
DEFAULTS = {'int': '0', 'float': '0.0', 'boolean': 'false'}
GETTERS = {'getInt': 'get_int', 'getColor': 'get_ui_color', 'getBoolean': 'get_bool', 'getString': 'get_string',
           'getInsets': 'get_insets', 'getDimension': 'get_dimension', 'getFont': 'get_font', 'getIcon': 'get_icon'}

# initializers that are too complex to translate: (class, field) -> rust expression
OVERRIDES = {
    ('FlatBorder', 'outline'): 'None', ('FlatBorder', 'outlineColor'): 'None',
    ('FlatDropShadowBorder', 'shadowColor'): 'None', ('FlatDropShadowBorder', 'shadowOpacity'): '0.5',
    ('FlatRoundBorder', 'roundRect'): 'None', ('FlatTextBorder', 'roundRect'): 'None',
    ('FlatScrollBarUI', 'allowsAbsolutePositioning'): 'false',
    ('FlatTextFieldUI', 'leadingIcon'): 'None', ('FlatTextFieldUI', 'trailingIcon'): 'None',
    ('FlatTabbedPaneUI', 'tabIconPlacement'): 'crate::swing::constants::LEADING',
}


def snake(n):
    return re.sub(r'([A-Z])', lambda m: '_' + m.group(1).lower(), n)


def split_args(s):
    out, depth, cur, q = [], 0, '', False
    for ch in s:
        if ch == '"':
            q = not q
        if not q:
            if ch in '([{': depth += 1
            if ch in ')]}': depth -= 1
            if ch == ',' and depth == 0:
                out.append(cur.strip()); cur = ''; continue
        cur += ch
    if cur.strip(): out.append(cur.strip())
    return out


def tr_key(k):
    k = k.strip()
    m = re.fullmatch(r'"([^"]*)"', k)
    if m: return '"%s"' % m.group(1)
    m = re.fullmatch(r'(?:prefix|getPropertyPrefix\(\))\s*\+\s*"([^"]*)"', k)
    if m: return '&format!("{}%s", prefix)' % m.group(1)
    return None


def tr(e, jtype, fields):
    e = e.strip()
    if jtype == 'float':
        m = re.fullmatch(r'(-?[\d.]+)f?', e)
        if m:
            v = m.group(1)
            return v if '.' in v else v + '.0'
        if e == 'Float.MIN_VALUE': return 'f32::MIN_POSITIVE'
    if re.fullmatch(r'-?\d+|true|false', e): return e
    if e in fields: return snake(e) if TYPES[fields[e]] in ('i32', 'f32', 'bool') else snake(e) + '.clone()'
    m = re.fullmatch(r'UIManager\.(\w+)\((.*)\)', e, re.S)
    if m and m.group(1) in GETTERS and tr_key(m.group(2)):
        r = 'ui_manager::%s(%s)' % (GETTERS[m.group(1)], tr_key(m.group(2)))
        return r + ' as f32' if jtype == 'float' and m.group(1) == 'getInt' else r
    m = re.fullmatch(r'(?:FlatUIUtils\.)?(getUI\w+|getUIInt|getUIFloat|getUIColor)\((.*)\)', e, re.S)
    if m:
        a = split_args(m.group(2)); k = tr_key(a[0]); f = m.group(1)
        if k and len(a) == 2 and a[1] == 'style' and f == 'getUIColor':
            return 'styled_color(%s, style.as_deref())' % k
        if k and len(a) == 3 and a[2] == 'style' and f == 'getUIFloat':
            return 'styled_float(%s, %s, style.as_deref())' % (k, tr(a[1], 'float', fields))
        if k and len(a) == 2:
            if f == 'getUIColor':
                k2 = tr_key(a[1])
                return 'ui_manager::get_ui_color(%s).or_else(|| %s)' % (k, 'ui_manager::get_ui_color(%s)' % k2 if k2 else tr(a[1], 'Color', fields))
            d = tr(a[1], {'getUIInt': 'int', 'getUIFloat': 'float', 'getUIBoolean': 'boolean'}.get(f), fields)
            fn = {'getUIInt': 'get_int_or', 'getUIFloat': 'get_float_or', 'getUIBoolean': 'get_bool_or'}.get(f)
            if d and fn: return 'ui_manager::%s(%s, %s)' % (fn, k, d)
    if e == 'null': return 'None'
    return None


def strip_comments(s):
    s = re.sub(r'/\*.*?\*/', '', s, flags=re.S)
    return re.sub(r'(^|\s)//[^\n]*', r'\1', s)


def gen(path, problems):
    src = strip_comments(path.read_text())
    cls = path.stem
    # cut nested classes with own styleable fields? (none in FlatLaf core)
    dot_re = re.compile(r'@Styleable(\(([^)]*)\))?\s+(?:protected|private|public)?\s*(?:final\s+)?([\w<>]+)\s+(\w+)\s*(?:=\s*(.*?))?;', re.S)
    fields, order = {}, []
    for m in dot_re.finditer(src):
        opts, t, n, init = m.group(2) or '', m.group(3), m.group(4), m.group(5)
        key = n
        if re.search(r'dot\s*=\s*true', opts):
            key = re.sub(r'^([a-z0-9]+)([A-Z])', lambda x: x.group(1) + '.' + x.group(2).lower(), n)
        jt = re.search(r'type\s*=\s*(\w+)\.class', opts)
        fields[n] = t
        order.append((key, n, t, init, jt.group(1) if jt else None))
    icon_keys = re.findall(r'@StyleableField\(\s*cls\s*=\s*FlatAbstractIcon\.class,\s*key\s*=\s*"(\w+)"(?:,\s*fieldName\s*=\s*"(\w+)")?', src)
    if not order and not icon_keys: return None
    lines, uses_prefix, uses_style = [], False, False
    seen = {}
    for key, n, t, init, jt in order:
        if jt == 'String':
            t = 'String'
        if (cls, n) in OVERRIDES:
            e = OVERRIDES[(cls, n)]
        else:
            if init is None:
                # assignment in installDefaults() or constructor
                m = re.search(r'(?<![\w.])%s = ([^;]*);' % n, src)
                cand = m.group(1) if m else None
                gs = re.search(r'UIManager\.getString\(\s*("[^"]*")', cand or '')
                if jt == 'String' and gs or (gs and ', l )' in cand):
                    e = 'ui_manager::get_string(%s)' % gs.group(1)
                else:
                    e = tr(cand, t, seen) if cand else None
                if cand and e is None and cand.strip() not in ('null',) and not re.match(r'\((Color|String|Boolean|Insets)\) value', cand):
                    problems.append((cls, n, cand))
            else:
                e = tr(init, t, seen)
                if e is None: problems.append((cls, n, init))
            if e is None: e = DEFAULTS.get(t, 'None')
        uses_prefix |= 'prefix)' in e
        uses_style |= 'style.as_deref()' in e
        seen[n] = t
        lines.append('        "%s" %s: %s = %s,' % (key, snake(n), TYPES[t], e))
    for key, fn in icon_keys:
        f = snake(fn or key)
        if f == 'color':
            lines.append('        "%s" color: Option<UIColor> = None,' % key)
        else:
            lines.append('        "%s" %s: f32 = %s,' % (key, f, '1.0' if f == 'scale' else '0.0'))
    params = []
    if uses_prefix: params.append('prefix: &str')
    if uses_style: params.append('style: Option<String>')
    return 'style_fields! {\n    pub struct %sStyle%s {\n%s\n    }\n}\n' % (cls, '(%s)' % ', '.join(params) if params else '', '\n'.join(lines))


out, problems = [], []
for d in ('icons', 'ui'):
    for p in sorted((base / d).glob('*.java')):
        r = gen(p, problems)
        if r: out.append(r)
for p in problems:
    print('PROBLEM', p, file=sys.stderr)
print('''//! Styleable fields of UI delegates, borders and icons.
//!
//! GENERATED by `tools/gen_styles.py` from the `@Styleable` fields of FlatLaf - do not edit.
#![allow(unused_imports, unused_variables)]

use std::rc::Rc;

use crate::defaults::ui_manager;
use crate::defaults::value::UIColor;
use crate::icons::{styled_color, styled_float, Icon};
use crate::style_fields;
use crate::util::font::Font;
use crate::util::geom::{Dimension, Insets};
''')
print('\n'.join(out))
