"""Is `m --check --leaks` right? Random routines run on YottaDB: every variable is set, a label is called, and then one can see which
variables it has changed. Without conditions the check must name exactly those, with conditions at least those.
(A NEW in `F I=1:1:N` counts as one under a condition, because the check does not work out whether the loop runs.)

  python harness/leaks.py [SEED [ROUTINES]] [--cmd target/m-cli/release/m.exe]

The routines stay in work/leaks/<seed>-<time>, a new folder for every run.
"""
import argparse, collections, os, random, re, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import oracle
VARS = 'ABCDEFGH'; LABELS = 3
START = 'START K  S (' + ','.join(VARS) + ')="same" Q\n'
SHOW = 'SHOW N ZV F ZV=' + ','.join(f'"{v}"' for v in VARS) + ' W:$S($D(@ZV)#2=0:1,$D(@ZV)>1:1,1:@ZV\'="same") ZV\n W ! Q\n'


class Routine:
    def __init__(self, r, name, conditions):
        self.r, self.name, self.conditions = r, name, conditions
        self.formals = [r.sample(VARS, r.choice([0, 0, 1, 2])) for _ in range(LABELS)]
        self.function = [r.random() < .3 for _ in range(LABELS)]
        self.lines = [f'{name} Q']
        for i in range(LABELS): self.label(i)

    def val(self): return str(self.r.randint(1, 9))
    def var(self): return self.r.choice(VARS)
    def cond(self): return f':{self.r.choice("01")}' if self.conditions and self.r.random() < .3 else ''

    def call(self, i):
        """To a later label only, so that every program ends."""
        if i + 1 == LABELS: return f'S{self.cond()} {self.var()}={self.val()}'
        j = self.r.randrange(i + 1, LABELS); args = [self.r.choice(['.' + self.var(), self.val()]) for _ in self.formals[j]]
        to = f'L{j + 1}' + self.r.choice(['', '^' + self.name])
        if self.function[j]: return f'S{self.cond()} {self.r.choice(["ZZ", self.var()])}=$${to}({",".join(args)})+1'
        return f'D{self.cond()} {to}' + (f'({",".join(args)})' if args else '')

    def command(self, i):
        k = self.r.random(); v = self.var
        if k < .25: return f'S{self.cond()} {v()}={self.val()}'
        if k < .32: return f'S ({v()},{v()}(1))={self.val()},$P({v()},"^",2)={self.val()}'
        if k < .36: return f'S ZY(1)=5 M {v()}=ZY'
        if k < .55: return 'N ' + ','.join(self.r.sample(VARS, self.r.randint(1, 3)))
        if k < .58: return f'N ({",".join(self.r.sample(VARS, self.r.randint(1, 4)))})'
        if k < .60 and not self.formals[i]: return 'N  S ZZ=1'
        if k < .85: return self.call(i)
        if not self.conditions: return f'S $E({v()},2)={self.val()}'
        return self.r.choice([f'I {self.r.choice("01")} S {v()}={self.val()}', f'I {self.r.choice("01")} {self.call(i)}', f'E  S {v()}={self.val()}'])

    def line(self, i, dots, deep):
        cs = [self.command(i) for _ in range(self.r.randint(1, 3))]; block = False
        if self.r.random() < .2:  # `F A=1:1:2` with any body could fail or never end, because the body may change the counter
            v = self.var; new = self.r.choice(['', f'N {v()} ']); times = self.r.choice('02') if self.conditions else '2'
            cs.append(self.r.choice([f'F {v()}=1,2 ' + self.command(i), f'F  {new}S {v()}=1 Q  ;', f'F ZF=1:1:{times} {new if self.conditions else ""}S {v()}=1', f'F  {new}Q{":1" if self.conditions else ""}  S {v()}=1']))
        elif deep < 2 and self.r.random() < .3: cs.insert(self.r.randint(0, len(cs)), 'D '); block = True
        self.lines.append(' ' + dots + ' '.join(cs))
        if block:
            for _ in range(self.r.randint(1, 3)): self.line(i, dots + '. ', deep + 1)
            if self.r.random() < .2: self.lines += [f' {dots}. Q', f' {dots}. S {self.var()}=9']

    def label(self, i):
        self.lines.append(f'L{i + 1}' + (f'({",".join(self.formals[i])})' if self.formals[i] or self.function[i] else '') + ' ;')
        for _ in range(self.r.randint(1, 5)): self.line(i, '', 0)
        plain = [j for j in range(i + 1, LABELS) if not self.formals[j] and not self.function[j]]; end = self.r.random()
        if self.function[i]: self.lines.append(f' Q {self.val()}')
        elif plain and end < .3: self.lines.append(f' G L{self.r.choice(plain) + 1}')
        elif i + 1 in plain and end < .5: pass
        else: self.lines += [self.r.choice([' Q', f' S {self.var()}=9 Q  S {self.var()}=9'])] + ([f' S {self.var()}=9'] if end > .8 else [])

    def drive(self):
        """Lines for the program that calls every label from outside."""
        for i in range(LABELS):
            to = f'L{i + 1}^{self.name}' + (f'({",".join("1" for _ in self.formals[i])})' if self.formals[i] or self.function[i] else '')
            yield f' D START W "{self.name} L{i + 1} " ' + (f'S ZX=$${to}' if self.function[i] else f'D {to}') + ' D SHOW'


def main():
    a = argparse.ArgumentParser(); a.add_argument('seed', nargs='?', type=int, default=1); a.add_argument('n', nargs='?', type=int, default=400)
    a.add_argument('--cmd', default='target/m-cli/release/m.exe'); a = a.parse_args()
    r = random.Random(a.seed); rs = [Routine(r, f'R{i}', i % 2 == 1) for i in range(a.n)]
    files = {x.name: '\n'.join(x.lines) + '\n' for x in rs}; parts = [rs[i:i + 50] for i in range(0, len(rs), 50)]
    files['ZZGO'] = 'ZZGO ;\n S $ET="W ""ERR "",$ZS,! H"\n' + ''.join(f' D P{i}\n' for i in range(len(parts))) + ' Q\n' + START + SHOW \
        + ''.join(f'P{i} ;\n' + '\n'.join(l for x in p for l in x.drive()) + '\n Q\n' for i, p in enumerate(parts))
    d = f'work/leaks/{a.seed}-{time.strftime("%H%M%S")}'; os.makedirs(d)
    for n, t in files.items(): open(f'{d}/{n}.m', 'w', newline='\n').write(t)

    out = oracle.ask(files, 'ZZGO', timeout=100).decode('latin-1')
    real = {(m[1], m[2]): set(m[3]) for m in re.finditer(r'(?m)^(R\d+) (L\d) ([A-H]*)$', out)}
    if len(real) != a.n * LABELS: sys.exit(f'YottaDB answered {len(real)} of {a.n * LABELS}\n' + out[-1500:])
    said = collections.defaultdict(set); o = subprocess.run([os.path.abspath(a.cmd), '--check', '--leaks', d], capture_output=True, text=True)
    for m in re.finditer(r'(R\d+)\.m:\d+:\d+: (\w+) (\w+)(?:.*callers of (.*))?', o.stdout):
        if m[2] != 'NOTNEWED': sys.exit('an error in a random routine: ' + m[0])
        for l in m[4].split(', '): said[m[1], l].add(m[3])
    exact = more = missed = extra = 0
    for (n, l), want in real.items():
        got = {v for v in said[n, l] if v in VARS}; conditions = int(n[1:]) % 2 == 1
        if got == want: exact += 1
        elif want < got and conditions: more += 1
        else:
            missed += bool(want - got); extra += not want - got
            print(f'{d}/{n}.m {l}: YottaDB changed {sorted(want)}, the check says {sorted(got)}')
    print(f'{len(real)} calls: {exact} exactly as on YottaDB, {more} with more than happened because of a condition, {missed} with something missed, {extra} with too much')
    sys.exit(bool(missed or extra))


main()
