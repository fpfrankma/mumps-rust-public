"""Random global operations with nested transactions, answered by YottaDB. Writes ops.txt: one operation per line, a tab, the
answer. Then the questions in TXQ.m, answered in tx.txt.   python crates/m-store/tests/data/ask_tx.py"""
import os, random, sys
here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(here, '..', '..', '..', '..', 'harness'))
from oracle import ask

NAMES, SUBS = ['A', 'AB', 'B', '%Z'], ['a', 'ab', 'b', 'c c', 'z1', '~']
R = random.Random(20261224)


def ref(name, subs): return '^' + name + ('(' + ','.join('"%s"' % s for s in subs) + ')' if subs else '')


def node():
    n = R.choice(NAMES[:3 + (R.random() < .2)]); return n, [R.choice(SUBS) for _ in range(R.randrange(4))]


def op(level):
    k = R.randrange(24); n, s = node(); g = ref(n, s); back = R.choice([1, -1]); key = n + '|' + ','.join(s)
    if k < 3: return f'get|{key}', f'W $G({g},"-")'
    if k < 9: v = R.randrange(100); return f'set|{key}|{v}', f'S {g}={v}'
    if k == 9:
        if len(s) < 2 and R.random() < .8: s += ['a', 'b']
        return f'kill|{n}|{",".join(s)}', f'K {ref(n, s)}'
    if k == 10: return f'zkill|{key}', f'ZK {g}'
    if k < 13: return f'data|{key}', f'W $D({g})'
    if k == 13: return f'add|{key}', f'W $I({g})'
    if k < 17: f = R.choice(SUBS + ['']); return f'order|{key}|{f}|{back}', f'W $O({ref(n, s + [f])},{back})'
    if k < 19: return f'query|{key}|{back}', f'W $Q({g},{back})'
    if k == 19: return f'name|{n}|{back}', f'W $O(^{n},{back})'
    if k < 22: return ('start', 'TS  W $TL') if level < 4 else (f'data|{key}', f'W $D({g})')
    if level and k == 22: return 'commit', 'TC  W $TL'
    if level and R.random() < .5: to = R.randrange(level); return f'rollback|{to}', f'TRO {to} W $TL' if to else 'TRO  W $TL'
    return f'get|{key}', f'W $G({g},"-")'


def level_after(name, level):
    if name == 'start': return level + 1
    if name == 'commit': return level - 1
    return min(level, int(name.split('|')[1])) if name.startswith('rollback') else level


# The harness's database is a fresh copy, but not an empty one.
ops, src, level = [], ['OPS ;', ' N X S X="^%" F  S X=$O(@X) Q:X=""  K @X'], 0
for i in range(20000):
    a, m = op(level); level = level_after(a, level); ops.append(a); src.append(' ' + m + ' W !')
src += [' TRO:$TL', ' Q']
if __name__ == '__main__':
    out = ask({'OPS': '\n'.join(src) + '\n'}, 'OPS').decode('latin-1').split('\n')[:-1]
    assert len(out) == len(ops), (len(out), len(ops), out[-5:])
    open(os.path.join(here, 'ops.txt'), 'w', newline='\n').write(''.join(f'{a}\t{b}\n' for a, b in zip(ops, out)))
    r = ask({'TXQ': open(os.path.join(here, 'TXQ.m'), 'rb').read()}, 'TXQ', timeout=50)
    open(os.path.join(here, 'tx.txt'), 'wb').write(r)
    print(len(ops), 'operations'); sys.stdout.buffer.write(r)
