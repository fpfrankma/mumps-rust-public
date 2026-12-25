"""Damage real lines at random and compare our errors with YottaDB's.

  python crates/m-parse/tests/tools/fuzz.py SEED COUNT [FOLDER of .m files, default VistA] [damage per line, default 1-2]

Prints the classes of difference with a few examples each. The lines go to work/parse/fuzz.txt, not into the repository.
"""
import collections, glob, os, random, subprocess, sys
from ask import compile_lines

seed, count = int(sys.argv[1]), int(sys.argv[2])
folder = sys.argv[3] if len(sys.argv) > 3 else 'reference/vista-code/Packages'
damage = [int(sys.argv[4])] if len(sys.argv) > 4 else [1, 1, 2]
BIN = os.path.abspath('target/m-parse/release/examples/mparse.exe')
WARN = {'DUPLICATENEW', 'DONOBLOCK', 'LITNONGRAPH', 'BLKTOODEEP', 'FALLINTOFLST', 'LABELMISSING'}
PIECES = list(' .,:;()"\'=+-*/\\#@$^&!|_[]<>?%{}~`') + ['$$', '**', '&&', '!!', "'=", ']]', '0', '1', '1E5', 'A', 'z', '""', '()', '@X@(1)', '.X', '$P(', '$S(', '$T(', '^X', '  ', ' Q', ' D', ' F', ' N ', '$H', '+1^', '?1N', ':1', ',*']
R = random.Random(seed)
files = sorted(glob.glob(folder + '/**/*.m', recursive=True))


def pick():
    while True:
        ls = open(R.choice(files), 'rb').read().replace(b'\r', b'').decode('latin-1').split('\n')
        for _ in range(5):
            l = R.choice(ls); i = min([l.find(c) for c in ' \t' if c in l] or [len(l)])
            l = ' ' + l[i:].lstrip(' \t.')
            if len(l) > 3 and l[1] != ';': return l


def hurt(l):
    for _ in range(R.choice(damage)):
        i = R.randrange(1, len(l) + 1); k = R.randrange(7)
        if k == 0: l = l[:i] + l[i + 1:]
        elif k == 1: l = l[:i] + l[i + 1:i + 2] + l[i:i + 1] + l[i + 2:]
        elif k == 2: l = l[:i]
        elif k == 3: l = l[:i] + l[i:i + 1] + l[i:]
        elif k == 4: l = l[:i] + R.choice(PIECES) + l[i:]
        elif k == 5: l = l[:i] + R.choice(PIECES) + l[i + 1:]
        else: j = i + R.randrange(1, 8); l = l[:i] + l[j:]
        l = l or ' '
    return ' ' + l.lstrip(' \t.')


lines = [hurt(pick()) for _ in range(count)]
os.makedirs('work/parse', exist_ok=True)
open('work/parse/fuzz.txt', 'w', encoding='latin-1', newline='').write('\n'.join(lines) + '\n')
ydb = compile_lines(lines)
out = subprocess.run([BIN, '--each', 'work/parse/fuzz.txt'], stdout=subprocess.PIPE).stdout.decode().split('\n')
classes = collections.defaultdict(list); bad = same = 0; crash = []
for l, y, o in zip(lines, ydb, out):
    if y is None: crash.append(l); continue
    y = sorted((c, e) for c, e in y if e not in WARN)
    o = [] if o.strip() == '-' else [tuple(x.split(':')) for x in o.split()]
    o = sorted((int(x[0]), x[1]) for x in o if x[1] not in WARN)
    bad += bool(y); same += y == o
    if y != o:
        d = next(((a, b) for a, b in zip(y + [None], o + [None]) if a != b), (None, None))
        name = ('column, ' + d[0][1]) if d[0] and d[1] and d[0][1] == d[1][1] else 'ydb %s, ours %s' % tuple(x and x[1] for x in d)
        classes[name].append((l, y, o))
n = count - len(crash)
print(f'{n} lines ({len(crash)} more crash YottaDB), {bad} with an error in YottaDB; all errors and columns alike on {same} = {100 * same / n:.2f} %')
for l in crash: print('crash', repr(l[:200]))
for c, v in sorted(classes.items(), key=lambda x: -len(x[1])):
    print(len(v), c)
    for l, y, o in sorted(v, key=lambda x: len(x[0]))[:int(os.environ.get('N', 3))]: print('    ', repr(l[:150]), '\n          ydb', y[:3], 'ours', o[:3])
