# Samples for the highlighter comparison

```rust
use std::collections::HashMap;
use crate::app::{App, Mode};

/// Doc comment for a struct.
#[derive(Debug, Clone, PartialEq)]
pub struct Point<T> {
    pub x: T,
    y: Option<String>,
}

impl<T: Copy + Default> Point<T> {
    pub fn new(x: T) -> Self {
        Self { x, y: None }
    }

    fn len(&self) -> usize {
        let mut total: usize = 0;
        for i in 0..10 {
            total += i * 2;
        }
        if total > 0x1F && !self.y.is_some() {
            return total as usize;
        }
        match self.y {
            Some(ref s) => s.len(),
            None => 0,
        }
    }
}

const MAX: u32 = 1_000;
static NAME: &str = "leaf\n";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let v = vec![1, 2, 3];
    let s = format!("{} items", v.len());
    println!("{s} {:?}", 'c');
    let r = r"raw string";
    // line comment
    /* block comment */
    Ok(())
}
```

```python
import os
from typing import List, Optional

# A comment
@dataclass
class Config(object):
    """Docstring here."""
    name: str = "leaf"

    def __init__(self, path: str, width: int = 80) -> None:
        self.path = path
        self.width = width * 2 + 0.5

    def load(self) -> Optional[dict]:
        if not os.path.exists(self.path):
            return None
        with open(self.path) as f:
            data = f.read()
        return {"data": data, "ok": True, "n": None}

def main(args: List[str]) -> int:
    for i, arg in enumerate(args):
        print(f"{i}: {arg}")
    lambda x: x + 1
    return 0
```

```js
import { readFile } from "fs";
const answer = 42;
let name = 'leaf';
var flag = true;

// comment
function greet(person, times = 1) {
  for (let i = 0; i < times; i++) {
    console.log(`Hello, ${person}!`);
  }
  return null;
}

class Widget extends Base {
  constructor(props) {
    super(props);
    this.state = { open: false };
  }
  render() {
    return this.props.items.map((x) => x * 2);
  }
}

export default async function load(url) {
  const res = await fetch(url);
  return res.json();
}
```

```typescript
interface User {
  id: number;
  name: string;
}
const users: User[] = [];
function find(id: number): User | undefined {
  return users.find((u) => u.id === id);
}
```

```json
{
  "name": "leaf",
  "version": "1.2.3",
  "count": 42,
  "ratio": -1.5e3,
  "enabled": true,
  "missing": null,
  "tags": ["a", "b"],
  "nested": {"k": false}
}
```

```bash
#!/usr/bin/env bash
set -euo pipefail

# Install leaf
NAME="leaf"
VERSION=${1:-latest}
if [ -z "$HOME" ]; then
  echo "no home" >&2
  exit 1
fi
for f in *.md; do
  cat "$f" | grep -i 'todo' | wc -l
done
curl -fsSL https://example.com/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
function greet() {
  local who=$1
  echo "hello $who"
}
cargo install --locked leaf-markdown-viewer
leaf --inline README.md
```

```sh
ls -la /tmp && echo done
```

```toml
# Leaf configuration
title = "leaf"
width = 80
enabled = true
ratio = 1.5
tags = ["a", "b"]

[theme]
name = 'ocean'
date = 2024-01-15

[[items]]
key = "value"
```

```yaml
# comment
name: leaf
version: 1.2
enabled: true
items:
  - one
  - "two"
  - three: 3
nested:
  key: value
empty: null
```

```c
#include <stdio.h>
#define MAX 10

/* entry point */
int main(int argc, char **argv) {
    int total = 0;
    for (int i = 0; i < MAX; i++) {
        total += i;
    }
    printf("total: %d\n", total);
    return 0;
}
```

```cpp
#include <vector>
#include <string>

namespace app {
class Widget {
public:
    explicit Widget(std::string name) : name_(std::move(name)) {}
    virtual ~Widget() = default;
    int size() const { return 42; }
private:
    std::string name_;
};
}  // namespace app

int main() {
    std::vector<int> v{1, 2, 3};
    auto w = new app::Widget("w");
    delete w;
    return 0;
}
```

```go
package main

import (
	"fmt"
	"strings"
)

// Point is a point.
type Point struct {
	X, Y int
}

func (p *Point) Add(o Point) Point {
	return Point{p.X + o.X, p.Y + o.Y}
}

func main() {
	s := strings.Repeat("a", 3)
	var n int = 10
	if n > 5 {
		fmt.Println(s, n, true, nil)
	}
	go func() {}()
}
```

```java
package com.example;

import java.util.List;

/** Javadoc */
public class Hello extends Base implements Runnable {
    private static final int MAX = 10;
    private String name = "hello";

    @Override
    public void run() {
        for (int i = 0; i < MAX; i++) {
            System.out.println(name + i);
        }
        if (name == null) {
            throw new IllegalStateException("no name");
        }
    }
}
```

```html
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>Leaf</title>
  <!-- comment -->
</head>
<body class="main" id="root">
  <p>Hello &amp; welcome</p>
  <a href="https://example.com">link</a>
</body>
</html>
```

```css
/* styles */
body {
  margin: 0;
  color: #333;
  font-family: "Helvetica", sans-serif;
}
.main > p:hover {
  padding: 10px 2em;
  background: rgb(255, 0, 0);
}
#root { display: none !important; }
@media (max-width: 600px) {
  a { color: red; }
}
```

```diff
diff --git a/src/main.rs b/src/main.rs
index 1234567..89abcde 100644
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,4 @@
 fn main() {
-    println!("old");
+    println!("new");
+    println!("more");
 }
```

```sql
-- comment
SELECT id, name, COUNT(*) AS total
FROM users u
JOIN orders o ON o.user_id = u.id
WHERE u.active = TRUE AND o.amount > 100.5
GROUP BY id, name
ORDER BY total DESC
LIMIT 10;

INSERT INTO users (name, age) VALUES ('leaf', 3);
CREATE TABLE t (id INTEGER PRIMARY KEY, note TEXT NOT NULL);
```

```markdown
# Heading

Some *emphasis* and **bold** text with `code`.

- item
- [link](https://example.com)

> quote
```

```text
plain text block
	with a tab
```
