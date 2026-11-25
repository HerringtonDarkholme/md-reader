"""Tally `hd test` oracle failures read from stdin by batch and diagram kind.

usage: hd test --filter "asserted oracle" | python3 tools/mermaiddump/tally.py IN1 IN2 IN3 [--passing OUT]
Writes the passing ids to OUT with --passing.
"""
import re
import sys

args = sys.argv[1:]
passing_out = None
if '--passing' in args:
    k = args.index('--passing')
    passing_out = args[k + 1]
    args = args[:k] + args[k + 2:]
text = sys.stdin.read()
m = re.search(r'actual "([^"]*)"', text)
failed = set(m.group(1).split()) if m else set()
batches = [open(a, 'rb').read().decode().split('\0') for a in args]


def kind(src):
    first = next((l.strip() for l in src.splitlines() if l.strip() and not l.strip().startswith('%%')), '')
    word = first.split(' ')[0].rstrip(';')
    if word in ('graph', 'flowchart'):
        d = first.replace(';', ' ').split()
        return f"flowchart {d[1] if len(d) > 1 else 'TD'}"
    return word or '(empty)'


stats = {}
passing = []
for b, ins in enumerate(batches):
    for i, src in enumerate(ins):
        for w in (80, 60, 40, 30):
            cid = f"{b}:{i}:{w}"
            key = (b, kind(src))
            ok, total = stats.get(key, (0, 0))
            good = cid not in failed
            stats[key] = (ok + good, total + 1)
            if good:
                passing.append(cid)
for (b, k), (ok, total) in sorted(stats.items()):
    print(f"batch {b} {k:24} {ok:4}/{total}")
print(f"total {len(passing)}/{sum(t for _, t in stats.values())}")
if passing_out:
    open(passing_out, 'w').write('\n'.join(passing) + '\n')
