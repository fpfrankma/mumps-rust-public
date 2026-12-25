"""Compare `mparse --tsv FOLDER` with YottaDB's list, line by line.

  python crates/m-parse/tests/tools/compare.py ours.tsv crates/m-parse/tests/data/vista-ydb.tsv [folder to show source from]

A line is rejected if YottaDB gives an error (or W-INVCMD, which is an error at run time). Only the first of a line counts.
"""
import collections, glob, os, sys


def first(rows):
    d = {}
    for f, l, c, e in rows:
        k = (os.path.basename(f), int(l)); v = (int(c), e)
        if k not in d or v[0] < d[k][0]: d[k] = v
    return d


mine = [r.rstrip('\n').split('\t') for r in open(sys.argv[1])]
ours = first(r for r in mine if r[3] != 'LABELMISSING')
rows = [r.rstrip('\n').split('\t') for r in open(sys.argv[2])]
ydb = first((f, l, c, e) for f, l, c, s, e in rows if e != 'LABELMISSING' and (s == 'E' or e == 'INVCMD'))
# YottaDB gives no place for a call of a missing label, only the routine and the name
count = lambda rs: collections.Counter(os.path.basename(r[0]) for r in rs if 'LABELMISSING' in r)
a, b = count(mine), count(rows)
print(f'missing labels: ydb {sum(b.values())}, ours {sum(a.values())}, files that differ {[(f, b[f], a[f]) for f in set(a) | set(b) if a[f] != b[f]]}')
classes = collections.defaultdict(list)
for k in sorted(set(ours) | set(ydb)):
    a, b = ours.get(k), ydb.get(k)
    if a is None or b is None: classes[f'ours {a and a[1]}, ydb {b and b[1]}'].append(k)
    elif a[1] != b[1]: classes[f'both, {a[1]} not {b[1]}'].append(k)
    elif a[0] != b[0]: classes[f'column, {a[1]}'].append(k)
both = [k for k in ydb if k in ours]
print(f'ydb rejects {len(ydb)} lines in {len({k[0] for k in ydb})} files; we reject {len(ours)}')
print(f'same line {len(both)}, same error {sum(ours[k][1] == ydb[k][1] for k in both)}, same column {sum(ours[k] == ydb[k] for k in both)}')
src = {}
if len(sys.argv) > 3:
    for p in glob.glob(sys.argv[3] + '/**/*.m', recursive=True): src[os.path.basename(p)] = p
for c, ks in sorted(classes.items(), key=lambda x: -len(x[1])):
    print(f'\n{len(ks):5} {c}')
    for k in ks[:int(os.environ.get('N', 5))]:
        t = open(src[k[0]], 'rb').read().split(b'\n')[k[1] - 1].decode('latin-1').rstrip('\r') if src else ''
        at = max((ours.get(k) or ydb.get(k))[0] - 1 - 60, 0)
        print('     ', k[0], k[1], (ours.get(k) or '')[:2], (ydb.get(k) or '')[:2], repr(t[at:at + 110]))
