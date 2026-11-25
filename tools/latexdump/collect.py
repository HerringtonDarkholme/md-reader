"""Collect LaTeX snippets for the oracle: math in tests/corpus/*.md, math in
Leaf's test string literals, and hand-written edge cases. Writes inputs.bin
(NUL separated).

usage: python3 tools/latexdump/collect.py LEAF_SRC_TESTS_DIR CORPUS_DIR OUT
"""
import glob
import os
import re
import sys

tests_dir, corpus_dir, out = sys.argv[1:4]
texts = []
for f in glob.glob(os.path.join(corpus_dir, '*.md')):
    texts.append(open(f).read())
for f in glob.glob(os.path.join(tests_dir, '*.rs')):
    src = open(f).read()
    for m in re.finditer(r'r(#+)"(.*?)"\1', src, re.S):
        texts.append(m.group(2))
    for m in re.finditer(r'"((?:[^"\\]|\\.)*)"', src, re.S):
        try:
            texts.append(bytes(m.group(1), 'utf-8').decode('unicode_escape').encode('latin-1').decode('utf-8'))
        except Exception:
            texts.append(m.group(1))

snips = set()
for t in texts:
    for m in re.finditer(r'```(?:latex|tex)\n(.*?)```', t, re.S):
        snips.add(m.group(1))
    for m in re.finditer(r'\$\$(.+?)\$\$', t, re.S):
        snips.add(m.group(1))
        snips.add(m.group(1).strip())
    for m in re.finditer(r'(?<![\$\\])\$([^\$\n]+?)\$(?!\$)', t):
        snips.add(m.group(1))

extra = [
    r"x^2 + y^2", r"x^{10}", r"a_{ij}", r"x_{n+1}", r"e^{i\pi} + 1 = 0", r"\sum_{i=0}^{n} i",
    r"\int_0^\infty e^{-x^2} dx", r"\frac{\sqrt{\pi}}{2}", r"\frac{a+b}{c-d}", r"\frac{a}",
    r"\binom{n}{k}", r"\binom{n}", r"\text{if } x > 0", r"\text{ spaced }",
    r"f(x) = \begin{cases} 1 & x > 0 \\ 0 & \text{otherwise} \end{cases}",
    r"\begin{cases} a \\ b \\ c \end{cases}", r"\begin{cases} \end{cases}",
    r"\left( \frac{a}{b} \right)", r"\left. x \right|", r"\left\{ x \right\}",
    r"\not\in", r"\not\subset A", r"a \notin B", r"\vec{v}", r"\hat{x}", r"\bar{z}", r"\tilde{n}",
    r"\dot{x} \ddot{y}", r"\hat{}", r"\overline{AB}", r"\underline{x}", r"\mathbb{N} \subseteq \mathbb{Z}",
    r"\mathcal{L}", r"\mathfrak{g}", r"\alpha\beta\gamma", r"\alpha \beta", r"\cdot x", r"a \cdot b",
    r"a \times b", r"\pm 1", r"x \in A", r"\forall x \exists y", r"\leq \geq \neq \approx",
    r"\rightarrow \Rightarrow \leftrightarrow", r"\infty", r"\partial f / \partial x",
    r"\nabla \cdot E", r"x^{\alpha}", r"x^{ab}", r"x^{q}", r"x_{q}", r"x^{(n)}", r"x_{(n)}",
    r"x^-", r"x^", r"_", r"^{", r"\frac{", r"\sqrt{x+1}", r"\sqrt{\frac{a}{b}}",
    r"10^{-3}", r"H_2O", r"CO_2", r"x_1, x_2", r"\lim_{x \to 0}", r"\log_2 n", r"\sin^2 x",
    r"\mathbf{F} = m\mathbf{a}", r"P(A|B)", r"a \mid b", r"\{1, 2\}", r"\| v \|", r"|x|",
    r"\langle x, y \rangle", r"\lfloor x \rfloor", r"\lceil x \rceil", r"\ldots \cdots",
    r"\emptyset", r"\aleph_0", r"\hbar", r"\ell", r"\Re z", r"\angle ABC", r"90^\circ",
    r"\prod_{k=1}^{n} k", r"\oint", r"\iint", r"\to", r"\mapsto", r"\implies", r"\iff",
    r"\neg p \land q \lor r", r"\top \bot", r"\star \ast", r"\oplus \otimes", r"a' + b''",
    r"x^{2^{3}}", r"\sqrt[3]{x}", r"\displaystyle \sum", r"\quad x \qquad y", r"\, \; \!",
    r"\textbf{bold}", r"\mathrm{d}x", r"\operatorname{tr}", r"\Gamma(n) = (n-1)!",
    r"€ and ü", r"日本 x^2", "multi\nline\nx^2", r"\alpha", r"\\", r"\$", "",
    r"x_{\beta\gamma}", r"x^{\beta\delta}", r"x_{−1}", r"\slash{a}", r"\acute{e}",
    r"\left[ x \right]", r"\left\langle x \right\rangle", r"\right)", r"\left",
    r"a \cap b \cup c", r"a \div b", r"a \mp b", r"\in A", r"\inA", r"\alpha{x}", r"\alpha\\",
]
snips.update(extra)
items = sorted(snips)
with open(out, 'wb') as f:
    f.write(b'\0'.join(s.encode('utf-8') for s in items))
print(len(items))
