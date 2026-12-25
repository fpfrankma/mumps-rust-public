"""Shared by the generators: ask YottaDB (through harness/oracle.py) about many expressions in one run."""
import os, re, sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..', '..', '..'))
# For a fresh sample set M_VALUE_SEED to a number and M_VALUE_DATA to another folder; the Rust tests read the latter too.
SEED = int(os.environ.get('M_VALUE_SEED', 0))
DATA = os.environ.get('M_VALUE_DATA') or os.path.abspath(os.path.join(os.path.dirname(__file__), '..', 'data'))
sys.path.insert(0, os.path.join(ROOT, 'harness'))
import oracle

# Each input line is one M expression. The answer is $ZWRITE of its value, "length N" if it is long, or E:MNEMONIC.
EVAL = r'''EVAL ;
 U $P:(WIDTH=1048576:NOWRAP) N L,R,I
 F  R L Q:$ZEOF  D ONE W !
 Q
ONE N $ET S $ET="G ERR^EVAL"
 N R,X S X="R="_L S @X W $S($L(R)>5000:"length "_$L(R),1:$ZWRITE(R))
 Q
ERR W "E:",$P($P($ZS,",",3),"-",3) S $EC=""
 Q
'''


def mstr(b):
    """An M expression for the byte string `b`."""
    if isinstance(b, str): b = b.encode('latin-1')
    if not b: return '""'
    out = []
    for part in re.findall(rb'[\x20-\x7e]+|[^\x20-\x7e]+', b):
        if 0x20 <= part[0] <= 0x7e: out.append('"' + part.decode().replace('"', '""') + '"')
        else: out += ['$C(' + ','.join(str(c) for c in part[i:i + 100]) + ')' for i in range(0, len(part), 100)]
    return '_'.join(out)


def unzwrite(t):
    """Bytes from $ZWRITE text."""
    out = b''; i = 0
    if t and t[0] not in '"$': return t.encode('latin-1')
    while i < len(t):
        if t[i] == '"':
            i += 1
            while True:
                j = t.index('"', i); out += t[i:j].encode('latin-1')
                if t[j + 1:j + 2] == '"': out += b'"'; i = j + 2; continue
                i = j + 1; break
        elif t[i] == '_': i += 1
        else:
            m = re.match(r'\$C\(([\d,]+)\)', t[i:]); out += bytes(int(x) for x in m[1].split(',')); i += m.end()
    return out


def run(prog, lines, src, timeout=50):
    """Feeds `lines` to the M routine `prog` and returns its output lines, one per input line."""
    inp = '\n'.join(lines).encode('latin-1') + b'\n'
    raw = oracle.ask({prog: src}, prog, stdin=inp, timeout=timeout)
    out = raw.decode('latin-1').split('\n')
    if out and out[-1] == '': out.pop()
    if len(out) != len(lines): raise SystemExit(f'{prog}: {len(lines)} questions, {len(out)} answers; tail: {out[-3:]}')
    return out


def ask_exprs(exprs): return run('EVAL', exprs, EVAL)


def esc(b):
    """One field of a data file: printable ASCII as is, other bytes and backslash as \\xHH."""
    if isinstance(b, str): b = b.encode('latin-1')
    return ''.join(chr(c) if 0x20 <= c <= 0x7e and c != 0x5c else '\\x%02x' % c for c in b)


def save(name, rows):
    os.makedirs(DATA, exist_ok=True)
    with open(os.path.join(DATA, name), 'w', newline='\n') as f:
        for r in rows: f.write('\t'.join(esc(x) for x in r) + '\n')
    print(name, len(rows), 'cases')
