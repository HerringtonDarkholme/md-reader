"""Compare pkg.cmark against pulldown-cmark 0.12.2 on a set of Markdown files.

Usage (from the package root):
    python3 -I tools/cmarkdump/compare.py FILE...         # summary
    python3 -I tools/cmarkdump/compare.py -v FILE...      # show the first difference of each file

Runs tools/cmarkdump (Rust) and `hd run cmarkdump` (hd) once each over all files.
"""
import subprocess
import sys

args = sys.argv[1:]
verbose = False
if args and args[0] == "-v":
    verbose = True
    args = args[1:]
files = args


def run(cmd):
    out = subprocess.run(cmd, capture_output=True, text=True)
    if out.returncode != 0:
        sys.stderr.write(out.stderr[-3000:])
    return out.stdout


def split(text, names):
    if len(names) == 1:
        return {names[0]: text}
    result = {}
    current = None
    buf = []
    for line in text.splitlines(keepends=True):
        if line.startswith("== ") and line[3:].rstrip("\n") in names:
            if current is not None:
                result[current] = "".join(buf)
            current = line[3:].rstrip("\n")
            buf = []
        else:
            buf.append(line)
    if current is not None:
        result[current] = "".join(buf)
    return result


rust = split(run(["tools/cmarkdump/target/release/cmarkdump", *files]), files)
hd = split(run(["hd", "run", "cmarkdump", "--", *files]), files)
ok = 0
for f in files:
    if f not in rust or f not in hd:
        print(f"MISSING {f} (rust: {f in rust}, hd: {f in hd})")
        continue
    a = rust[f].splitlines()
    b = hd[f].splitlines()
    if a == b:
        ok += 1
        continue
    print(f"DIFF {f}")
    if verbose:
        for i in range(max(len(a), len(b))):
            x = a[i] if i < len(a) else "<eof>"
            y = b[i] if i < len(b) else "<eof>"
            if x != y:
                print(f"  line {i + 1}\n    rust: {x}\n    hd:   {y}")
                break
print(f"{ok}/{len(files)} identical")
