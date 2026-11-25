"""Write a batch of TD fan-out / fan-in flowcharts to probe mmdflux's rules.

usage: python3 tools/mermaiddump/fanout.py OUT
"""
import sys

names = ["A", "Start", "Choice", "Long parent label"]
kids = [("B", "C"), ("Do", "Skip"), ("Yes", "No"), ("x", "a long child"), ("Alpha", "Beta")]
cases = []
for p in names:
    for (b, c) in kids:
        cases.append(f"graph TD\n    P[{p}] --> B[{b}]\n    P --> C[{c}]")
        cases.append(f"graph TD\n    P{{{p}}} --> B[{b}]\n    P --> C[{c}]")
        cases.append(f"graph TD\n    P{{{p}}} -->|yes| B[{b}]\n    P -->|no| C[{c}]")
        cases.append(f"graph TD\n    S[Start] --> P{{{p}}}\n    P -->|yes| B[{b}]\n    P -->|no| C[{c}]")
        cases.append(f"graph TD\n    B[{b}] --> P[{p}]\n    C[{c}] --> P")
with open(sys.argv[1], 'wb') as f:
    f.write(b'\0'.join(c.encode() for c in cases))
print(len(cases))
