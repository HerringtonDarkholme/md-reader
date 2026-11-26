"""Generate src/latex/data.hd from unicodeit 0.2.1's src/data.rs.

usage: python3 tools/latexdump/gen_data.py PATH/TO/unicodeit-0.2.1/src/data.rs > src/latex/tables.hd
"""
import re
import sys

src = open(sys.argv[1]).read()


def rust_str(lit):
    m = re.fullmatch(r'r(#*)"(.*)"\1', lit, re.S)
    if m:
        return m.group(2)
    assert lit[0] == '"' and lit[-1] == '"', lit
    body = lit[1:-1]
    out = ''
    i = 0
    while i < len(body):
        c = body[i]
        if c == '\\':
            n = body[i + 1]
            if n == 'u':
                j = body.index('}', i)
                out += chr(int(body[i + 3:j], 16))
                i = j + 1
                continue
            out += {'\\': '\\', '"': '"', 'n': '\n', 't': '\t', "'": "'", '0': '\0'}[n]
            i += 2
            continue
        out += c
        i += 1
    return out


def hd_str(s):
    o = '"'
    for ch in s:
        cp = ord(ch)
        if ch == '\\':
            o += '\\\\'
        elif ch == '"':
            o += '\\"'
        elif ch == '$':
            o += '\\$'
        elif cp < 32 or cp > 126:
            o += '\\u{%x}' % cp
        else:
            o += ch
    return o + '"'


LIT = r'(r#*"(?:.*?)"#*|"(?:[^"\\]|\\.)*")'
print("# SPDX-License-Identifier: MIT AND LPPL-1.3c")
print("# Converted from unicodeit's LaTeX symbol data; see NOTICE.md and LICENSES/.")
print("# Generated from unicodeit 0.2.1 (data 0.7.5) src/data.rs by tools/latexdump/gen_data.py.\n")
for name in ['REPLACEMENTS', 'COMBINING_MARKS', 'SUB_SUPER_SCRIPTS']:
    body = src.split(f'pub const {name}: &[(&str, &str)] = &[')[1].split('\n];')[0]
    pairs = re.findall(r'\(\s*' + LIT + r',\s*' + LIT + r'\s*\)', body)
    print(f"pub fn {name.lower()}() -> List[(string, string)]:\n    [")
    for k, v in pairs:
        print(f"        ({hd_str(rust_str(k))}, {hd_str(rust_str(v))}),")
    print("    ]\n")
    sys.stderr.write(f"{name} {len(pairs)}\n")
