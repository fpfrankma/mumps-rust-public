"""Try every short word as a function, a special variable, a command and a device keyword, and save those YottaDB knows.

  python crates/m-parse/tests/tools/scan_words.py > crates/m-parse/tests/data/words.txt

Words of 1 to 4 letters, and of 5 that begin with Z for the first three. Output: kind, `known`, the words. For device keywords
(kind D) in place of `known` what OPEN, USE and CLOSE say: v needs a value, k takes none, n does not belong there. The words run, so that errors that YottaDB leaves for later show; the devices do not exist.
Kinds: F function (called with one argument), V special variable, C command, J keyword of JOB.
"""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', '..', 'harness'))
import oracle

M = r'''ZSCAN ;
 N K,W,MAX,N,I,A,B,C,D,E S A="ABCDEFGHIJKLMNOPQRSTUVWXYZ"
 R K S N=0
 F I=1:1:26 S B=$E(A,I) D T(B) D G(B,3)
 I "FVC"[K F I=1:1:26 S B="Z"_$E(A,I) F C=1:1:26 F D=1:1:26 F E=1:1:26 D T(B_$E(A,C)_$E(A,D)_$E(A,E))
 W "DONE ",N,! Q
G(P,L) ; words that begin with P, up to L letters more
 N J F J=1:1:26 D T(P_$E(A,J)) D:L>1 G(P_$E(A,J),L-1)
 Q
T(W) ;
 N R,$ET S R="-",$ET="D BAD Q",N=N+1
 I K="F" X "S X=$"_W_"(1)"
 I K="V" X "S X=$"_W
 I K="C" X "I 0 "_W_" "
 I K="O" X "O ""/no/such/file"":"_W_":0"
 I K="U" X "U ""/no/such/file"":"_W
 I K="C2" X "C ""/no/such/file"":"_W
 I K="J" X "I 0 J X:"_W
 D SHOW(R)
 Q
BAD ; an error of syntax ends T, one that comes later only the XECUTE
 D SHOW($P($P($ZS,",",3),"-",3)) S R="",$EC=""
 Q
SHOW(R) ;
 I R'="","INVFCN,INVSVN,INVCMD,DEVPARUNK,JOBPARUNK"'[R W K," ",W," ",R,!
 Q
'''


def scan(kind):
    out = oracle.ask({'ZSCAN': M}, 'ZSCAN', stdin=kind.encode() + b'\n', timeout=55).decode('latin-1')
    rows = [l.split(' ') for l in out.split('\n') if l]
    assert rows[-1][0] == 'DONE', rows[-3:]
    print(kind, len(rows) - 1, 'of', rows[-1][1], file=sys.stderr)
    return {r[1]: r[2] for r in rows[:-1]}


if __name__ == '__main__':
    # Longer words were asked one by one (see long-words.txt); those that this scan covers are left out there.
    for k in 'FVCJ': print(k, 'known', *sorted(scan(k)))
    use = {'DEVPARINAP': 'n', 'DEVPARVALREQ': 'v'}; verbs = [scan(k) for k in ('O', 'U', 'C2')]; groups = {}
    assert set(verbs[0]) == set(verbs[1]) == set(verbs[2])
    for w in sorted(verbs[0]): groups.setdefault(''.join(use.get(v[w], 'k') for v in verbs), []).append(w)
    for g, ws in sorted(groups.items()): print('D', g, *ws)
