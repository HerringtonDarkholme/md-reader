"""Group syntect regions (styled.tsv from `syntectdump styled`) by their style in
all five themes, per language, to see which token classes a lexer must tell apart.

    python3 tools/syntectdump/classes.py tools/syntectdump/styled.tsv LANG [LANG...]
"""
import collections
import sys

SYN = {
    'rust': 'rust', 'python': 'python', 'js': 'js', 'javascript': 'js', 'typescript': 'js',
    'json': 'json', 'bash': 'bash', 'sh': 'bash', 'powershell': 'bash', 'toml': 'yaml',
    'yaml': 'yaml', 'c': 'c', 'cpp': 'cpp', 'go': 'go', 'java': 'java', 'html': 'html',
    'css': 'css', 'diff': 'diff', 'sql': 'sql', 'markdown': 'markdown',
}

agg = collections.defaultdict(lambda: collections.defaultdict(collections.Counter))
for line in open(sys.argv[1]):
    name, n, text, stack, styles = line.rstrip('\n').split('\t')
    lang = name.split('.', 1)[1]
    if lang not in SYN:
        continue
    scopes = stack.split()
    tail = ' '.join(s for s in scopes[1:] if not s.startswith('meta.'))[-80:]
    agg[SYN[lang]][styles][tail + '  |' + text[:16]] += 1

for lang in sys.argv[2:]:
    print('=====', lang)
    for st, c in sorted(agg[lang].items(), key=lambda kv: -sum(kv[1].values())):
        print(st, sum(c.values()))
        for k, v in c.most_common(2):
            print('     ', v, k)
