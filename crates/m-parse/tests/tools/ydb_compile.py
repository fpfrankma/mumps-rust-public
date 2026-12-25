"""Compile a folder of .m files with YottaDB and save what it says about every line.

  python crates/m-parse/tests/tools/ydb_compile.py reference/vista-code/Packages crates/m-parse/tests/data/vista-ydb.tsv
  python crates/m-parse/tests/tools/ydb_compile.py work/mvts/r crates/m-parse/tests/data/mvts-ydb.tsv
  ... --listing FILE    read a saved listing instead of compiling

Output: file, line, column (from 1), severity and mnemonic, tab-separated. No source text. The files go to WSL as one tar
stream (CR LF as LF), are compiled there in four parts, and the folder is removed again.
"""
import glob, io, os, re, subprocess, sys, tarfile

src, out = sys.argv[1:3]
if '--listing' in sys.argv: raw = open(sys.argv[sys.argv.index('--listing') + 1], 'rb').read()
else:
    buf = io.BytesIO(); names = set()
    with tarfile.open(fileobj=buf, mode='w') as t:
        for p in sorted(glob.glob(os.path.join(src, '**', '*.m'), recursive=True)):
            b = open(p, 'rb').read().replace(b'\r\n', b'\n'); i = tarfile.TarInfo(os.path.basename(p)); i.size = len(b)
            assert i.name not in names; names.add(i.name); t.addfile(i, io.BytesIO(b))
    sh = r'''
M=~/mrust; W=$M/m-parse/$$; mkdir -p $W/r $W/o $W/e; tar xf - -C $W/r; cd $W/o
export ydb_dist=$M/yottadb gtm_dist=$M/yottadb ydb_tmp=/tmp TERM=xterm LC_ALL=C PATH=$M/yottadb:/usr/bin:/bin
find ../r -name '*.m' | sort | split -n r/4 - ../e/part.
ls ../e/part.?? | xargs -P 4 -I X sh -c 'xargs -n 150 yottadb < X > X.err 2>&1'
cat ../e/part.*.err; cd; rm -rf $W; rmdir $M/m-parse
'''
    wsl = ['wsl.exe', '-d', 'Ubuntu', '-e', 'nice', '-n', '19', 'bash', '-c', sh]
    raw = subprocess.run(wsl, input=buf.getvalue(), stdout=subprocess.PIPE).stdout

# Errors in calls come first and their place follows. A missing label has no place: line 0.
raw = re.sub(rb'(%YDB-E-(?:FMLLST|ACTLST)\w+, [^\n]*\n)%YDB-I-SRCLOC, (\s*At column[^\n]*\n)', rb'\2\1', raw.replace(b'\r', b''))
rows = set()
for n, m in enumerate(re.finditer(rb'%YDB-E-(LABELMISSING), [^\n]*\n%YDB-I-SRCNAM, in source module (\S+)', raw)):
    rows.add((os.path.basename(m[2].decode('latin-1')), 0, n, 'E', 'LABELMISSING'))
for m in re.finditer(rb'At column (\d+), line (\d+), source module (\S+)\r?\n%YDB-([EWIF])-(\w+)', raw):
    rows.add((os.path.basename(m[3].decode('latin-1')), int(m[2]), int(m[1]), m[4].decode(), m[5].decode()))
with open(out, 'w', newline='\n') as f: f.writelines('\t'.join(map(str, r)) + '\n' for r in sorted(rows))
print(len(rows), 'messages')
