"""Random calls of VistA's own date, string, math, name, address and JSON libraries (XLF*), on YottaDB and on our engine.

  python harness/xlf.py --n 100000 --seed 1 [--cmd "target/m-cli/release/m.exe"] [--only XLFDT,XLFSTR]
  python harness/xlf.py --n 5000 --seed 1 --self       YottaDB against itself, with a count of calls and errors per library

The libraries come from reference/vista-code and are not changed. Left out: what needs the time of day, FileMan's database, files,
a terminal or a DNS server, and XLFSHAN: this copy of it is written for Cache and stops at once on YottaDB. An M error is a result like any other. Mathematical results are compared to the last digit.
"""
import argparse, collections, glob, json, os, random, re, sys
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fuzz, oracle

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DRIVER = '''XLFRUN S $ZCOMPILE="-NOWARNING"
 S U="^",DT=3150101,DUZ=1,DUZ(0)="@" ; set for everyone who signs on to VistA
 S ^XMB(1,1,0)="X^5",^XMB(4.4,5,0)="EST^EASTERN^-5"
 F  R C Q:C=""  S N=$P(C,"|"),C=$P(C,"|",2,999) W !,"##",N,! D ONE
 Q
ONE N (C,U,DT,DUZ) N $ET S $ET="Q:$ST>"_$ST_"&$Q """" Q:$ST>"_$ST_"  D ERR^XLFRUN Q"
 X C
 W:$D(R) "R=",R W:$D(O)#10 !,"O=",O
 N Q S Q="O" F  S Q=$Q(@Q) Q:Q=""  W !,Q,"=",@Q
 Q
ERR W "ERR ",$P($P($ZS,",",3),"-",3) S $EC=""
 Q
'''
q = lambda s: '"' + str(s).replace('"', '""') + '"'
LETTERS = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ'
FAMILY = ['SMITH', "O'BRIEN", 'DE LA CRUZ', 'VAN DYKE', 'Mc Donald', 'SMITH-JONES', 'ST. JOHN', 'LEE', 'NOP', 'GARCIA MARQUEZ', 'X', 'BROWN (TEST)', 'smith', 'ZZ TOP3']
GIVEN = ['JOHN', 'MARY ANN', 'J.', 'JOSE', 'Anne-Marie', 'Q', 'WM', 'NMI', 'NMN', 'ROBERT "BOB"', '', 'DR JOHN', 'I']
SUFFIX = ['JR', 'SR', 'III', 'II', 'MD', 'JR.', '2ND', 'PHD', 'ESQ', 'IV', '3RD', 'V', 'DDS MD']


class Calls:
    def __init__(self, r): self.r = r

    def p(self, x): return self.r.random() < x
    def pick(self, l): return self.r.choice(l)

    def opt(self, *a):
        """Arguments of which a tail may be missing."""
        a = list(a)
        while len(a) > 1 and self.p(.35): a.pop()
        return ','.join(str(x) for x in a)

    def text(self, k=20):
        x = self.r.random(); n = self.r.randint(0, k)
        if x < .1: return ''
        if x < .5: return ''.join(self.pick(LETTERS + '    ') for _ in range(n))
        if x < .7: return ''.join(self.pick(' .,-_xX0') for _ in range(n))
        return ''.join(chr(self.r.randint(32, 126)) for _ in range(n)).replace('|', '!')

    def num(self, big=1000):
        x = self.r.random()
        if x < .3: return str(self.r.randint(0, 12))
        if x < .55: return str(self.r.randint(-big, big))
        if x < .9: return repr(round(self.r.uniform(-big, big), self.r.randint(1, 8)))
        return self.pick(['0', '.5', '-.001', '1E3', '99999999', '1.000000001', '-1'])

    def date(self):
        y = self.r.randint(141, 420) if self.p(.3) else self.r.randint(280, 330); x = self.r.random()
        m, d = self.r.randint(1, 12), self.r.randint(1, 28 if self.p(.8) else 31)
        if x < .06: m = d = 0
        elif x < .1: d = 0
        elif x < .16: m, d = self.pick([(2, 29), (12, 31), (1, 1), (2, 28), (3, 1)])
        s = f'{y:03d}{m:02d}{d:02d}'
        if self.p(.65): s += '.' + self.pick(['24', '000001', '12', '0930', '235959', '1', '08', f'{self.r.randint(0, 23):02d}{self.r.randint(0, 59):02d}{self.r.randint(0, 59):02d}'])
        return s if self.p(.97) else self.pick(['0', '', 'ABC', '9999999', '1410101', '4141016', '-5'])

    def horolog(self): return q('%d,%d' % (self.pick([self.r.randint(2, 99999), self.r.randint(50000, 70000)]), self.pick([0, 86399, self.r.randint(0, 86399), 86400])) if self.p(.93) else self.pick(['', '1,5', '64000', '100000,3', ',', '60000,']))
    def format(self): return q(self.pick('1234567') + ''.join(self.r.sample('DFMPSZ', self.r.randint(0, 3))) if self.p(.93) else self.pick(['', '0', '8', '9Z', 'D']))
    def add(self): return self.pick(['', '0', '1', '-1', '30', '-400', '24', '1.5', str(self.r.randint(-5000, 5000))])

    def XLFDT(self):
        k = self.r.randrange(18); D, H = lambda: q(self.date()), self.horolog; f = '$$%s^XLFDT(%s)'
        if k == 0: return f % ('HTFM', self.opt(H(), self.pick('01')))
        if k == 1: return f % ('FMTH', self.opt(D(), self.pick('01')))
        if k in (2, 3): return f % ('HTE', self.opt(H(), self.format()))
        if k in (4, 5, 6): return f % ('FMTE', self.opt(D(), self.format()))
        if k == 7: return f % ('FMTHL7', D())
        if k in (8, 9):
            y = self.pick([str(self.r.randint(1841, 2114)), '2000', '1999']); s = y + ''.join(f'{self.r.randint(a, b):02d}' for a, b in [(1, 12), (1, 28), (0, 23), (0, 59), (0, 59)][:self.r.randint(0, 5)])
            return f % ('HL7TFM', self.opt(q(s + self.pick(['', '', '-0500', '+0530', '-0800', '.123', '+00', '+0000'])), q(self.pick(['', 'L', 'U', 'LU'])), self.pick(['0', '0', '0', '1'])))
        if k == 10: return f % ('DOW', self.opt(D(), self.pick('01')))
        if k == 11: return f % ('FMDIFF', self.opt(D(), D(), self.pick('1234')))
        if k == 12: return f % ('HDIFF', self.opt(H(), H(), self.pick('1234')))
        if k == 13: return f % ('HADD', self.opt(H(), *(self.add() for _ in range(4))))
        if k in (14, 15): return f % ('FMADD', self.opt(D(), *(self.add() for _ in range(4))))
        if k == 16: return f % ('SEC', self.pick([D, H])())
        return f % ('%H', self.pick([str(self.r.randint(0, 9 * 10 ** 9)), self.num()]))

    def XLFDT2(self):
        n = self.r.randint(1, 40); t = self.pick(['@9AM', '@12:30PM', '@0800', '', '@23:59'])
        s = self.pick([f'{n}D', f'{n}W', f'{n}M', f'{n}H', f'{n}S', f'{n}\'', f'{self.r.randint(1, 3)}M({self.r.randint(1, 31)}{t})', f'1M(L{t})', f'1M(1M,2W,L{t})', f'M,W,F{t}', f'D{t}', f'E{t}', 'U,S', self.date(), self.date() + ',' + self.date(), self.text(6)])
        return '$$SCH^XLFDT(%s,%s)' % (q(s), q(self.date())) if self.p(.7) else '$$WITHIN^XLFDT(%s,%s)' % (q(self.pick(['M', 'D', 'E', 'M,T,W', 'M-F', 'D@0800-1600', 'M@8AM-5PM', s])), q(self.date()))

    def XLFSTR(self):
        k = self.r.randrange(15); T = lambda n=20: q(self.text(n)); f = '$$%s^XLFSTR(%s)'; W = lambda: self.pick([str(self.r.randint(0, 30)), q(str(self.r.randint(0, 25)) + 'T'), '-1', '0'])
        if k < 2: return f % (self.pick(['UP', 'LOW', 'INVERT', 'QUOTE']), T(40))
        if k == 2: return f % ('STRIP', self.opt(T(), T(4)))
        if k == 3: return f % ('REPEAT', self.opt(T(5), self.pick(['0', '1', '3', '20', '100', '-1', '2.5'])))
        if k == 4: return {'code': 'S R=$$SPLIT^XLFSTR(%s,%s,%s) S O(1)=$G(V1),O(2)=$G(V2),O(3)=$G(V3)' % (T(30), q(self.pick([',', ' ', '-', 'x', ''])), q(self.pick(['V1,V2,V3', 'V1;V2', 'V1,,V3', 'V2'])))}
        if k in (5, 6): return {'code': 'S ' + ','.join('S(%s)=%s' % (q(self.text(3) or 'a'), T(5)) for _ in range(self.r.randint(1, 4))) + ' S R=$$REPLACE^XLFSTR(%s,.S)' % T(40)}
        if k < 11: return f % (self.pick(['RJ', 'LJ', 'CJ']), T() + ',' + self.opt(W(), q(self.pick([' ', '0', '*', '', '.-']))))
        if k < 13: return f % ('TRIM', self.opt(T(), q(self.pick(['L', 'R', 'LR', 'l', ''])), q(self.pick([' ', '0', 'x', '.']))))
        return f % (self.pick(['SENTENCE', 'TITLE']), T(60))

    def XLFMTH(self):
        P = self.pick(['', '', '4', '8', '10', '12', '15']); a = lambda x: x + (',' + P) * bool(P); f = '$$%s^XLFMTH(%s)'; k = self.r.randrange(12)
        if k == 0: return f % ('ABS', self.num())
        if k == 1: return f % (self.pick(['LN', 'LOG', 'SQRT']), a(self.num(10000).lstrip('-') if self.p(.9) else self.num()))
        if k == 2: return f % ('EXP', a(repr(round(self.r.uniform(-20, 40), 4))))
        if k == 3: return f % ('PWR', a(self.num(20).lstrip('-') + ',' + repr(round(self.r.uniform(-4, 6), 2))))
        if k == 4: return f % (self.pick(['E', 'PI']), P or '5')
        if k == 5: return f % ('SD', ','.join([repr(round(self.r.uniform(0, 900), 3)), repr(round(self.r.uniform(0, 90000), 3)), str(self.r.randint(0, 30))]))
        if k == 6: return f % (self.pick(['MIN', 'MAX']), self.num() + ',' + self.num())
        if k == 7: return f % ('DMSDEC', a(q('%d:%d:%d' % (self.r.randint(-360, 360), self.r.randint(0, 59), self.r.randint(0, 59))))) if self.p(.5) else f % ('DECDMS', a(self.num(360)))
        if k == 8: return f % (self.pick(['DTR', 'RTD']), a(self.num(720)))
        if k < 11: d = self.p(.5); return f % (self.pick(['SIN', 'COS', 'TAN', 'SEC', 'CSC', 'COT']) + 'DEG' * d, a(self.num(720) if d else repr(round(self.r.uniform(-10, 10), 4))))
        d = self.p(.5); n = self.pick(['ASIN', 'ACOS', 'ATAN', 'ACOT', 'ASEC', 'ACSC']); return f % (n + 'DEG' * d, a(repr(round(self.r.uniform(-1.1, 1.1) if n in ('ASIN', 'ACOS') else self.r.uniform(-9, 9), 5))))

    def XLFHYPER(self):
        P = self.pick(['', '', '6', '10', '12']); return '$$%s^XLFHYPER(%s)' % (self.pick(['SINH', 'COSH', 'TANH', 'CSCH', 'SECH', 'COTH', 'ASINH', 'ACOSH', 'ATANH', 'ACOTH', 'ASECH', 'ACSCH']), repr(round(self.r.uniform(-6, 6) if self.p(.6) else self.r.uniform(-1, 1), 4)) + (',' + P) * bool(P))

    def XLFCRC(self): return '$$%s^XLFCRC(%s)' % (self.pick(['CRC32', 'CRC16']), self.opt(q(self.text(60)), str(self.r.randint(0, 2 ** 32 - 1) if self.p(.5) else self.r.randint(0, 65535))))

    def XLFUTL(self):
        k = self.r.randrange(6); n = str(self.r.randint(0, 10 ** self.r.randint(1, 14))); g = q(self.pick(['^G', 'A', '^XX', '%Z']) + ('(' + ','.join(self.pick([self.num(), q(self.text(6)), '1', '"a,b"', '""""']) for _ in range(self.r.randint(1, 4))) + ')') * self.p(.9))
        if k == 0: return '$$CCD^XLFUTL(%s)' % self.pick([n, n, q(self.text(6)), '-5', '1.5'])
        if k == 1: return '$$VCD^XLFUTL(%s)' % n
        if k == 2: return '$$QL^XLFUTL(%s)' % g
        if k == 3: return '$$QS^XLFUTL(%s,%s)' % (g, self.pick(['0', '1', '2', '3', '-1', '9']))
        b = self.r.randint(2, 16); d = ''.join(self.pick('0123456789ABCDEF'[:b] if self.p(.9) else '0123456789ABCDEFG') for _ in range(self.r.randint(1, 10)))
        return '$$BASE^XLFUTL(%s,%d,%d)' % (q(d), b if self.p(.95) else 17, self.r.randint(1, 17)) if k < 5 else '$$CNV^XLFUTL(%s,%d)' % (n, b)

    def XLFMSMT(self):
        v = self.num(5000) if self.p(.95) else q(self.text(5)); u = lambda l: q(self.pick(l) if self.p(.96) else self.text(3)); c = lambda l: [x.lower() if self.p(.3) else x for x in l]; k = self.r.randrange(5); f = '$$%s^XLFMSMT(%s)'
        for i, (n, l) in enumerate([('WEIGHT', ['T', 'KG', 'G', 'MG', 'TN', 'LB', 'OZ', 'GR']), ('LENGTH', ['KM', 'M', 'CM', 'MM', 'MI', 'YD', 'FT', 'IN']), ('VOLUME', ['KL', 'HL', 'DAL', 'L', 'DL', 'CL', 'ML', 'CF', 'CI', 'GAL', 'QT', 'PT', 'C', 'OZ']), ('TEMP', ['F', 'C'])]):
            if k == i: return f % (n, ','.join([v, u(c(l)), u(c(l))]))
        return f % ('BSA', '%s,%s' % (round(self.r.uniform(50, 210), 1), round(self.r.uniform(3, 200), 1)))

    def XLFIPV(self):
        h = lambda: '%x' % self.r.randint(0, 65535) if self.p(.7) else self.pick(['0', '0000', '1', 'ffff', 'FFFF', '00AB'])
        four = '.'.join(str(self.r.randint(0, 255) if self.p(.95) else self.pick([256, 999, '01', ''])) for _ in range(4 if self.p(.95) else self.r.randint(1, 5)))
        six = [h() for _ in range(8)]
        if self.p(.5): i = self.r.randint(0, 7); six[i:self.r.randint(i + 1, 8)] = ['']; six = [''] * (six[0] == '') + six + [''] * (six[-1] == '')
        a = self.pick([four, four, ':'.join(six), ':'.join(six), '::ffff:' + four, '::1', '::', self.text(12), '127.0.0.1'])
        return '$$%s^XLFIPV(%s)' % (self.pick(['VALIDATE', 'FORCEIP4', 'FORCEIP6']), q(a))

    def name(self):
        s = self.pick(FAMILY) + self.pick([',', ',', ',', ', ', ' ,', ' ']) + self.pick(GIVEN)
        for l, w in ((GIVEN, .4), (SUFFIX, .4)): s += (' ' + self.pick(l)) * self.p(w)
        return s if self.p(.95) else self.text(25)

    def XLFNAME(self):
        k = self.r.randrange(8); n = q(self.name()); L = 'L%d' % self.r.randint(5, 40)
        parts = 'S N("FAMILY")=%s,N("GIVEN")=%s,N("MIDDLE")=%s,N("SUFFIX")=%s,N("PREFIX")=%s,N("DEGREE")=%s ' % tuple(q(x) for x in (self.pick(FAMILY), self.pick(GIVEN), self.pick(GIVEN), self.pick(SUFFIX + ['']), self.pick(['', 'DR', 'Mr.']), self.pick(['', 'MD', 'RN'])))
        if k < 2: return {'code': f'S N={n} D STDNAME^XLFNAME(.N,{q("".join(self.r.sample("CFGP", self.r.randint(0, 3))))},.A) M O=N,O("A")=A'}
        if k == 2: return {'code': parts + 'S R=$$BLDNAME^XLFNAME(.N,%s)' % self.pick(['30', '10', '20', '3', '35'])}
        if k == 3: return {'code': f'S N={n} S R=$$HLNAME^XLFNAME(.N,{q(self.pick(["", "S", L, "S" + L]))},{q(self.pick(["^", "~", ""]))}) M O=N'}
        if k == 4: return {'code': f'S N={q("^".join(self.pick(l) for l in (FAMILY, GIVEN, GIVEN, SUFFIX))[:60])} S R=$$FMNAME^XLFNAME(.N,{q(self.pick(["", "S", "C", "CS", L, "M"]))},"^") M O=N'}
        if k < 7: return {'code': (parts if self.p(.6) else f'S N={n} ') + 'S R=$$NAMEFMT^XLFNAME(.N,%s,%s,%s)' % (q(self.pick('FGHO')), q(''.join(self.r.sample('CDMPRS', self.r.randint(0, 3))) + L * self.p(.4)), q(self.pick(['^', ',', '', ' '])))}
        return {'code': f'S N={n} S R=$$FORMAT^XLFNAME7(.N,{self.pick("135")},{self.r.randint(3, 40)},{self.pick("01")},{self.pick("0123")},.A,{self.pick("01")},{self.pick("012")}) M O=N,O("A")=A'}

    def value(self, d=2):
        x = self.r.random()
        if d and x < .25: return {self.text(8) or 'k': self.value(d - 1) for _ in range(self.r.randint(0, 4))}
        if d and x < .4: return [self.value(d - 1) for _ in range(self.r.randint(0, 4))]
        return self.pick([True, False, None, self.text(20), self.r.randint(-10 ** 6, 10 ** 6), round(self.r.uniform(-9, 9), 3), 1e21, 'a"b\\c/\n\t', '\u00e9', '007', '1E5', ''])

    def XLFJSON(self):
        if self.p(.6):
            s = json.dumps({'a': self.value(), 'b': self.value()} if self.p(.9) else self.value(3), ensure_ascii=True, separators=self.pick([(',', ':'), (', ', ': ')]))
            if self.p(.12) and s: i = self.r.randrange(len(s)); s = s[:i] + s[i + 1:]
            return {'code': f'S J={q(s[:1500].replace("|", "!"))} D DECODE^XLFJSON("J","O","E") M O("E")=E'}
        def walk(v, sub):
            if isinstance(v, (dict, list)):
                for i, (k, x) in enumerate(v.items() if isinstance(v, dict) else enumerate(v, 1)): yield from walk(x, sub + [q(k.replace('\n', '')) if isinstance(k, str) else str(k)])
            else: yield 'S T(%s)=%s' % (','.join(sub), q(str(v).replace('\n', ' ').replace('\u00e9', 'e'))) + (' S T(%s,"\\s")=""' % ','.join(sub) if self.p(.1) else '')
        return {'code': ' '.join(walk({'r': self.value(), 's': self.value()}, [])) + ' D ENCODE^XLFJSON("T","O","E") M O("E")=E'}



WEIGHT = dict(XLFDT=30, XLFDT2=8, XLFSTR=18, XLFMTH=10, XLFHYPER=2, XLFCRC=4, XLFUTL=7, XLFMSMT=5, XLFIPV=6, XLFNAME=14, XLFJSON=8)


def main():
    a = argparse.ArgumentParser(); a.add_argument('--n', type=int, default=20000); a.add_argument('--seed', type=int, default=1); a.add_argument('--self', action='store_true'); a.add_argument('--only')
    a.add_argument('--cmd', default='target/m-cli/release/m.exe'); a.add_argument('--jobs', type=int, default=8); a = a.parse_args()
    r = random.Random(a.seed); g = Calls(r); libs = a.only.split(',') if a.only else list(WEIGHT); case, lib = {}, {}
    for i in range(a.n):
        l = r.choices(libs, [WEIGHT[x] for x in libs])[0]; c = getattr(g, l)(); n = 'T%d' % i; lib[n] = l; case[n] = c['code'] if isinstance(c, dict) else 'S R=' + c
    files = {os.path.basename(f)[:-2]: open(f, encoding='latin-1', newline='').read().replace('\r', '') for f in glob.glob(os.path.join(ROOT, 'reference/vista-code/Packages/Kernel/Routines/XLF*.m'))}
    for n, f in ('%DT', 'DIDT'), ('%DTC', 'DIDTC'): files[n] = open(os.path.join(ROOT, f'reference/vista-code/Packages/VA FileMan/Routines/{f}.m'), encoding='latin-1', newline='').read().replace('\r', '')  # their names when installed
    files['XLFRUN'] = DRIVER; line = lambda n: n + '|' + case[n]; chunks = [list(case)[i:i + 2500] for i in range(0, a.n, 2500)]

    def ydb(c): return fuzz.split(oracle.ask(files, 'XLFRUN', stdin=('\n'.join(map(line, c)) + '\n\n').encode('latin-1'), timeout=50))
    def both(f):
        with ThreadPoolExecutor(a.jobs) as ex: return {k: v for d in ex.map(f, chunks) for k, v in d.items()}
    y = both(ydb); o = both(ydb if a.self else lambda c: fuzz.ours(a.cmd, files, c, 'XLFRUN', line))
    t = collections.defaultdict(collections.Counter); err = collections.Counter(); bad = []
    for n in case:
        c = t[lib[n]]; c['calls'] += 1; e = re.search(rb'^ERR (\w+)', y.get(n, b''), re.M)
        if n not in y: c['no answer from YottaDB'] += 1; continue
        if e: c['error'] += 1; err[lib[n] + ' ' + e.group(1).decode()] += 1
        if y[n] == o.get(n): c['same'] += 1
        else: bad.append(n)
    for l in libs: print(f'{l:9}', dict(t[l]))
    print(f"ALL {sum(c['same'] for c in t.values())} of {a.n} the same; errors in YottaDB:", err.most_common(14))
    kinds = collections.Counter((lib[n], re.sub(r'\(.*', '', re.sub(r'^.*?(\$\$|D )(\w+\^)', r'\2', case[n]))) for n in bad); print('differ by call', kinds.most_common(20)) if bad else None
    os.makedirs(os.path.join(ROOT, 'work/xlf'), exist_ok=True)
    with open(os.path.join(ROOT, 'work/xlf/differ.txt'), 'w', encoding='latin-1', errors='replace') as f:
        for n in bad: f.write(f"{lib[n]} {case[n]}\n  YottaDB {y[n].decode('latin-1')}\n  ours    {o.get(n, b'(nothing)').decode('latin-1')}\n")
    if a.self:
        for l in libs:
            n = next(n for n in case if lib[n] == l and n in y); print(' ', case[n][:150], '=>', y[n][:120])


if __name__ == '__main__': main()
