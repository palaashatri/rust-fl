#!/usr/bin/env python3
"""Converts the JFlex grammars of RSyntaxTextArea to Rust.

Usage: convert_flex.py <RSyntaxTextArea/src/main/java/org/fife/ui/rsyntaxtextarea/modes> <flatlaf-rsyntaxtextarea/src/modes>

The regular expressions are converted to the syntax of the crate `regex-automata`, and the Java code of the actions
(a small subset of Java) is translated to Rust functions that work with `Lexer`.
"""
import glob
import os
import re
import sys

# ---------------------------------------------------------------- Java to Rust

TOKEN = re.compile(r'''\s+|//[^\n]*|/\*.*?\*/|(?P<num>0x[0-9a-fA-F]+|\d+)|(?P<chr>'(?:\\u[0-9a-fA-F]{4}|\\.|[^'\\])')|(?P<str>"(?:\\.|[^"\\])*")
|(?P<id>[A-Za-z_]\w*)|(?P<op>>>>|<<=|>>=|<<|>>|&&|\|\||==|!=|<=|>=|\+\+|--|\+=|-=|\*=|\|=|&=|[-+*/%&|^!~<>=?:;,.(){}\[\]@])''', re.S | re.X)

TYPES = {'int': 'i32', 'boolean': 'bool', 'char': 'char', 'String': 'String', 'Token': 'Option<LexToken>'}
BASE_FIELDS = {'zzStartRead': 'l.start_read', 'zzMarkedPos': 'l.marked', 'zzCurrentPos': 'l.current', 'zzEndRead': 'l.end_read', 'zzLexicalState': 'l.state', 'start': 'l.start', 'zzPushbackPos': 'l.pushback'}
STACKS = {'varDepths'}


def snake(name):
    if name.upper() == name and len(name) > 1:
        return name
    s = re.sub(r'(?<=[a-z0-9])([A-Z])', r'_\1', name).lower()
    return {'type': 'typ', 'match': 'mat', 'in': 'inp'}.get(s, s)


class Java:
    """Parses statements and creates Rust code."""

    def __init__(self, code, ctx, params=()):
        self.toks = []
        i = 0
        while i < len(code):
            m = TOKEN.match(code, i)
            if not m:
                raise SyntaxError(f'{ctx["name"]}: {code[i:i + 60]!r}')
            i = m.end()
            if m.lastgroup:
                self.toks.append((m.lastgroup, m.group(m.lastgroup)))
        self.i = 0
        self.ctx = ctx
        self.locals = dict(params)
        self.breaks = []  # labels of the switch statements and loops around the current statement
        self.labels = 0

    def peek(self, k=0):
        return self.toks[self.i + k][1] if self.i + k < len(self.toks) else ''

    def kind(self, k=0):
        return self.toks[self.i + k][0] if self.i + k < len(self.toks) else ''

    def next(self, expected=None):
        t = self.peek()
        if expected is not None and t != expected:
            raise SyntaxError(f'{self.ctx["name"]}: expected {expected}, found {self.toks[self.i:self.i + 8]}')
        self.i += 1
        return t

    # statements: every method returns a list of lines

    def block_or_statement(self):
        if self.peek() == '{':
            self.next()
            saved = dict(self.locals)
            out = self.statements('}')
            self.next('}')
            self.locals = saved
            return out
        return self.statement()

    def statements(self, *ends):
        out = []
        while self.peek() and self.peek() not in ends:
            out += self.statement()
        return out

    def statement(self):
        t = self.peek()
        if t == ';':
            self.next()
            return []
        if t == '{':
            return ['{'] + self.block_or_statement() + ['}']
        if t == 'if':
            self.next()
            self.next('(')
            c = self.expr()
            self.next(')')
            out = [f'if {c} {{'] + self.block_or_statement() + ['}']
            if self.peek() == 'else':
                self.next()
                body = self.block_or_statement()
                out[-1] = '} else {'
                out += body + ['}']
            return out
        if t == 'while':
            self.next()
            self.next('(')
            c = self.expr()
            self.next(')')
            self.breaks.append(None)
            body = self.block_or_statement()
            self.breaks.pop()
            return [f'while {c} {{'] + body + ['}']
        if t == 'for':
            self.next()
            self.next('(')
            out = self.statement()
            c = self.expr()
            self.next(';')
            step = self.expr()
            self.next(')')
            self.breaks.append(None)
            body = self.block_or_statement()
            self.breaks.pop()
            return out + [f'while {c} {{'] + body + [step + ';', '}']
        if t == 'switch':
            return self.switch()
        if t == 'return':
            self.next()
            if self.peek() == ';':
                self.next()
                return ['return true;']
            e = self.expr()
            self.next(';')
            if e == 'FIRST_TOKEN':
                return ['return true;']
            return [f'return {e};']
        if t == 'break':
            self.next()
            self.next(';')
            label = self.breaks[-1]
            return ['break;' if label is None else f'BREAK {label}']
        if t in TYPES and self.kind(1) == 'id':
            typ = self.next()
            out = []
            while True:
                name = self.next()
                self.locals[name] = typ
                if self.peek() == '=':
                    self.next()
                    out.append(f'let mut {snake(name)}: {TYPES[typ]} = {self.expr()};')
                else:
                    zero = {'int': '0', 'boolean': 'false', 'char': "'\\0'"}[typ]
                    out.append(f'let mut {snake(name)}: {TYPES[typ]} = {zero};')
                if self.peek() != ',':
                    break
                self.next()
            self.next(';')
            return out
        e = self.expr()
        self.next(';')
        return [e.strip('()') + ';' if e.startswith('((') else e + ';']

    def switch(self):
        self.next('switch')
        self.next('(')
        value = self.expr()
        self.next(')')
        self.next('{')
        self.labels += 1
        label = f"'s{self.labels}"
        self.breaks.append(label)
        groups = []
        while self.peek() != '}':
            labels = []
            while self.peek() in ('case', 'default'):
                if self.next() == 'default':
                    labels.append('_')
                else:
                    labels.append(self.expr(no_colon=True))
                self.next(':')
            groups.append((labels, self.statements('case', 'default', '}')))
        self.next('}')
        self.breaks.pop()
        # statements without break continue with the next group
        for i in reversed(range(len(groups))):
            labels, body = groups[i]
            if body and body[-1] == 'BREAK ' + label:
                body = body[:-1]
            elif not (body and body[-1].startswith('return')) and i + 1 < len(groups):
                body = body + groups[i + 1][1]
            groups[i] = (labels, body)
        out = [f'match {value} {{']
        groups.sort(key=lambda g: '_' in g[0])
        for labels, body in groups:
            out += [f'{"_" if "_" in labels else " | ".join(labels)} => {{'] + body + ['}']
        if not any('_' in g[0] for g in groups):
            out.append('_ => {}')
        out.append('}')
        if any(l == 'BREAK ' + label for l in out):
            out = [label + ': {'] + [f'break {label};' if l == 'BREAK ' + label else l for l in out] + ['}']
        return out

    # expressions

    def expr(self, no_colon=False):
        left = self.binary(0)
        t = self.peek()
        if t == '?' and not no_colon:
            self.next()
            a = self.expr()
            self.next(':')
            b = self.expr()
            return f'(if {left} {{ {a} }} else {{ {b} }})'
        if t in ('=', '+=', '-=', '|=', '&='):
            self.next()
            right = self.expr()
            if left.startswith('v.var_depths'):
                return 'v.var_depths.clear()'
            if right.startswith('(') and right.endswith(')') and right.count('(') == 1:
                right = right[1:-1]
            if t == '=' and re.match(r'[a-z_.]+ = ', right):
                # a = b = c
                return f'{right};\n{left} = {right.split(" = ")[0]}'
            return f'{left} {t} {right}'
        return left

    LEVELS = [['||'], ['&&'], ['|'], ['^'], ['&'], ['==', '!='], ['<', '>', '<=', '>='], ['<<', '>>'], ['+', '-'], ['*', '/', '%']]

    def binary(self, level):
        if level == len(self.LEVELS):
            return self.unary()
        left = self.binary(level + 1)
        while self.peek() in self.LEVELS[level]:
            op = self.next()
            right = self.binary(level + 1)
            if re.match(r'\S+ [-+]= 1$', left):  # ++i < end
                left = f'{{ {left}; {left.split()[0]} }}'
            if right == 'null':
                left = {'FIRST_TOKEN': 'l.tokens.is_empty()', 'SECOND_TOKEN': '(l.tokens.len() == 1)', 'v.var_depths': 'false'}.get(left, f'{left}.is_none()')
                if op == '!=':
                    left = '!' + left
            elif level >= 2 and level not in (5, 6):
                left = f'({left} {op} {right})'
            elif level == 0:
                left = f'({left} {op} {right})'
            else:
                left = f'{left} {op} {right}'
        return left

    def unary(self):
        t = self.peek()
        if t == '!':
            self.next()
            return '!' + self.unary()
        if t == '-':
            self.next()
            return '-' + self.unary()
        if t == '~':
            self.next()
            return '!' + self.unary()
        if t in ('++', '--'):
            self.next()
            return f'{self.unary()} {t[0]}= 1'
        e = self.primary()
        while True:
            t = self.peek()
            if t == '.':
                self.next()
                name = self.next()
                e = self.call(e, name) if self.peek() == '(' else self.field(e, name)
            elif t == '[':
                self.next()
                i = self.expr()
                self.next(']')
                e = f'l.ch({i})' if e == 'BUFFER' else f'{e}[{i}]'
            elif t in ('++', '--'):
                self.next()
                return f'{e} {t[0]}= 1'
            else:
                return e

    def args(self):
        self.next('(')
        a = []
        while self.peek() != ')':
            a.append(self.expr())
            if self.peek() == ',':
                self.next()
        self.next(')')
        return a

    def primary(self):
        kind, t = self.toks[self.i]
        self.i += 1
        if kind == 'num':
            return t
        if kind == 'chr':
            return {"'\\f'": "'\\x0c'", "'\\b'": "'\\x08'", "'\"'": "'\"'"}.get(t, t)
        if kind == 'str':
            return t
        if t == '(':
            if self.peek() in TYPES and self.peek(1) == ')':
                typ = self.next()
                self.next(')')
                return f'({self.unary()} as {TYPES[typ]})'
            e = self.expr()
            self.next(')')
            return e if e.startswith('(') and e.endswith(')') and balanced(e) else f'({e})'
        if t == 'new':
            self.next()
            if self.peek() == '<':
                while self.next() != '>':
                    pass
            self.args()
            return 'NEW'
        if t in ('true', 'false', 'null'):
            return t
        if t in ('this', 'super'):
            self.next('.')
            t = self.next()
        if t in self.locals and self.peek() != '(':
            return snake(t)
        if self.peek() == '(':
            return self.call(None, t)
        if t in BASE_FIELDS:
            return BASE_FIELDS[t]
        if t == 'firstToken':
            return 'FIRST_TOKEN'
        if t == 'System':
            return t
        if t == 'JavaScriptTokenMaker':
            return t
        if t in ('zzBuffer', 'array'):
            return 'BUFFER'
        if t in ('s', 'Token', 'TokenTypes', 'RSyntaxUtilities', 'Character', 'TokenUtils', 'Boolean', 'text', 'VariableType'):
            return t
        if t in self.ctx['consts']:
            self.ctx['used'].add(t)
            return t
        if t in self.ctx['strings']:
            return t
        if t in self.ctx['states']:
            self.ctx['used'].add(t)
            return t
        if t in self.ctx['fields']:
            return 'v.' + snake(t)
        raise SyntaxError(f'{self.ctx["name"]}: unknown name {t}')

    def field(self, e, name):
        if e in ('Token', 'TokenTypes'):
            return f't::{name}'
        if e in ('s', 'text'):
            return {'offset': '0', 'count': 'l.len()'}[name]
        if e == 'Boolean':
            return name.lower()
        if e == 'VariableType':
            return name
        if e == 'System' and name == 'out':
            return 'SYSTEM_OUT'
        raise SyntaxError(f'{self.ctx["name"]}: field {e}.{name}')

    def call(self, e, name):
        a = self.args()
        if e is None:
            simple = {
                'addNullToken': 'l.add_null_token', 'yylength': 'l.length', 'yytext': 'l.text', 'yypushback': 'l.pushback', 'yycharat': 'l.char_at',
                'addHyperlinkToken': 'l.add_hyperlink', 'getNoTokensIdentifiedYet': 'l.tokens.is_empty', 'getLanguageIndex': 'l.language_index', 'setLanguageIndex': 'l.set_language_index',
            }
            if name == 'yybegin' and len(a) == 1:
                return f'l.state = {a[0]}'
            if name == 'addToken' and len(a) == 5:
                return f'add_token(l, {", ".join(a[1:4])})'
            if name == 'isJavaScriptCompatible':
                return f'is_javascript_compatible({a[0]})'
            if name == 'isE4xSupported':
                return 'is_e4x_supported()'
            if name == 'regexCanFollow':
                return f'regex_can_follow_{snake(self.ctx["name"])}(&{a[0]})'
            if name == 'createDelimiter':
                return f'create_delimiter({", ".join(a)})'
            if name == 'yybegin' and len(a) == 2 and 'yybegin' not in self.ctx['helpers']:
                return f'l.begin({a[0]}, {a[1]})'
            if name == 'addToken' and len(a) == 1:
                return f'l.add({a[0]})'
            if name == 'addToken' and len(a) == 2:
                return f'l.add_link({a[0]}, {a[1]})'
            if name == 'addToken' and len(a) == 3:
                return f'l.add_range({", ".join(a)})'
            if name == 'addEndToken':
                return f'l.add_end({a[0]})'
            if name in simple:
                return f'{simple[name]}({", ".join(a)})'
            if name in self.ctx['helpers']:
                return f'{snake(name)}{len(a)}({", ".join(["l", "v"] + a)})'
        elif e == 'v.var_depths':
            return {'push': f'v.var_depths.push({"".join(a)})', 'pop': 'v.var_depths.pop()', 'clear': 'v.var_depths.clear()', 'empty': 'v.var_depths.is_empty()', 'peek': 'v.var_depths.last().copied().unwrap_or(false)'}[name]
        elif e == 'JavaScriptTokenMaker':
            return f'is_javascript_compatible({a[0]})'
        elif e == 'SYSTEM_OUT':
            return '()'
        elif e in ('true', 'false') and name == 'equals':
            return a[0] if e == 'true' else '!' + a[0]
        elif e == 'FIRST_TOKEN' and name == 'getNextToken':
            return 'SECOND_TOKEN'
        elif e in self.ctx['strings'] and name == 'indexOf':
            return f'char_index({e}, {a[0]})'
        elif e == 'FIRST_TOKEN' and name == 'getLastNonCommentNonWhitespaceToken':
            return 'l.last_significant_token()'
        elif e == 'RSyntaxUtilities' and name == 'regexCanFollowInJavaScript':
            return f'regex_can_follow_in_java_script(&{a[0]})'
        elif e == 'RSyntaxUtilities' and name in ('isLetter', 'isDigit', 'isLetterOrDigit'):
            return {'isLetter': f'{a[0]}.is_ascii_alphabetic()', 'isDigit': f'{a[0]}.is_ascii_digit()', 'isLetterOrDigit': f'{a[0]}.is_ascii_alphanumeric()'}[name]
        elif e == 'TokenUtils' and name == 'isBlankOrAllWhiteSpace':
            return 'l.is_blank()'
        elif e == 'Character':
            return {'isWhitespace': f'{a[0]}.is_whitespace()', 'isLetterOrDigit': f'{a[0]}.is_alphanumeric()'}[name]
        elif e in ('l.text()',) or self.locals.get(e) == 'String' or e.startswith('v.delimiter') or e.startswith('"'):
            if name == 'length':
                return f'({e}.chars().count() as i32)'
            if name == 'indexOf':
                return f'char_index(&{e}, {a[0]})'
            if name == 'charAt':
                return f'{e}.chars().nth({a[0]} as usize).unwrap_or_default()'
            if name == 'equals':
                return f'{e} == {a[0]}'
            if name in ('startsWith', 'endsWith'):
                return f'{e}.{snake(name)}({a[0]})'
            if name == 'substring':
                return f'substring(&{e}, {", ".join(a)})'
            if name == 'trim':
                return f'{e}.trim().to_string()'
        raise SyntaxError(f'{self.ctx["name"]}: call {e}.{name}({a})')


def balanced(e):
    d = 0
    for i, c in enumerate(e):
        d += {'(': 1, ')': -1}.get(c, 0)
        if d == 0 and i < len(e) - 1:
            return False
    return True


def indent(lines, level):
    out = []
    for l in lines:
        for x in l.split('\n'):
            if x.startswith('}'):
                level -= 1
            out.append('    ' * level + x)
            if x.endswith('{'):
                level += 1
    return '\n'.join(out)


# ---------------------------------------------------------------- JFlex to regex

ESC = {'n': '\n', 't': '\t', 'f': '\f', 'r': '\r', 'b': '\b'}


def lit(c):
    if c == '\n':
        return r'\n'
    if c == '\t':
        return r'\t'
    if c == '\r':
        return r'\r'
    if c == '\f':
        return r'\x0c'
    if c == '\b':
        return r'\x08'
    if c == '\0':
        return r'\x00'
    if c in r'\.+*?()|[]{}^$#&-~/<>=!:,;%@"' + "'`":
        return '\\' + c if c in r'\.+*?()|[]{}^$#&-~' else c
    if c == ' ':
        return ' '
    return c if 32 < ord(c) < 127 else '\\u{%x}' % ord(c)


def escape_at(s, i):
    """Char of the escape sequence that starts after the backslash, and the next index."""
    c = s[i]
    if c == 'u':
        return chr(int(s[i + 1:i + 5], 16)), i + 5
    if c == 'x' and re.match(r'[0-9a-fA-F]{2}', s[i + 1:]):
        return chr(int(s[i + 1:i + 3], 16)), i + 3
    m = re.match(r'[0-3]?[0-7]?[0-7]', s[i:])
    if m:
        return chr(int(m.group(0), 8)), i + m.end()
    return ESC.get(c, c), i + 1


POSIX = {'letter': r'\p{L}', 'digit': r'\p{Nd}', 'jletter': r'\p{L}\p{Nl}\p{Sc}\p{Pc}',
         'jletterdigit': r'\p{L}\p{Nl}\p{Sc}\p{Pc}\p{Nd}\p{Mn}\p{Mc}\p{Cf}\x00-\x08\x0e-\x1b\x7f-\u{9f}', 'uppercase': r'\p{Lu}', 'lowercase': r'\p{Ll}'}


class Regex:
    def __init__(self, macros, ignore_case):
        self.macros = macros
        self.string = '(?i:' if ignore_case else '(?:'  # not for classes of chars

    def convert(self, s, i=0, rule=False):
        """Converts a regular expression. If `rule` is true, stops at the action. Returns text, lookahead and end index."""
        out = []
        look = None
        while i < len(s):
            c = s[i]
            if c == '"':
                i += 1
                t = ''
                while s[i] != '"':
                    if s[i] == '\\':
                        ch, i = escape_at(s, i + 1)
                    else:
                        ch, i = s[i], i + 1
                    t += lit(ch)
                i += 1
                out.append(f'{self.string}{t})' if len(t) > 1 or t.isalpha() and 'i' in self.string else t)
            elif c == '[':
                t, i = self.char_class(s, i)
                out.append(t)
            elif c == '{':
                m = re.match(r'\{(\w+)\}', s[i:])
                n = re.match(r'\{\s*\d+\s*(,\s*\d*\s*)?\}', s[i:])
                if n:
                    out.append(n.group(0))
                    i += n.end()
                elif m and m.group(1) in self.macros:
                    out.append(f'(?:{self.convert(self.macros[m.group(1)])[0]})')
                    i += m.end()
                elif rule:
                    break
                else:
                    raise SyntaxError(s[i:i + 40])
            elif c.isspace():
                i += 1
            elif s.startswith('/*', i):
                i = s.index('*/', i) + 2
            elif s.startswith('//', i) and rule:
                i = s.index('\n', i)
            elif c == '\\':
                ch, i = escape_at(s, i + 1)
                out.append(lit(ch))
            elif c == '.':
                out.append(r'[^\n]')
                i += 1
            elif c == '^':
                look = 'bol'
                i += 1
            elif c == '/':
                look = ''.join(out)
                i += 1
            elif c == '|' and rule and re.match(r'\|[ \t]*(//[^\n]*|/\*[^\n]*\*/[ \t]*)?\n', s[i:]) and self.is_new_rule(s, i):
                break
            elif c in '|()*+?':
                out.append(c)
                i += 1
            elif s.startswith('<<EOF>>', i):
                out.append('EOF')
                i += 7
            else:
                if c in '$!~':
                    raise SyntaxError('unsupported: ' + s[i:i + 40])
                out.append(lit(c))
                i += 1
        return ''.join(out), look, i

    @staticmethod
    def is_new_rule(s, i):
        d = 0  # in parentheses the expression is continued
        j = i - 1
        while j >= 0 and s[j] != '\n':
            j -= 1
        line = re.sub(r'"(\\.|[^"\\])*"|\[(\\.|[^\]\\])*\]|\\.', '', s[j + 1:i])
        return line.count('(') == line.count(')')

    def char_class(self, s, i):
        i += 1
        neg = ''
        out = []
        if s[i] == '^':
            neg = '^'
            i += 1
        while s[i] != ']':
            if s.startswith('[:', i) and re.match(r'\[:\w+:\]', s[i:]):
                m = re.match(r'\[:(\w+):\]', s[i:])
                out.append(POSIX[m.group(1)])
                i += m.end()
            elif s[i] == '"':
                raise SyntaxError('string in char class: ' + s[i - 20:i + 40])
            elif s[i] == '\\':
                ch, i = escape_at(s, i + 1)
                out.append(lit(ch))
            elif s[i] == '-' and out and s[i + 1] != ']':
                out.append('-')
                i += 1
            elif s[i] == '\n':
                raise SyntaxError('line break in char class')
            else:
                out.append(lit(s[i]))
                i += 1
        # predefined class outside of brackets: [:jletter:]
        m = re.match(r':(\w+):$', s[s.rindex('[', 0, i) + 1:i])
        if m and not neg and m.group(1) in POSIX:
            return f'[{POSIX[m.group(1)]}]', i + 1
        return f'[{neg}{"".join(out)}]', i + 1


# ---------------------------------------------------------------- grammars


def matching_brace(s, i):
    """Index after the closing brace of the block at `i`."""
    d = 0
    for m in re.compile(r"'(?:\\.|[^'\\])'|\"(?:\\.|[^\"\\])*\"|//[^\n]*|/\*.*?\*/|[{}]", re.S).finditer(s, i):
        if m.group(0) in '{}':
            d += 1 if m.group(0) == '{' else -1
            if d == 0:
                return m.end()
    raise SyntaxError('brace')


def convert(path):
    name = os.path.basename(path)[:-len('TokenMaker.flex')]
    src = open(path, encoding='utf8').read()
    java = open(path[:-5] + '.java', encoding='utf8').read()
    head, rules = re.split(r'^%%[ \t]*$', src, flags=re.M)[1:3]
    code = re.search(r'^%\{(.*?)^%\}', head, re.S | re.M).group(1)
    head = re.sub(r'^%\{.*?^%\}', '', head, flags=re.S | re.M)
    head = re.sub(r'(?m)^\s*/\*.*?\*/', '', head, flags=re.S)

    macros = {}
    for m in re.finditer(r'(?m)^(\w+)[ \t]*=((?:[^\n]|\n(?=[ \t]+\S)(?![ \t]*\w+[ \t]*=))*)', head):
        macros[m.group(1)] = re.sub(r'(?<=[\s)])//[^\n]*$', '', m.group(2))
    names = ['YYINITIAL'] + [n for l in re.findall(r'(?m)^%state[ \t]+(.*)$', head) for n in re.split(r'[\s,]+', l.strip())]
    # same numbers as in Java
    states = {}
    for n in names:
        states[n] = int(re.search(r'public static final int %s = (\d+);' % n, java).group(1))

    clean = re.sub(r'/\*.*?\*/', '', code, flags=re.S)
    clean = re.sub(r'(?m)(^|(?<=[;{}\s]))//[^\n]*', '', clean)
    consts = dict(re.findall(r'static final int (\w+)\s*=\s*([^;]+);', clean))
    fields = {n: t for t, n in re.findall(r'(?m)^\s*private (?:static )?(\w+(?:<\w+>)?) (\w+)(?:\s*=[^;]*)?;', clean)}
    ctx = {'name': name, 'consts': consts, 'states': states, 'fields': fields, 'helpers': set(), 'used': set(), 'strings': {}}

    # methods
    skip = {'zzRefill', 'yyreset', 'addToken', 'addEndToken', 'addHyperlinkToken', 'getLineCommentStartAndEnd', 'createOccurrenceMarker', 'getLastTokenTypeOnLine', 'regexCanFollow'}
    methods = []
    init = None
    for m in re.finditer(r'(?:public|private|protected)\s[^;{}()=]*?(\w+)\(([^)]*)\)[^{;]*\{', clean):
        n = m.group(1)
        body = clean[m.end():matching_brace(clean, m.end() - 1) - 1]
        if n == 'getTokenList':
            init = body
        elif n not in skip and n != name + 'TokenMaker' and not re.match(r'(get|set|is)[A-Z]', n):
            ctx['helpers'].add(n)
            methods.append((n, m.group(2), body))
    out = []
    for n, params, body in methods:
        ps = [p.split()[-2:] for p in params.split(',') if p.strip()]
        lines = Java(body, ctx, [(p, t) for t, p in ps]).statements()
        out.append(f'fn {snake(n)}{len(ps)}({", ".join(["l: &mut Lexer", "v: &mut Vars"] + [f"{snake(p)}: {TYPES[t]}" for t, p in ps])}) {{\n{indent(lines, 1)}\n}}\n')

    # initial state
    init = re.sub(r'resetTokenList\(\);|this\.offsetShift[^;]*;', '', init[:re.search(r'\bs\s*=\s*text;', init).start()])
    init_lines = Java(init, ctx, [('initialTokenType', 'int')]).statements()
    if not any('let mut state' in l for l in init_lines):
        init_lines.append('let state = 0;')

    # rules
    rx = Regex(macros, bool(re.search(r'(?m)^%ignorecase', head)))
    actions = {}
    table = []  # (state indices, regex, action, length of lookahead)
    eof = {}

    def add_rules(s, block_states):
        i = 0
        pending = []
        while True:
            m = re.compile(r'(\s+|/\*.*?\*/|//[^\n]*\n)*', re.S).match(s, i)
            i = m.end()
            if i >= len(s):
                break
            m = re.match(r'<(\w+(?:\s*,\s*\w+)*)>\s*', s[i:])
            st = block_states
            if m:
                st = [x.strip() for x in m.group(1).split(',')]
                i += m.end()
                if s[i] == '{' and not re.match(r'\{\w+\}', s[i:]):
                    e = matching_brace_rules(s, i)
                    add_rules(s[i + 1:e - 1], st)
                    i = e
                    continue
            r, look, j = rx.convert(s, i, True)
            pending.append((r, look))
            if s[j] == '|':
                i = j + 1
                continue
            e = matching_brace(s, j)
            body = '\n'.join(Java(s[j + 1:e - 1], ctx).statements())
            if not re.search(r'return true;$', body):
                body += '\nfalse'
            else:
                body = re.sub(r'return true;$', 'true', body)
            a = actions.setdefault(body.strip('\n'), len(actions))
            normal = [p for p, l in pending if p != 'EOF']
            if len(normal) < len(pending):
                for x in st:
                    eof.setdefault(states[x], a)  # JFlex joins equal states
            if normal:
                normal = [re.sub(r'^\(\?:((?:[^()|\\]|\\.)*)\)$', r'\1', p) for p in normal]
                table.append(([states[x] for x in (st or names)], '|'.join(normal), a, pending[-1][1]))
            pending = []
            i = e

    def matching_brace_rules(s, i):
        """End of a block of rules: a closing brace at the start of a line."""
        m = re.compile(r'^\}', re.M).search(s, i)
        return m.end()

    add_rules(rules, None)

    w = [f'//! Generated from `{os.path.basename(path)}` by `tools/convert_flex.py`.', '#![allow(unused, non_upper_case_globals, clippy::all)]', '', 'use crate::lexer::*;', 'use crate::token as t;', '']
    for n, v in states.items():
        w.append(f'const {n}: i32 = {v};')
    for n, v in consts.items():
        w.append(f'const {n}: i32 = {re.sub(chr(92) + "s+", " ", v)};')
    w += ['', '#[derive(Default)]', 'pub(crate) struct Vars {']
    rust_type = {'int': 'i32', 'boolean': 'bool', 'String': 'String', 'Stack<Boolean>': 'Vec<bool>'}
    for n, typ in fields.items():
        w.append(f'    pub {snake(n)}: {rust_type[typ]},')
    w += ['}', '']
    w.append(f'pub(crate) static GRAMMAR: Grammar = Grammar {{\n    rules: &[')
    for st, r, a, look in table:
        h = '#'
        while '"' + h in r:
            h += '#'
        w.append(f'        Rule {{ states: &{st}, regex: r{h}"{r}"{h}, action: {a}, kind: {dict(bol="Kind::LineStart").get(look, "Kind::Lookahead") if look else "Kind::Normal"} }},')
    w.append(f'    ],\n    eof: &{sorted(eof.items())},\n}};\n')
    w += out
    w.append(f'pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {{\n{indent(init_lines, 1)}\n    l.state = state;\n}}\n')
    w.append('pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {\n    match action {')
    for body, a in actions.items():
        w.append(f'        {a} => {{\n{indent(body.split(chr(10)), 3)}\n        }}')
    w.append('        _ => true,\n    }\n}\n')
    m = re.search(r'int getClosestStandardTokenTypeForInternalType\(int type\) \{', clean)
    if m:
        body = clean[m.end():matching_brace(clean, m.end() - 1)]
        cases = re.findall(r'((?:case \w+:\s*)+)return TokenTypes\.(\w+);', body) or re.findall(r'type == (\w+) \? TokenTypes\.(\w+)', body)
        w.append('/// Public type for an internal one.\npub(crate) fn standard_type(token_type: i32) -> i32 {\n    match token_type {')
        for c, r in cases:
            w.append(f'        {" | ".join(re.findall(r"INTERNAL_[A-Z_]+", c))} => t::{r},')
        w.append('        _ => token_type,\n    }\n}\n')
    text = '\n'.join(w).replace('0xffffff00', '!0xff').replace('v.e4x_supported', 'is_e4x_supported()')
    if name == 'Handlebars':
        # In Java the number of braces is lost if it is not in the same line.
        text = text.replace('v.hb_in_state) - (v.hb_in_lang_index << 16)', 'v.hb_in_state) - (v.hb_in_lang_index << 16) - (v.hb_curly_count << 24)')
        text = text.replace('-(-initial_token_type & !0xff)', '-(-initial_token_type & 0xffff00)')
        text = text.replace('    let mut state', '    v.hb_curly_count = if initial_token_type < 0 { -initial_token_type >> 24 } else { 0 };\n    let mut state', 1)
    if 'BREAK' in text or 'FIRST_TOKEN' in text or 'NEW' in re.sub(r'r#+".*?"#+', '', text) and name not in ('AssemblerX86',):
        bad = [l for l in text.split('\n') if re.search(r'\b(BREAK|FIRST_TOKEN|NEW)\b', l) and 'regex:' not in l]
        if bad:
            raise SyntaxError(f'{name}: {bad[:5]}')
    return name, text


def convert_java(path):
    """Converts one of the two token makers that have no grammar."""
    name = os.path.basename(path)[:-len('TokenMaker.java')]
    code = re.sub(r'/\*.*?\*/', '', open(path, encoding='utf8').read(), flags=re.S)
    code = re.sub(r'(?m)(^|(?<=[;{}\s]))//[^\n]*', '', code)
    strings = dict(re.findall(r'static final String (\w+)\s*=\s*("[^"]*")', code))
    variable_types = re.findall(r'\b([A-Z]+(?:_[A-Z]+)*_VAR)\b', code[code.rindex('enum'):]) if 'enum VariableType' in code else []
    ctx = {'name': name, 'consts': dict.fromkeys(variable_types), 'states': {}, 'fields': {'currentTokenStart': 'int', 'currentTokenType': 'int', 'varType': 'int'}, 'helpers': set(), 'used': set(), 'strings': strings}
    start = re.search(r'getTokenList\([^)]*\)\s*\{', code).end()
    body = code[start:matching_brace(code, start - 1) - 1]
    body = re.sub(r'resetTokenList\(\);|char\[\] array[^;]*;|int newStartOffset[^;]*;', '', body)
    lines = Java(body, ctx, [('startTokenType', 'int'), ('newStartOffset', 'int')]).statements()
    if lines[-1] == 'return true;':
        lines.pop()
    kinds = dict(re.findall(r'int (\w+)\s*=\s*Token\.(\w+);', code))
    words = {}
    for w, k in re.findall(r'tokenMap\.put\("([^"]+)",\s*(\w+)\)', code):
        words.setdefault(kinds[k], []).append(w)
    w = [f'//! Generated from `{os.path.basename(path)}` by `tools/convert_flex.py`.', '#![allow(unused, non_upper_case_globals, clippy::all)]', '', 'use crate::lexer::*;', 'use crate::token as t;', '']
    for i, v in enumerate(dict.fromkeys(variable_types)):
        w.append(f'const {v}: i32 = {i};')
    for n, v in strings.items():
        w.append(f'const {n}: &str = {v};')
    w.append(f'const IGNORE_CASE: bool = {str("new TokenMap(true)" in code).lower()};')
    w.append('const WORDS: &[(i32, &[&str])] = &[')
    for k, l in words.items():
        w.append(f'    (t::{k}, &[')
        w += ['        ' + ', '.join('"%s"' % x for x in sorted(set(l))[i:i + 14]) + ',' for i in range(0, len(set(l)), 14)]
        w.append('    ]),')
    w += ['];', '', '#[derive(Default)]', 'pub(crate) struct Vars {', '    current_token_start: i32,', '    current_token_type: i32,', '    var_type: i32,', '}', '']
    w += ['fn add_token(l: &mut Lexer, start: i32, end: i32, token_type: i32) {', '    l.add_word(start, end, token_type, WORDS, IGNORE_CASE);', '}', '']
    w.append(f'pub(crate) fn tokenize(l: &mut Lexer, v: &mut Vars, start_token_type: i32) {{\n{indent(lines, 1)}\n}}\n')
    return name, '\n'.join(w)


def main():
    src, dst = sys.argv[1:3]
    names = []
    errors = 0
    for f in sorted(glob.glob(src + '/*TokenMaker.flex')) + [src + '/UnixShellTokenMaker.java', src + '/WindowsBatchTokenMaker.java']:
        try:
            name, text = convert(f) if f.endswith('.flex') else convert_java(f)
        except (SyntaxError, KeyError, ValueError, AttributeError) as e:
            errors += 1
            print(os.path.basename(f), type(e).__name__, str(e)[:300])
            continue
        n = {'CPlusPlus': 'cpp', 'JavaScript': 'javascript', 'TypeScript': 'typescript', 'BBCode': 'bbcode', 'CSharp': 'csharp'}.get(name, snake(name)).lower()
        names.append((n, name))
        with open(f'{dst}/{n}.rs', 'w', encoding='utf8') as o:
            o.write(text)
    print(' '.join(n for n, _ in names))
    return errors


if __name__ == '__main__':
    sys.exit(1 if main() else 0)
