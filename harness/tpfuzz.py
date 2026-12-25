"""Random transaction programs on YottaDB and on our engine: nested TSTARTs with and without restart and saved variables, TCOMMIT,
TROLLBACK (all, to a level, by one), TRESTART, errors with traps that restart, roll back, commit or go on, subroutines that start or
end a transaction for their caller, NEW, LOCK and $INCREMENT inside. Compared: a trace of $TLEVEL and $TRESTART, errors, all locals and globals.

  python harness/tpfuzz.py --n 3000 --seed 1 --cmd <m.exe>
  python harness/tpfuzz.py --n 1000 --seed 1 --self        YottaDB against itself, with a count of what the programs do

"same line" in the result: programs in which something stands behind a TSTART on its line. YottaDB behaves differently there after a TRESTART from a trap.
"""
import argparse, collections, os, random, re, sys
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fuzz, oracle

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUN = '''TPRUN S $ZCOMPILE="-NOWARNING"
 F  R N Q:N=""  W !,"##",N,! D ONE
 Q
ONE N (N)
 N $ET S $ET="D ERR^TPRUN Q"
 L  K ^G,^H S (A,B,C)=0,^G=0 F I=1:1:3 S ^G(I)=I
 D @("^"_N)
 W !,"END ",$TL,"/",$TR TRO:$TL  D DUMP Q
ERR W " ERR ",$P($P($ZS,",",3),"-",3),$TL,"/",$TR S $EC="" TRO:$TL  D DUMP Q
DUMP N G,Q W !,"A=",$G(A,"-")," B=",$G(B,"-")," C=",$G(C,"-")
 F G="^G","^H" S Q=G W:$D(@G)#10 !,G,"=",@G F  S Q=$Q(@Q) Q:Q=""  W !,Q,"=",@Q
 Q
'''


class Gen:
    def __init__(self, r): self.r = r; self.n = 0
    def pick(self, a): return self.r.choice(a)
    def p(self, x): return self.r.random() < x
    def glo(self): return self.pick(['^G(1)', '^G(2)', '^G(3)', '^G', '^H', '^H(A)', '^G(1,B)', '^H("x",1)'])
    def val(self): return self.pick(['A', 'B', 'C', 'A+1', '$G(%s)' % self.glo(), '$G(%s)+1' % self.glo(), '$TL', '$TR', '$D(%s)' % self.glo(), '7', '"t"', '$O(^G(""))', '$O(^G(A))'])
    def cond(self): return self.pick(['', '', '', '', ':$TR<1', ':$TR', ':A<2', ':$TL', ':$TL>1', ':B'])

    def work(self):
        k = self.r.randrange(100); c = self.cond()
        if k < 30: return f'S{c} {self.glo()}={self.val()}'
        if k < 50: v = self.pick('ABC'); return f'S{c} {v}={self.pick([v + "+1", v + "+1", self.val()])}'
        if k < 60: return f'K{c} ' + self.pick([self.glo(), self.glo(), '^G', 'A', '(A,B,ER)'])
        if k < 67: return f'S{c} {self.pick("ABC")}=$I({self.pick([self.glo(), "A"])})'
        if k < 71: return f'M{c} ^H=^G' if self.p(.5) else f'M{c} ^G(2)=^H'
        if k < 76: return f'N{c} ' + self.pick('ABC')
        if k < 80: return self.pick(['L +^G:0', 'L -^G', 'L ^H:0', 'L '])
        if k < 85: return f'S{c} C=1/{self.pick(["0", "A", "$TR", "$TR", "B"])}'
        if k < 87: return f'W{c} $G(^Q),^Q'
        return f'W{c} " ",{self.pick(["A", "B", "$G(^G(1))", "$G(^H)", "$T", "$REFERENCE", "$STACK"])}'

    def start(self): return 'TS' + self.pick(['', ' ()', ' ()', ' ()', ' *', ' *', ' A', ' (A,B)', ' (B):SERIAL', ' ():(SERIAL:TRANSACTIONID="BATCH")', ':$TL<2 ()'])

    def finish(self):
        k = self.r.randrange(100)
        if k < 12: return 'TC'
        if k < 45: return self.pick(['TRE:$TL&($TR<1)', 'TRE:$TL&($TR<2)', 'TRE:$TL&($TR<3)'])
        if k < 50: return 'TRE:$TR<%d' % self.r.randint(1, 3)
        if k < 55: return 'TRO'
        if k < 65: return 'TRO:$TL ' + self.pick(['1', '-1', '0', '$TL-1', '2'])
        if k < 90: return 'TC:$TL'
        return self.pick(['TRE:$TL&($TR<2)', 'TRO:$TL', 'TC:$TR', 'TRO:$TR>1'])

    def trap(self):
        act = self.pick(['TRO:$TL  Q', 'TRE:$TL&($TR<2)  TRO:$TL  Q', 'TRE:$TL&($TR<1)  Q', 'TC:$TL  Q', 'Q', 'TRO:$TL>1 -1 Q', 'S A=A+1 TRE:$TL&($TR<2)  TC:$TL  Q', 'G TRAP'])
        return 'N $ET S $ET="S ER=$G(ER)+1 W "" e"",$P($P($ZS,"","",3),""-"",3) S $EC="""" TRO:$TL&(ER>4)  Q:ER>4  ' + act + '"'  # ER: a QUIT with an open transaction fails again and again

    def body(self, depth):
        o = [' ' + self.start()] if self.p(.8 if not depth else .4) else []; depth += len(o); tr = ' W " ",$TL,"/",$TR'
        for _ in range(self.r.randint(2, 6)):
            k = self.r.randrange(100)
            if k < 14: o.append(' ' + (self.start() if self.p(.75) else self.start() + (' ' if self.p(0) else '  ') + self.work())); depth += 1
            elif k < 42: o.append(' ' + self.finish() + '  ' + (self.work() if self.p(.2) else 'W "."'))
            elif k < 52 and self.subs: o.append(f' D{self.cond()} {self.pick(self.subs)}')
            elif k < 58 and self.subs: o.append(f' D  W "<"'); o.append(' . ' + self.work()); o.append(' . ' + self.pick([self.start(), self.finish(), self.work()]))
            else: o.append(' ' + ' '.join(self.work() for _ in range(self.r.randint(1, 2))))
            if self.p(.5): o.append(tr)
        for _ in range(min(depth, 3)):
            if self.p(.85): o.append(' ' + (self.finish() if self.p(.5) else 'TC:$TL'))
            if self.p(.3): o.append(' ' + self.work())
        return o

    def program(self, name):
        self.subs = ['S%d' % i for i in range(self.r.randint(0, 3))]; subs = self.subs; o = [f'{name} ;']
        if self.p(.8): o.append(' ' + self.trap())
        o += self.body(0) + [' W " done" Q']
        for i, s in enumerate(subs):
            self.subs = subs[i + 1:]; o.append(s + ' ' + (self.trap() if self.p(.5) else ';')); o += self.body(1 if self.p(.5) else 0) + [' Q']
        return '\n'.join(o + ['TRAP W " trap",$TL,"/",$TR', ' TRO:$TL', ' Q']) + '\n'


def same_line(src): return bool(re.search(r'(?m)^(\S+ | [ .]*)TS\S*( \S+ +| {2,})[^ ;]', src))


def main():
    a = argparse.ArgumentParser(); a.add_argument('--n', type=int, default=1000); a.add_argument('--seed', type=int, default=1); a.add_argument('--self', action='store_true')
    a.add_argument('--cmd'); a.add_argument('--jobs', type=int, default=4); a.add_argument('--keep', default='work/tpfuzz'); a = a.parse_args()
    files = {'T%d' % (a.seed * 1000000 + i): Gen(random.Random(a.seed * 1000003 + i)).program('T%d' % (a.seed * 1000000 + i)) for i in range(a.n)}
    names = list(files); chunks = [names[i:i + 250] for i in range(0, len(names), 250)]

    def part(c): return fuzz.split(oracle.ask({'TPRUN': RUN, **{x: files[x] for x in c}}, 'TPRUN', stdin=('\n'.join(c) + '\n\n').encode(), timeout=240))

    def run():
        with ThreadPoolExecutor(a.jobs) as ex: return {k: v for d in ex.map(part, chunks) for k, v in d.items()}
    y = run(); whole = [n for n in names if b'\nA=' in y.get(n, b'')]; print('YottaDB finished', len(whole), 'of', a.n)
    if len(whole) < a.n * .95: print(files[names[0]], y.get(names[0]), [n for n in names if n not in whole][:5]); sys.exit('too many programs did not end on YottaDB: the test itself is broken')
    if a.self:
        z = run(); t = b'\n'.join(y.values()); print('same twice', sum(y.get(n) == z.get(n) for n in names)); print('errors', collections.Counter(m.decode() for m in re.findall(rb'(?: e|ERR )([A-Z]\w+?)(?=\d?/|\d| |$)', t)).most_common(20))
        print('restarted', sum(bool(re.search(rb'\d/[1-9]', v)) for v in y.values()), 'nested', sum(bool(re.search(rb'[2-9]/\d', v)) for v in y.values()), 'open at the end', sum(bool(re.search(rb'END [1-9]', v)) for v in y.values())); print(files[names[1]], y[names[1]].decode('latin-1')); return
    o = fuzz.ours(a.cmd, {'TPRUN': RUN, **files}, names, main='TPRUN'); os.makedirs(os.path.join(ROOT, a.keep), exist_ok=True)
    for what, ns in (('TSTART alone on its line', [n for n in whole if not same_line(files[n])]), ('same line', [n for n in whole if same_line(files[n])])):
        bad = [n for n in ns if y[n] != o.get(n)]; print(f'{what}: {len(ns) - len(bad)} of {len(ns)} the same', bad[:8])
        for n in bad:
            b = os.path.join(ROOT, a.keep, n); open(b + '.m', 'w', newline='\n').write(files[n]); open(b + '.ydb', 'wb').write(y[n]); open(b + '.ours', 'wb').write(o.get(n, b'(nothing)'))


if __name__ == '__main__': main()
