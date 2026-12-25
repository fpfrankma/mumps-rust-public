"""Random M programs, run on YottaDB and on our engine, outputs compared.

  python harness/fuzz.py --n 2000 --seed 1 [--cmd "target/m-cli/release/m.exe"] [--keep work/fuzz]
  python harness/fuzz.py --n 500 --seed 1 --self        checks the generator: YottaDB against itself, and how many programs end in an error

Every program is a routine of its own that starts from empty locals and globals and prints as it goes; errors are caught, printed
as mnemonic and ended there, so an error is a result like any other. The generator only avoids what may differ by right: time, random
numbers, job numbers, memory limits. It knows nothing about our engine.
"""
import argparse, collections, os, random, re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import oracle

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NAMES = ['A', 'B', 'C', 'X', 'Y', 'Z1', '%A']; GLOBS = ['^G', '^H', '^%Z']
NUMS = ['0', '1', '2', '3', '7', '10', '12', '-1', '-3', '.5', '1.5', '-2.25', '100', '007', '1E3', '1.50', '-0', '99999', '123456789012345678', '1E-5', '3.14159']
STRS = ['""', '"A"', '"ABC"', '"a,b,c"', '"12AB"', '"-3x"', '"1E2"', '"001"', '" "', '"A""B"', '"^"', '"x^y^z"', '"."', '"--5"', '"+7"', '"1.0"', '"zz top"', '",,"']
PATS = ['1.N', '.A', '1A.AN', '.E', '1"A".E', '3N', '1.2N1"-".N', '.1"-"1.N', '1.U', '.P', '.(1"a",1"b").E', '1.AN', '2.4E', '.E1","." ".E', '0.1N']
BIN = ['+', '-', '*', '/', '\\', '#', '_', '=', '<', '>', '[', ']', ']]', '&', '!', "'=", "'<", "'>", "'[", "']", "'&", "'!", '**']


class Gen:
    def __init__(self, r): self.r = r; self.lines = []; self.subs = []; self.loops = 0

    def p(self, x): return self.r.random() < x
    def pick(self, l): return self.r.choice(l)

    def lit(self): return self.pick(NUMS) if self.p(.55) else self.pick(STRS)

    def sub(self, d): return self.lit() if self.p(.6) else self.expr(d - 1) if d > 0 and self.p(.5) else self.pick(['1', '2', '"a"', '"B"', '-1', '.5'])

    def lvn(self, d=1):
        n = self.pick(NAMES)
        if self.p(.45): n += '(' + ','.join(self.sub(d) for _ in range(self.r.randint(1, 3))) + ')'
        return n

    def gvn(self, d=1):
        if self.p(.12): return '^(' + ','.join(self.sub(d) for _ in range(self.r.randint(1, 2))) + ')'
        n = self.pick(GLOBS)
        if self.p(.8): n += '(' + ','.join(self.sub(d) for _ in range(self.r.randint(1, 3))) + ')'
        return n

    def var(self, d=1):
        x = self.r.random()
        if x < .62: return self.lvn(d)
        if x < .92: return self.gvn(d)
        if x < .97: return '@"%s"' % self.pick(NAMES)
        return '@"%s"@(%s)' % (self.pick(NAMES + GLOBS), self.sub(0))

    def read(self): return self.var() if self.p(.12) else '$G(%s)' % self.var()  # mostly without an undefined-variable error

    def fn(self, d):
        e = lambda: self.expr(d - 1)
        i = lambda: self.pick(['0', '1', '2', '3', '-1', '5', '$L(X)', '1.7']) if self.p(.85) else e()
        dl = lambda: self.pick(['","', '"^"', '"A"', '""', '"ab"', '" "'])
        k = self.r.randrange(22)
        if k == 0: return '$P(%s,%s%s)' % (e(), dl(), self.pick(['', ',' + i(), ',%s,%s' % (i(), i())]))
        if k == 1: return '$E(%s%s)' % (e(), self.pick(['', ',' + i(), ',%s,%s' % (i(), i())]))
        if k == 2: return '$L(%s%s)' % (e(), self.pick(['', ',' + dl()]))
        if k == 3: return '$F(%s,%s%s)' % (e(), self.lit(), self.pick(['', ',' + i()]))
        if k == 4: return '$D(%s)' % self.var(0)
        if k == 5: return '$G(%s%s)' % (self.var(0), self.pick(['', ',' + self.lit()]))
        if k == 6: return '$O(%s%s)' % (re.sub(r'^([%^A-Z]\w*)$', r'\1("")', self.pick([self.lvn(0), self.gvn(0)])), self.pick(['', ',1', ',-1']))
        if k == 7: return '$J(%s,%s%s)' % (e(), i(), self.pick(['', ',0', ',2', ',5']))
        if k == 8: return '$TR(%s,%s%s)' % (e(), self.lit(), self.pick(['', ',' + self.lit()]))
        if k == 9: return '$S(%s:%s,1:%s)' % (e(), e(), e())
        if k == 10: return '$A(%s%s)' % (e(), self.pick(['', ',' + i()]))
        if k == 11: return '$C(%s)' % ','.join(self.pick(['65', '48', '32', '97', '-1', '44']) for _ in range(self.r.randint(1, 3)))
        if k == 12: return '$RE(%s)' % e()
        if k == 13: return '$FN(%s,%s%s)' % (e(), self.pick(['"P"', '","', '"+"', '"T"', '"-"', '"+,"', '"T-"', '""']), self.pick(['', ',0', ',2']))
        if k == 14: return '$Q(%s)' % self.pick([self.lvn(0), self.gvn(0)])
        if k == 15: return '$NA(%s%s)' % (self.pick([self.lvn(0), self.gvn(0)]), self.pick(['', ',1', ',0', ',2']))
        if k == 16: return '$QL(%s)' % self.pick(['"^A(1,2)"', '"X"', '"A(""q"",3)"', '$NA(%s)' % self.gvn(0)])
        if k == 17: return '$QS($NA(%s),%s)' % (self.gvn(0), self.pick(['0', '1', '2', '-1', '9']))
        if k == 18: return '$T'
        if k == 19 and self.subs: return self.call(d)
        if k == 20: return '$I(%s%s)' % (self.var(0), self.pick(['', ',2', ',-1', ',.5']))
        return '$$F%d(%s)' % (self.r.randint(0, 1), e())

    def call(self, d): n, k = self.pick(self.subs); return '$$%s(%s)' % (n, ','.join('.' + self.pick(NAMES) if self.p(.35) else self.expr(d - 1) for _ in range(self.r.randint(0, k))))

    def expr(self, d=2):
        if d <= 0: x = self.lit() if self.p(.5) else self.pick(NAMES) if self.p(.7) else '$G(%s)' % self.lvn(0)
        else:
            x = self.pick([self.lit, self.read, self.read, lambda: self.fn(d), lambda: self.fn(d), lambda: '(' + self.expr(d - 1) + ')'])()
            for _ in range(self.pick([0, 0, 1, 1, 2, 3])):
                if self.p(.08): x += '?' + self.pick(PATS); continue
                o = self.pick(BIN)  # mostly a divisor that is not zero: a line that ends in DIVZERO tests nothing after it
                x += o + (self.pick(['2', '3', '7', '-3', '.5', '1.5', '10']) if o in '/\\#' and self.p(.9) else '(' + self.expr(d - 1) + ')' if self.p(.25) else self.expr(0))
        return self.pick(['-', '+', "'", '']) * self.p(.15) + x

    def cond(self): return ':' + re.sub(r'^$', '1', self.expr(1)) if self.p(.12) else ''

    def cmd(self, d, inloop=False):
        k = self.r.randrange(100); c = self.cond()
        if k < 34:
            t = self.pick([lambda: self.var(), lambda: self.var(), lambda: '$P(%s,%s,%s)' % (self.var(0), self.pick(['","', '"^"']), self.pick(['1', '2', '3', '2,3', '0'])),
                           lambda: '$E(%s,%s)' % (self.var(0), self.pick(['1', '2', '2,3', '5', '0'])), lambda: '(%s,%s)' % (self.lvn(0), self.gvn(0))])()
            return f'S{c} {t}={self.expr()}'
        if k < 58: return f'W{c} ' + ','.join(self.pick(['!', '?%d' % self.r.randint(0, 30), '"|"', '*65']) if self.p(.3) else self.expr() for _ in range(self.r.randint(1, 3)))
        if k < 64: return f'K{c} ' + self.pick([self.var(0), self.lvn(0), '(%s,%s)' % tuple(self.r.sample(NAMES, 2)), self.gvn(0)])
        if k < 70: return f'M{c} {self.pick([self.lvn(0), self.gvn(0)])}={self.pick([self.lvn(0), self.gvn(0)])}'
        if k < 76: return f'I {self.expr()} ' + self.cmd(d - 1, inloop) if d > 0 else 'I 1'
        if k < 79: return 'E  ' + self.cmd(d - 1, inloop) if d > 0 else 'E  '
        if k < 85 and d > 0 and not inloop:
            self.loops += 1; v = 'I%d' % self.loops; a = self.pick(['1:1:%d' % self.r.randint(1, 5), '3:-1:1', '1,2,"x"', '.5:.5:2', '1:1:0', '0:2:4,9'])
            return f'F {v}={a} ' + self.cmd(d - 1, True) + (' ' + self.cmd(0, True) if self.p(.4) else '')
        if k < 89 and self.subs: n, m = self.pick(self.subs); return f'D{c} {n}(' + ','.join('.' + self.pick(NAMES) if self.p(.4) else self.expr(1) for _ in range(self.r.randint(0, m))) + ')'
        if k < 92: return f'N{c} ' + self.pick(NAMES + ['(A,B)', 'X,Y'])
        if k < 95 and d > 0: q = self.cmd(0, True).replace('"', '""'); return f'X{c} "{q}"'
        if k < 97: return 'S @"%s=%s"' % (self.pick(NAMES), self.expr(1).replace('"', '""'))
        if k < 98 and inloop: return 'Q:' + self.expr(1)
        return f'W{c} $D({self.var(0)}),!'

    def line(self, d=2): return ' '.join(self.cmd(d) for _ in range(self.r.randint(1, 2)))

    def program(self, name):
        subs = [('S%d' % i, self.r.randint(0, 3)) for i in range(self.r.randint(1, 3))]; o = [f'{name} ;', ' N $ET S $ET="D ERR^FUZZ Q:$Q """" Q"', ' K ^G,^H,^%Z S (A,B,C,X,Y,Z1,%A)="" S ^G=0 D MAIN Q', 'MAIN ;']
        self.subs = subs
        k = self.r.randint(6, 18); o += [f' D L{i}' for i in range(k)] + [' W ! ZWR', ' D DUMP^FUZZ', ' Q']
        for i in range(k):  # a level of its own for each line, so that an error ends only that line
            if self.p(.15): o += [f'L{i} D  W "+"', ' . ' + self.line(1)] + ([' . D', ' . . ' + self.line(1)] if self.p(.3) else [])
            else: o.append(f'L{i} ' + self.line())
            o.append(' Q')
        o += ['F0(V) Q V_"!"', 'F1(V) N X S X=V Q X*2']; self.subs = []
        for n, k in subs: o += ['%s(%s) %s' % (n, ','.join(['P', 'Q1', 'A'][:k]), self.line(1)), ' ' + self.line(1), ' Q:$Q %s' % self.expr(1), ' Q']
        return '\n'.join(o) + '\n'


FUZZ = '''FUZZ S $ZCOMPILE="-NOWARNING"
 F  R N Q:N=""  W !,"##",N,! D ONE
 Q
ONE N (N) I 0
 D @("^"_N) Q
ERR W !,"ERR ",$P($P($ZS,",",3),"-",3),! S $EC="" Q
DUMP N G F G="^G","^H","^%Z" S Q=G S:$D(@G)#10 Q=G W:$D(@G)#10 !,G,"=",@G F  S Q=$Q(@Q) Q:Q=""  W !,Q,"=",@Q
 Q
'''


def split(b): return {m.group(1).decode(): m.group(2).strip(b'\r\n').replace(b'\r', b'') for m in re.finditer(rb'##(T\d+)\r?\n(.*?)(?=\r?\n##T\d+\r?\n|\Z)', b, re.S)}


def ours(cmd, files, names, main='FUZZ', line=lambda n: n, timeout=300):
    with tempfile.TemporaryDirectory() as d:
        for n, s in files.items(): open(os.path.join(d, n.replace('%', '_') + '.m'), 'w', newline='\n', encoding='latin-1').write(s)
        c = cmd.split(); c[0] = os.path.abspath(c[0]); out = b''; left = list(names)
        while left:  # a crash costs one program, not the rest
            try: p = subprocess.run(c + ['--routines', d, '-run', main], input='\n'.join([line(n) for n in left] + ['']).encode('latin-1') + b'\n', stdout=subprocess.PIPE, stderr=subprocess.STDOUT, cwd=d, timeout=timeout); got = p.stdout
            except subprocess.TimeoutExpired as e: got = e.stdout or b''
            seen = re.findall(rb'##(T\d+)', got); out += got + b'\n'
            if not seen: break
            last = left.index(seen[-1].decode())
            if last == len(left) - 1: break
            out += b'\n(ENGINE STOPPED)\n'; left = left[last + 1:]
        return split(out)


def main():
    a = argparse.ArgumentParser(); a.add_argument('--n', type=int, default=1000); a.add_argument('--seed', type=int, default=1); a.add_argument('--self', action='store_true')
    a.add_argument('--cmd', default='target/m-cli/release/m.exe'); a.add_argument('--keep', default='work/fuzz'); a.add_argument('--show', type=int, default=5); a = a.parse_args()
    files = {'T%d' % (a.seed * 1000000 + i): Gen(random.Random(a.seed * 1000003 + i)).program('T%d' % (a.seed * 1000000 + i)) for i in range(a.n)}
    names = list(files); files['FUZZ'] = FUZZ; chunks = [names[i:i + 250] for i in range(0, len(names), 250)]

    def part(c): return split(oracle.ask({**{'FUZZ': FUZZ}, **{x: files[x] for x in c}}, 'FUZZ', stdin=('\n'.join(c) + '\n\n').encode(), timeout=45))

    def run():
        with ThreadPoolExecutor(4) as ex: return {k: v for d in ex.map(part, chunks) for k, v in d.items()}
    y = run(); print('YottaDB finished', len(y), 'of', a.n)
    empty = sum(not v.strip() for v in y.values())
    if empty > a.n // 50 + 1: sys.exit(f'{empty} programs wrote nothing on YottaDB: the test itself is broken')
    if a.self:
        z = run(); print('same twice', sum(y.get(n) == z.get(n) for n in names))
        for n in [n for n in names if y.get(n) != z.get(n)][:3]: print('  varies', n, y.get(n, b'-')[-300:], '<<>>', z.get(n, b'-')[-300:])
        e = collections.Counter(m.decode() for v in y.values() for m in re.findall(rb'ERR (\w+)', v))
        print('programs with an error', sum(b'ERR ' in v for v in y.values()), 'errors', sum(e.values()), 'lines of output', sum(v.count(b'\n') for v in y.values()), e.most_common(25)); print(files[names[0]]); print(y.get(names[0], b'').decode('latin-1')); return
    o = ours(a.cmd, files, names); big = [n for n in names if b'REC2BIG' in y.get(n, b'')]; bad = [n for n in names if n in y and y[n] != o.get(n) and n not in big]; os.makedirs(os.path.join(ROOT, a.keep), exist_ok=True)
    print(f'{len(y) - len(big) - len(bad)} of {len(y) - len(big)} programs give the same output; {len(big)} left out: they exceed the record size that YottaDB\'s database file was made with')
    for n in bad:
        base = os.path.join(ROOT, a.keep, n); open(base + '.m', 'w', newline='\n').write(files[n]); open(base + '.ydb', 'wb').write(y[n]); open(base + '.ours', 'wb').write(o.get(n, b'(nothing)'))
    first = collections.Counter()
    for n in bad:
        p, q = y[n].split(b'\n'), o.get(n, b'').split(b'\n'); i = next((i for i, (u, v) in enumerate(zip(p, q)) if u != v), min(len(p), len(q)))
        first[(re.sub(rb'[\d.]+', b'9', p[i] if i < len(p) else b'<end>')[:40], re.sub(rb'[\d.]+', b'9', q[i] if i < len(q) else b'<end>')[:40])] += 1
    for (u, v), c in first.most_common(a.show * 4): print(f'  {c}x  YottaDB {u!r}  ours {v!r}')
    print('kept in', a.keep, bad[:a.show])


if __name__ == '__main__': main()
