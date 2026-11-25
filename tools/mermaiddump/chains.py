"""Write a batch of chain-shaped flowcharts to probe mmdflux's layout rules.

usage: python3 tools/mermaiddump/chains.py OUT
"""
import sys

cases = []
labels = ["A", "Start", "Hello world", "x", "Database server", "日本"]
for d in ["TD", "BT", "LR", "RL"]:
    cases.append(f"graph {d}\n    A[Start] --> B[End]")
    cases.append(f"graph {d}\n    A[a] --> B[much longer label] --> C[mid]")
    cases.append(f"graph {d}\n    A[Start] -->|go| B[End]")
    cases.append(f"graph {d}\n    A[Start] -->|a much longer label| B[End]")
    cases.append(f"graph {d}\n    A[One] -->|x| B[Two] --> C[Three]")
    cases.append(f"graph {d}\n    A(Round) -.-> B{{Rhombus}} ==> C[Box]")
    cases.append(f"graph {d}\n    A --- B --- C")
    cases.append(f"graph {d}\n    A[日本] --> B[x]")
for a in labels:
    for b in labels:
        cases.append(f"graph TD\n    A[{a}] --> B[{b}]")
for a in labels:
    cases.append(f"graph LR\n    A[{a}] --> B[{a}]")
    cases.append(f"graph LR\n    A[x] --> B[{a}] --> C[x]")
cases.append("graph TD\n    A[Start] --> B[Middle] -->|label| C[End] --> D[Last]")
cases.append("graph TD\n    A((Circle)) --> B>Flag] --> C[[Sub]] --> D[(Db)]")
cases.append("graph TD\n    A[/Para/] --> B[\\Alt\\] --> C{{Hex}}")
cases.append("graph TD\n    A[\"Quoted label\"] --> B")
cases.append("graph TD\n    A --> B\n    B --> C\n    C --> D\n    D --> E")
cases.append("flowchart TB\n    a --> b\n    %% comment\n    b --> c")
cases.append("graph TD\n    A-->B\n    style A fill:#f9f\n    classDef x fill:#fff")
cases.append("graph TD\n    A --o B --x C <--> D")
cases.append("graph TD\n    A[Line one<br/>line two] --> B")
cases.append("graph TD\n    A --> A")
cases.append("graph TD\n    A")
cases.append("graph TD\n    A[Alone]\n    B[Other]")
with open(sys.argv[1], 'wb') as f:
    f.write(b'\0'.join(c.encode() for c in cases))
print(len(cases))
