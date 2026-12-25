"""Is `m --sql` right? FileMan itself says so, running on YottaDB with the same VistA.

  python harness/sql.py fields SEED COUNT      random (file, record, field) reads against GETS^DIQ, stored and readable values
  python harness/sql.py queries SEED COUNT     random queries against a separate checker that filters what GETS^DIQ gave

Needs target/m-cli/release/examples/asks.exe (cargo build --release -p m-sql --example asks), a database of ours (--db, usual
work/vista/db) and one of YottaDB with the same content in WSL (--dat, usual ~/mrust/vista/db/m.dat). Differences go to work/sql/. With --sum the
database's checksum before and after is shown as well.
"""
import os, random, re, subprocess, sys, time
from collections import Counter
from decimal import Decimal

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); W = f'{ROOT}/work/sql'
BASE = ROOT.split('/work/wt')[0].split('\\work\\wt')[0]
ASKS = f'{ROOT}/target/m-cli/release/examples/asks.exe'
SUM = ['--sum'] if '--sum' in sys.argv else []
LIMIT = 100  # seconds for FileMan
LOW = {'creationflags': subprocess.IDLE_PRIORITY_CLASS} if os.name == 'nt' else {}

# Common to both routines: a generator whose numbers depend on the seed alone, fields, and values with their length before them.
COMMON = r'''
RND(N) S SEED=SEED*16807#2147483647 Q SEED#N
PUT(X) W $L(X),":",X Q
INIT ;
 S U="^",DUZ=.5,DUZ(0)="@",IO=$P,IOM=80,DTIME=1 D DT^DICRW
 S F=0 F  S F=$O(^DIC(F)) Q:F'=+F  S GL=$G(^DIC(F,0,"GL")) I GL]"",$D(^DIC(F,0))#10,$D(^DD(F)),$O(@(GL_"0)"))=+$O(@(GL_"0)")),$O(@(GL_"0)")) S FILES=$G(FILES)+1,FILES(FILES)=F
 Q
FIELDS(F) ;ordinary fields of a file
 N FI,T,P S N(F)=0,FI=0 F  S FI=$O(^DD(F,FI)) Q:FI'=+FI  S T=$P($G(^DD(F,FI,0)),U,2),P=$P($G(^(0)),U,4) I T'="",'T,T'["C",FI=.001!(P[";") S N(F)=N(F)+1,N(F,N(F))=FI
 Q
CODE(F,FI,V) ;can M code be needed to make it readable? As far as pointers lead to one file each, the dictionary says so for all values
 N T,G,I,C,ALL S C=0,ALL=1
 F  S T=$P($G(^DD(F,FI,0)),U,2) S:F=.2 T="" S:T["O"&($G(^DD(F,FI,2))'="")!(T["t") C=1 Q:C!(T'["P"&(T'["V"))  D  Q:G=""
 . S:T'["P" ALL=0 S G=$S(T["P":$P(^DD(F,FI,0),U,3),1:$P(V,";",2)),I=+V Q:G=""  I 'ALL I 'V!'$D(@(U_G_"I)")) S G="" Q
 . S F=$S(G="DIC(.2,":.2,T["P":+$P(T,"P",2),1:+$P($G(@(U_G_"0)")),U,2)),FI=.01,V=$P($G(@(U_G_"I,0)")),U) S:V=""&'ALL G="" S:'$D(^DD(F,.01,0)) G=""
 Q C
GET(F,I,FI,HOW,ERR) ;
 N A,E S ERR="" D GETS^DIQ(F,I_",",FI,HOW,"A","E") S:$D(E("DIERR")) ERR=$G(E("DIERR",1)) Q $G(A(F,I_",",FI,HOW))
'''
FIELDS = r'''SQLFLD ;random reads
 N SEED,N,F,FI,GL,I,K,L,X,V,T,ERR S SEED=$P($ZCMDLINE," "),MANY=$P($ZCMDLINE," ",2),$ET="W ""ERROR "",$ZS,! H" F I=1:1:9 S X=$$RND(9)
 D INIT S OUT=$P($ZCMDLINE," ",3) O OUT:(NEWVERSION:STREAM:NOWRAP:RECORDSIZE=1048576) U OUT:(WIDTH=1048576:NOWRAP)
 U $P W FILES," files with records, $H ",$H,! U OUT
 S K=0 F  Q:K=MANY  S F=FILES($$RND(FILES)+1) D:'$D(N(F)) FIELDS(F) I N(F) D
 . S GL=^DIC(F,0,"GL"),L="" F  S L=$O(@(GL_"L)"),-1) Q:L=+L!(L="")
 . S X=$$RND(L\1+1),I=$O(@(GL_"X)")) S:I'=+I I=$O(@(GL_"0)"))
 . F T=1:1:8 S FI=N(F,$$RND(N(F))+1),V=$$GET(F,I,FI,"I",.ERR) Q:V'=""
 . S K=K+1 D PUT(F),PUT(I),PUT(FI),PUT(V),PUT(ERR) S X=$$CODE(F,FI,V) D PUT(X) S V="",ERR="" S:'X V=$$GET(F,I,FI,"E",.ERR) D PUT(V),PUT(ERR) W !
 C OUT W K," reads",! Q
''' + COMMON
TABLES = r'''SQLTAB ;whole tables
 N SEED,N,F,FI,GL,I,K,L,X,V,T,ERR S SEED=$P($ZCMDLINE," "),MANY=$P($ZCMDLINE," ",2),$ET="W ""ERROR "",$ZS,! H" F I=1:1:9 S X=$$RND(9)
 D INIT S OUT=$P($ZCMDLINE," ",3) O OUT:(NEWVERSION:STREAM:NOWRAP:RECORDSIZE=1048576) U OUT:(WIDTH=1048576:NOWRAP)
 S K=0 F  Q:K=MANY  S F=FILES($$RND(FILES)+1) I '$D(N(F)) D FIELDS(F) I N(F) D
 . S GL=^DIC(F,0,"GL"),L=0,I=0 F  S I=$O(@(GL_"I)")) Q:I'=+I  S L=L+1 Q:L>600
 . Q:L<3!(L>600)  S K=K+1 K C S C=0 F T=1:1:20 Q:C=6  S FI=N(F,$$RND(N(F))+1) I '$D(C("B",FI)) S C=C+1,C(C)=FI,C("B",FI)="" 
 . D PUT(F),PUT(C),PUT(L) F T=1:1:C D PUT(C(T)),PUT($P(^DD(F,C(T),0),U,2))
 . W ! S I=0 F  S I=$O(@(GL_"I)")) Q:I'=+I  D PUT(I) F T=1:1:C S V=$$GET(F,I,C(T),"I",.ERR) D PUT(V),PUT(ERR) S X=$$CODE(F,C(T),V) D PUT(X) S V="",ERR="" S:'X V=$$GET(F,I,C(T),"E",.ERR) D PUT(V)
 . W !
 C OUT W K," tables",! Q
''' + COMMON


def wsl(p): return '/mnt/' + p[0].lower() + p[2:].replace('\\', '/')


def fileman(name, src, seed, many, dat):
    """Runs the routine on a copy of the database, so that nothing FileMan does can stay."""
    out = f'{W}/{name}-{seed}.dat'; sh = f'''set -e
M=~/mrust; V=$M/vista; D=/dev/shm/sql-{name}-{seed}; rm -rf $D; mkdir -p $D/r $D/o; cd $D; trap 'rm -rf $D' EXIT
export ydb_dist=$M/yottadb gtm_dist=$M/yottadb ydb_gbldir=$D/m.gld ydb_lct_stdnull=1 ydb_tmp=/tmp TERM=xterm LC_ALL=C PATH=$M/yottadb:/usr/bin:/bin ydb_routines="$D/o($D/r) $V/lo($V/l) $V/o($V/r) $M/yottadb/libyottadbutil.so"
printf 'change -segment DEFAULT -file=%s/m.dat\\nexit\\n' $D > gde.in; cp $V/xw/m.gld m.gld; yottadb -run GDE < gde.in > gde.log 2>&1
cp {dat} m.dat; mupip rundown -region "*" > /dev/null 2>&1 || true
cat > r/{name}.m <<'==END=='
{src}==END==
echo "copied after $SECONDS s"; timeout {LIMIT} nice -n 19 yottadb -run {name} {seed} {many} $D/out < /dev/null || (echo "ERROR or too slow after $SECONDS s"; ls -la out; tail -c 300 out; exit 1); cp out {wsl(out)}
'''
    r = subprocess.run(['wsl.exe', '-d', 'Ubuntu', '-e', 'nice', '-n', '19', 'bash'], input=sh.encode(), capture_output=True, env=dict(os.environ, MSYS_NO_PATHCONV='1'))
    text = (r.stdout + r.stderr).decode('latin-1').strip(); print('FileMan:', text.splitlines()[-1] if text else '(nothing)')
    if r.returncode or 'ERROR' in text: sys.exit(text[-1500:])
    return open(out, 'rb').read()


def values(b, at, n):
    out = []
    for _ in range(n):
        c = b.index(b':', at); k = int(b[at:c]); out.append(b[c + 1:c + 1 + k]); at = c + 1 + k
    return out, at


def ours(db, queries, name, cols):
    """The answers, as lists of rows or as the text of the error. `cols` says how many values a row has."""
    q, o = f'{W}/{name}.q', f'{W}/{name}.a'; open(q, 'w', newline='\n', encoding='utf-8').write('\n'.join(queries) + '\n')
    r = subprocess.run([ASKS, db, q, o] + SUM * (name[:4] in ('quer', 'fiel')), capture_output=True, text=True, **LOW)
    if r.returncode: sys.exit(r.stdout + r.stderr)
    b = open(o, 'rb').read(); at = 0; out = []
    for c in cols:
        e = b.index(b'\n', at); head = b[at:e].decode('utf-8', 'replace'); at = e + 1
        if head[0] == '!': out.append(head); continue
        n = int(head[1:]); v, at = values(b, at, n * c); at += 1
        out.append([v[i * c:i * c + c] for i in range(n)])
    return out, r.stdout.strip().splitlines()


def names(db, used):
    """Table names, and for each table the columns of a field: (stored, readable or None)."""
    (t,), _ = ours(db, ['show tables'], 'tables', [4]); table = {r[1].decode(): r[0].decode() for r in t if not r[3]}
    used = [f for f in used if f in table]; a, _ = ours(db, [f'show columns from {table[f]}' for f in used], 'columns', [4] * len(used)); col = {}
    for f, rows in zip(used, a):
        for name, field, kind, why in rows:
            if field: c = col.setdefault((f, field.decode()), [None, None, '']); c[kind == b'readable text'] = name.decode(); c[2] = c[2] if kind == b'readable text' else kind.decode()
    return table, col


def fields(db, dat, seed, many):
    b = fileman('SQLFLD', FIELDS, seed, many, dat); at = 0; reads = []
    while at < len(b): v, at = values(b, at, 8); at += 1; reads.append(v)
    table, col = names(db, sorted({r[0].decode() for r in reads})); q, cols = [], []
    for f, i, fi, v, err, code, *_ in reads:
        c = col.get((f.decode(), fi.decode()), ['?', None, '']); t = f'from "{table.get(f.decode(), "?")}" where ien = {i.decode()}'
        # Both values in one query; if M code is needed, that must be refused, and the stored value is asked alone.
        two = [f'select "{c[0]}", "{c[1] or c[0]}" {t}', f'select "{c[0]}" {t}'] if code == b'0' else [f'select "{c[1] or c[0]}" {t}', f'select "{c[0]}" {t}']
        q += two[:1] if code == b'0' else two; cols += [2] if code == b'0' else [1, 1]
    a, said = ours(db, q, f'fields-{seed}', cols); n = Counter(); bad = []; k = 0
    for f, i, fi, v, err, code, e, eerr in reads:
        x = a[k]; k += 1
        if code == b'0': s, r = (x, x) if isinstance(x, str) else ([y[:1] for y in x], [y[1:] for y in x])
        else: r, s = x, a[k]; k += 1
        what = f'file {f.decode()} record {i.decode()} field {fi.decode()}'
        ok = s == [[v]] and not err; n['stored values the same'] += ok; n['of them not empty'] += ok and v != b''
        if not ok: bad.append(f'{what}: stored: FileMan {v!r} {err.decode()}, ours {s!r}')
        if code == b'1':
            ok = isinstance(r, str) and 'only M code can make' in r or not col.get((f.decode(), fi.decode()), [0, 0])[1]; n['readable values that need M code, refused' if ok else 'NOT REFUSED'] += 1
        else:
            ok = r == [[e]]; n['readable values the same'] += ok; n['of them other than the stored one'] += ok and e != v; n['readable values asked'] += 1
        if not ok: bad.append(f'{what}: readable: FileMan {e!r} {eerr.decode()} code {code.decode()}, stored {v!r}, ours {r!r}')
    open(f'{W}/fields-{seed}.bad', 'w', encoding='utf-8').write('\n'.join(bad) + '\n')
    print(f'seed {seed}: {len(reads)} reads in {len({r[0] for r in reads})} files'); [print(f'  {v:6} {k}') for k, v in n.items()]; [print(' ', x) for x in said]; print(f'  {len(bad)} DIFFERENCES'); [print('   ', x[:260]) for x in bad[:12]]
    return bool(bad)


# --- the separate checker: SQL's rules once more, over values that FileMan gave ---

def is_number(v): return re.fullmatch(rb'[+-]?(\d+\.?\d*|\.\d+)', v) is not None
def rank(v, counts):
    """For ORDER BY: numbers by value, then text by byte, then NULL."""
    return (2, 0) if v == b'' else (0, Decimal(v.decode())) if counts and is_number(v) else (1, v)
def holds(v, counts, op, x):
    if op == 'null': return v == b''
    if op == 'not null': return v != b''
    if v == b'': return False
    a, b = rank(v, counts), rank(x, counts)
    if a[0] != b[0]: return op in ('<>', '!=')
    return {'=': a == b, '<>': a != b, '!=': a != b, '<': a < b, '>': a > b, '<=': a <= b, '>=': a >= b}[op]


def expected(q):
    rows = [r for r in q['rows'] if all(holds(r[c], n, op, x) for c, n, op, x in q['where'])]
    if q['what'] == 'count': return [[str(len(rows)).encode()]][:q['limit']]
    for c, n, back in reversed(q['order']): rows = sorted(rows, key=lambda r: rank(r[c], n), reverse=back)
    return [[r[c] for c in q['what']] for r in rows[:q['limit']]]


def case(r, w): return r.choice([w, w.upper(), w.capitalize()])
def literal(r, v, counts):
    if counts and is_number(v) and r.random() < .8: return v.decode()
    return "'" + v.decode().replace("'", "''") + "'"
def usable(v): return v != b'' and all(32 <= c < 127 for c in v)


# SQL's own words need double quotes as names.
WORDS = {'select', 'from', 'where', 'and', 'or', 'not', 'is', 'null', 'order', 'by', 'limit', 'group', 'join', 'as'}
def make(r, t, table):
    """One random query about a dumped table, as text and as what the checker needs."""
    cols = list(t['cols']); q = {'rows': t['rows'], 'where': [], 'order': [], 'limit': None}
    name = lambda c: f'"{c}"' if c in WORDS else r.choice([c, c, c.upper(), f'"{c}"'])
    q['what'] = 'count' if r.random() < .15 else [r.choice(cols) for _ in range(r.randint(1, 5))]
    text = case(r, 'select') + ' ' + ('COUNT(*)' if q['what'] == 'count' else r.choice([',', ', ']).join(map(name, q['what']))) + ' ' + case(r, 'from') + ' ' + name(table)
    for i in range(r.choice([0, 1, 1, 1, 2, 2, 3])):
        c = r.choice(cols); n = t['cols'][c]; vs = [x[c] for x in t['rows'] if usable(x[c]) and (not n or is_number(x[c]))]; op = r.choice(['=', '=', '<>', '!=', '<', '>', '<=', '>=', 'null', 'not null'])
        if 'null' not in op and not vs: op = 'not null'
        x = b'' if 'null' in op else r.choice(vs)
        if x and r.random() < .3: x = str(Decimal(x.decode()) + r.choice([1, -1, Decimal('.5')])).encode() if n else r.choice([x[:-1] or b'A', x + b'A', x.lower()])
        if x and ((not usable(x)) or (n and not is_number(x))): op, x = 'null', b''
        q['where'].append((c, n, op, x))
        text += ' ' + case(r, 'where' if i == 0 else 'and') + ' ' + name(c) + (f' is {op}' if 'null' in op else r.choice([' {} ', '{}']).format(op) + literal(r, x, n))
    if q['what'] != 'count' and r.random() < .5:
        for _ in range(r.choice([1, 1, 2])): c = r.choice(cols); q['order'].append((c, t['cols'][c], r.random() < .5))
        text += ' ' + case(r, 'order') + ' by ' + ', '.join(name(c) + (r.choice([' desc', ' DESC']) if b else r.choice(['', ' asc'])) for c, n, b in q['order'])
    if r.random() < .3: q['limit'] = r.choice([0, 1, 2, 5, 50]); text += f" {case(r, 'limit')} {q['limit']}"
    return q, text + r.choice(['', '', ';'])


def queries(db, dat, seed, many):
    b = fileman('SQLTAB', TABLES, seed, max(20, many // 8), dat); at = 0; dumps = []
    while at < len(b):
        (f, c, n), at = values(b, at, 3); h, at = values(b, at, 2 * int(c)); at += 1; rows = []
        for _ in range(int(n)): v, at = values(b, at, 1 + 4 * int(c)); rows.append(v)
        at += 1; dumps.append((f.decode(), h, rows))
    table, col = names(db, sorted({d[0] for d in dumps})); r = random.Random(seed); tables = []; bad = []; refuse = []
    for f, h, rows in dumps:
        if f not in table: bad.append(f'file {f} is not a table'); continue
        t = {'name': table[f], 'cols': {'ien': True}, 'rows': [{'ien': x[0]} for x in rows]}
        for i in range(len(h) // 2):
            ty = h[2 * i + 1]; stored, text, kind = col[f, h[2 * i].decode()]; counts = b'P' in ty or not (b'V' in ty or b'S' in ty) and (b'D' in ty or b'N' in ty)
            t['cols'][stored] = counts; code = any(x[3 + 4 * i] == b'1' for x in rows)
            if text and not code: t['cols'][text] = False
            if text and code and any(x[3 + 4 * i] == b'1' for x in rows[:1]): refuse.append((t['name'], text))
            for x, y in zip(rows, t['rows']):
                y[stored] = x[1 + 4 * i]
                if text and not code: y[text] = x[4 + 4 * i]
        tables.append(t)
    qs = [make(r, t, t['name']) for t in (r.choice(tables) for _ in range(many))]; refuse = r.sample(refuse, min(len(refuse), many // 20))
    texts = [t for _, t in qs] + [f'select {c} from {t}' for t, c in refuse]
    a, said = ours(db, texts, f'queries-{seed}', [1 if q['what'] == 'count' else len(q['what']) for q, _ in qs] + [1] * len(refuse)); n = Counter()
    for (q, t), x in zip(qs, a):
        w = expected(q); ok = x == w; n['queries the same'] += ok; n['of them with rows'] += ok and bool(w) and w != [[b'0']]; n['rows compared'] += len(w)
        if not ok: bad.append(f'{t}\n      FileMan {str(w)[:300]}\n      ours    {str(x)[:300]}')
    for (t, c), x in zip(refuse, a[len(qs):]):
        ok = isinstance(x, str) and 'only M code can make' in x; n['queries that need M code, refused'] += ok
        if not ok: bad.append(f'not refused: {c} of {t}: {str(x)[:200]}')
    open(f'{W}/queries-{seed}.bad', 'w', encoding='utf-8').write('\n'.join(bad) + '\n')
    print(f'seed {seed}: {len(qs)} queries on {len(tables)} tables with {sum(len(t["rows"]) for t in tables)} records'); [print(f'  {v:6} {k}') for k, v in n.items()]; [print(' ', x) for x in said]; print(f'  {len(bad)} DIFFERENCES'); [print('   ', x[:700]) for x in bad[:8]]
    return bool(bad)


if __name__ == '__main__':
    a = sys.argv[1:]; opt = {k: a.pop(a.index(k) + 1) for k in ('--db', '--dat') if k in a}; a = [x for x in a if not x.startswith('--')]
    if len(a) != 3: sys.exit(__doc__)
    os.makedirs(W, exist_ok=True); t = time.time()
    r = {'fields': fields, 'queries': queries}[a[0]](opt.get('--db', BASE + '/work/vista/db'), opt.get('--dat', '~/mrust/vista/db/m.dat'), int(a[1]), int(a[2])); print(f'{time.time() - t:.0f} s'); sys.exit(r)
