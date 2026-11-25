"""Collect mermaid diagrams for the oracle: ```mermaid blocks in the corpus,
in Leaf's test literals, and hand-written cases. Writes inputs.bin (NUL separated).

usage: python3 tools/mermaiddump/collect.py LEAF_SRC_TESTS_DIR CORPUS_DIR OUT
"""
import glob
import os
import re
import sys

tests_dir, corpus_dir, out = sys.argv[1:4]
found = []
for f in sorted(glob.glob(os.path.join(corpus_dir, '*.md'))):
    for m in re.finditer(r'```mermaid\n(.*?)```', open(f).read(), re.S):
        found.append(m.group(1))
for f in sorted(glob.glob(os.path.join(tests_dir, '*.rs'))):
    src = open(f).read()
    for m in re.finditer(r'```mermaid\\n(.*?)```', src, re.S):
        found.append(m.group(1).replace('\\n', '\n').replace('\\"', '"'))

extra = [
    "graph TD\n    A --> B",
    "graph TD\n    A[Start] --> B[End]",
    "graph LR\n    A[Start] --> B[End]",
    "flowchart TD\n    A --> B --> C",
    "flowchart LR\n    A --> B --> C",
    "graph TB\n    A(Round) --> B[Box]",
    "graph BT\n    A --> B",
    "graph RL\n    A --> B",
    "graph TD\n    A --> B\n    A --> C",
    "graph TD\n    A --> C\n    B --> C",
    "graph TD\n    A -->|label| B",
    "graph LR\n    A -->|label| B",
    "graph TD\n    A{Decide} --> B[Yes]\n    A --> C[No]",
    "graph TD\n    A[Start] --> B{Is it?}\n    B -->|Yes| C[OK]\n    C --> D[Rethink]\n    D --> B\n    B ---->|No| E[End]",
    "graph TD\n    A --- B",
    "graph TD\n    A -.-> B",
    "graph TD\n    A ==> B",
    "flowchart TD\n    A[Hello world] --> B(Rounded node)\n    B --> C{Diamond}",
    "graph TD;\n    A-->B;\n    A-->C;\n    B-->D;\n    C-->D;",
    "graph LR\n    A[Client] --> B[Server] --> C[(Database)]",
    "graph TD\n    A[One] --> B[Two]\n    B --> C[Three]\n    C --> D[Four]",
    "graph LR\n    A -->|yes| B\n    A -->|no| C",
    "graph TD\n    subgraph one\n    a1-->a2\n    end",
    "sequenceDiagram\n    Alice->>Bob: Hello\n    Bob-->>Alice: Hi",
    "sequenceDiagram\n    participant A\n    participant B\n    A->>B: request\n    B->>A: response",
    "sequenceDiagram\n    participant U as User\n    participant S as Server\n    U->>S: login\n    S-->>U: token\n    U->>S: fetch data",
    "sequenceDiagram\n    A->>A: self",
    "pie title Pets\n    \"Dogs\" : 386\n    \"Cats\" : 85\n    \"Rats\" : 15",
    "pie\n    title Languages\n    \"Rust\" : 50\n    \"Go\" : 30\n    \"Python\" : 20",
    "pie\n    \"A\" : 1",
    "pie\n    \"Zero\" : 0",
    "classDiagram\n    class Animal {\n        +String name\n        +eat()\n    }\n    class Dog\n    Animal <|-- Dog",
    "classDiagram\n    class Aaaaaaaaaaaaaaaaaaaa\n    class Bbbbbbbbbbbbbbbbbbbb\n    Aaaaaaaaaaaaaaaaaaaa --> Bbbbbbbbbbbbbbbbbbbb",
    "classDiagram\n    direction TB\n    class A {\n      +int x\n    }\n    class B",
    "stateDiagram-v2\n    [*] --> Still\n    Still --> Moving\n    Moving --> [*]",
    "erDiagram\n    CUSTOMER ||--o{ ORDER : places",
    "gantt\n    title A\n    section S\n    Task :a1, 2024-01-01, 30d",
    "",
    "   ",
    "not a diagram",
]
items = found + extra
with open(out, 'wb') as f:
    f.write(b'\0'.join(s.encode('utf-8') for s in items))
print(len(found), len(items))
