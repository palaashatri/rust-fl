#!/usr/bin/env python3
"""Creates flatlaf-testing/dumps/uidefaults/IntelliJThemes.txt from dumps of the Java tool
UIDefaultsDump (started with FlatLightLaf, FlatDarkLaf and dumpIntelliJThemes() enabled).

usage: gen_ij_themes_dump.py <dumps folder> <output file>
"""
import re,sys,glob,os
d=sys.argv[1]
def parse(f):
    r={};cur=None
    for l in open(f,encoding='utf8'):
        l=l.rstrip('\n')
        if l.startswith('#-------- Contrast'): break
        if l.startswith('    '):
            if cur: r[cur][1].append(l.strip())
            continue
        if not l or l[0]=='#' or ' ' not in l: continue
        k,v=l.split(' ',1)
        if k in('Class','ID','Name','Java','OS','Text-specific','Menu.shortcutKeys','AATextInfoPropertyKey','List.cellRenderer'): continue
        v=v.strip()
        m=re.match(r'((?:\[\w+\] )?)(#[0-9a-f]+)\s.*?(HSLA?.*)$',v)
        if m:
            last=v.split(' / ')[-1] if ' / ' in v else v[len(m[1]):]
            hexv=last.split()[0]
            f_=v.split('DerivedColor [UI]')
            v=m[1]+hexv+(' DerivedColor [UI] '+' '.join(f_[1].split()) if len(f_)>1 and f_[1].strip() else '')
        r[k]=(v,[]); cur=k
    return r
out=open(sys.argv[2],'w')
out.write('# UI defaults of IntelliJ themes created with the Java version of FlatLaf 3.8 (on Linux).\n# Differences to FlatLightLaf or FlatDarkLaf: "key value" or "-key" if missing.\n')
base={x:parse(glob.glob(f'{d}/Flat{x}Laf_*')[0]) for x in('Light','Dark')}
order=re.findall(r'"(com\.formdev[^"]*)", (true|false)',open('flatlaf-intellij-themes/src/themes.rs').read())
for cls,dark in order:
    p=cls.replace('com.formdev.flatlaf.','').replace('.','/')
    t=parse(glob.glob(f'{d}/{p}_*')[0]); b=base['Dark' if dark=='true' else 'Light']
    out.write(f'\n[{cls}]\n')
    for k in sorted(set(t)|set(b)):
        if k not in t: out.write(f'-{k}\n')
        elif t[k]!=b.get(k):
            out.write(f'{k} {t[k][0]}\n'); 
            for i in t[k][1]: out.write(f'    {i}\n')
