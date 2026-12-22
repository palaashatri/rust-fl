#!/usr/bin/env python3
"""Generates flatlaf-intellij-themes/src/themes.rs from the Java classes of flatlaf-intellij-themes.

usage: gen_ij_themes.py <flatlaf source folder>
"""
import re
import sys
from pathlib import Path

src = Path(sys.argv[1]) / "flatlaf-intellij-themes/src/main/java/com/formdev/flatlaf/intellijthemes"
infos = re.findall(r'new FlatIJLookAndFeelInfo\( "(.*?)", "(.*?)", (true|false) \)', (src / "FlatAllIJThemes.java").read_text())
print("// Generated with tools/gen_ij_themes.py. DO NOT MODIFY.\n")
print("use crate::ij_themes;\n")
print("ij_themes! {")
for name, cls, dark in infos:
    pkg, simple = cls.rsplit(".", 1)
    sub = "materialthemeuilite/" if pkg.endswith("materialthemeuilite") else ""
    java = (src / sub / (simple + ".java")).read_text()
    assert f'NAME = "{name}"' in java, cls
    file = re.search(r'loadTheme\( "(.*?)" \)', java).group(1)
    folder = "material-theme-ui-lite/" if sub else ""
    print(f'    {simple}, "{name}", "{cls}", {dark}, "{folder}{file}";')
print("}")
