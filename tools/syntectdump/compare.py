"""Compare src/highlight with syntect on every block in tools/syntectdump/blocks.

    sh tools/syntectdump/expected.sh          # once: syntect's regions per theme
    python3 tools/syntectdump/compare.py [--theme N] [--lang L] [--show K]

A line matches when its runs of (color, font style, text), merged by style as
Leaf's code renderer merges them, are the same. Also reports the share of
characters whose style matches.
"""
import collections
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
THEMES = ["base16-ocean.dark", "base16-ocean.light", "InspiredGitHub", "Solarized (dark)", "Solarized (light)"]
CANON = {
    'rust': 'rust', 'python': 'python', 'js': 'js', 'javascript': 'js', 'typescript': 'js',
    'json': 'json', 'bash': 'bash', 'sh': 'bash', 'powershell': 'bash', 'toml': 'yaml',
    'yaml': 'yaml', 'c': 'c', 'cpp': 'cpp', 'go': 'go', 'java': 'java', 'html': 'html',
    'css': 'css', 'diff': 'diff', 'sql': 'sql', 'markdown': 'markdown',
}


def unesc(s):
    out, i = [], 0
    while i < len(s):
        if s[i] == '\\' and i + 1 < len(s):
            out.append({'t': '\t', 'n': '\n', '\\': '\\'}.get(s[i + 1], s[i + 1]))
            i += 2
        else:
            out.append(s[i])
            i += 1
    return ''.join(out)


def parse(text):
    lines = {}
    for line in text.splitlines():
        parts = line.split('\t')
        runs = []
        for seg in parts[2:]:
            if not seg:
                continue
            color, flags, body = seg.split(':', 2)
            body = unesc(body)
            if runs and runs[-1][0] == (color, flags):
                runs[-1] = ((color, flags), runs[-1][1] + body)
            else:
                runs.append(((color, flags), body))
        lines[(parts[0], int(parts[1]))] = runs
    return lines


def per_char(runs):
    return [style for style, body in runs for _ in body]


def main():
    args = sys.argv[1:]
    themes = range(len(THEMES))
    only_lang, show = None, 0
    while args:
        a = args.pop(0)
        if a == '--theme':
            themes = [int(args.pop(0))]
        elif a == '--lang':
            only_lang = args.pop(0)
        elif a == '--show':
            show = int(args.pop(0))
    blocks = os.path.join(HERE, 'blocks')
    total = collections.Counter()
    for ti in themes:
        expected = parse(open(os.path.join(HERE, 'expected', f'{ti}.txt')).read())
        got_text = subprocess.run(
            ['hd', 'run', '--', THEMES[ti], blocks], cwd=os.path.join(HERE, 'hdcmp'),
            capture_output=True, text=True, check=True).stdout
        got = parse(got_text)
        stats = collections.defaultdict(lambda: [0, 0, 0, 0])
        shown = 0
        for key, want in sorted(expected.items()):
            lang = CANON.get(key[0].split('.', 1)[1], 'plain')
            if only_lang and lang != only_lang:
                continue
            have = got.get(key, [])
            s = stats[lang]
            s[0] += 1
            s[1] += have == want
            a, b = per_char(want), per_char(have)
            s[2] += len(a)
            s[3] += sum(1 for x, y in zip(a, b) if x == y)
            if have != want and shown < show:
                shown += 1
                print(f'--- {key}')
                print('  want', [(st[0] + (':' + st[1] if st[1] != '0' else ''), t) for st, t in want])
                print('  have', [(st[0] + (':' + st[1] if st[1] != '0' else ''), t) for st, t in have])
        print(f'== theme {THEMES[ti]}')
        for lang, (n, ok, chars, cok) in sorted(stats.items()):
            print(f'  {lang:9} lines {ok:4}/{n:<4} {100 * ok / n:5.1f}%   chars {100 * cok / max(chars, 1):5.1f}%')
            total[lang + ':n'] += n
            total[lang + ':ok'] += ok
    n = sum(v for k, v in total.items() if k.endswith(':n'))
    ok = sum(v for k, v in total.items() if k.endswith(':ok'))
    print(f'== all themes: {ok}/{n} lines match ({100 * ok / max(n, 1):.1f}%)')


main()
