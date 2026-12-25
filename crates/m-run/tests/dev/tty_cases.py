"""Terminal scenarios: a routine and what somebody types at which moment. Formats are explained in ptyrun.py. play.py runs them."""
import random
UP, DOWN, RIGHT, LEFT = b'\x1bOA', b'\x1bOB', b'\x1bOC', b'\x1bOD'
Z = '''Z(L) W "|",L,": ",$ZWRITE($G(X,"undef"))," x",$X," y",$Y," t",$T," k",$ZWRITE($KEY)," b",$ZWRITE($ZB)," a",$ZA," d",$DEVICE,! Q
P(L) N A,B S A=$X,B=$Y U $P:WIDTH=300 W !,A," ",B D Z(L) U $P:WIDTH=10 Q
DR N Y F  R *Y:0 Q:'$T
 Q
'''


def reads(body, seq, **k):
    """Each `(text, keys)`: when the text has appeared, the keys are typed. Without keys it only waits."""
    st = []
    for w, s in seq: st += [('<', w), ('=', 40), ('>', s)] if s is not None else [('<', w)]
    return dict(files={'A': 'A ;\n S $ET="S EE=$ZS W ""ERR "",EE,! S $EC="""" Q"\n' + body + Z}, run='A', steps=st + [('=', 1200)], **k)


def writes(body):
    """One line per argument, each followed by the cursor's position."""
    src = 'A ;\n S $ET="S EE=$ZS W ""ERR "",EE,! S $EC="""" Q"\n' + ''.join(f' D A{i}\n' for i in range(len(body))) + ' W "DONE" Q\n'
    src += ''.join(f'A{i} W "{i}>" {b}\n D V({i}) Q\n' for i, b in enumerate(body)) + 'V(L) S ZX=$X,ZY=$Y W "|",L,":x",ZX," y",ZY," d",$DEVICE,! Q\n'
    return dict(files={'A': src}, run='A', steps=[('<', 'DONE'), ('=', 200)])


def direct(*lines, wait=60, files=None, **k):
    st = [('<', '@>'), ('=', 100)]
    for l in lines: st += [('>', l.encode('latin-1') if isinstance(l, str) else l), ('=', wait)]
    return dict(files=files or {}, steps=st + [('>', b'\x15H\r'), ('=', 200)], **k)


# The right margin while FILTER is on, and WRITE beyond it. Each line starts with WIDTH=20 at some column.
def margin(lines, filter='ESCAPES', x=0, more=''):
    src = 'A ;\n F I=1:1:%d U $P:(WIDTH=20:WRAP:ECHO:NOFILTER:FILTER="%s") W ! S $X=%d,E=$C(27)_"[m",Z="uvwxyz" D @("L"_I) S A=$X_","_$Y U $P:(WIDTH=0:NOFILTER) S ($X,$Y)=0 W ! W I,"[",A,"]",!\n W "DONE" Q\nF() W "f" Q "g"\nS(X) S $X=X Q\n' % (len(lines), filter, x)
    return dict(files={'A': src + ''.join(f'L{i} {l} Q\n' for i, l in enumerate(lines, 1)) + more}, run='A', steps=[('<', 'DONE'), ('=', 200)])


def random_strings(n):
    r = random.Random(5); out = []
    seg = lambda: r.choice(['$C(27)_"[m"', '$C(27)_"[5;7H"', '$C(27)_"[K"']) if r.random() < .45 else '"' + 'abcdefghijklmnopqrstuvwxyz'[:r.choice([1, 1, 2, 3, 5, 12, 26])] + '"'
    for _ in range(n): out.append(f'S $X={r.choice([0, 10, 17, 18, 19, 20, 21, 30])} W ' + r.choice(['_', '_', ',']).join(seg() for _ in range(r.randint(1, 5))))
    return out


JOINED = [
  'W Z_$C(27)_"[m"_"abcdef"',
  'W Z_($C(27)_"[m"_"abcdef")',
  'W Z,$C(27)_"[m","abcdef"',
  'W Z_$C(27)_"[m","abcdef"',
  'W "uvwxyz"_$C(27)_"[m"_"abcdef"_Z',
  'W "uvwxyz"_$C(27)_"[m"_Z',
  'W "uvwxyz"_$C(27)_"[mab"_Z_"cdef"',
  'W Z_"",$C(27)_"[m","abcdef"',
  'W Z_$C(27),"[mabcdef"',
  'W Z_$C(27)_"[mabcdef"',
  'W Z W $C(27)_"[mabcdef"',
  'W Z,*27,"[mabcdef"',
  'W "uvwxyz"_E_"abcdef"',
  'W Z_E,"abcdef"',
  'W Z,$C(27)_"[m",$C(300),"abcdef"',
  'W Z,$C(27)_"[m",*300,"abcdef"',
  'W Z,$C(27)_"[m",*-1,"abcdef"',
  'W Z,$C(27,91,109),"abc"_"def"',
]
CONSTANT = [
  'W $C(27)_"[m",*65,"abcdef"',
  'W $C(27)_"[m",12345',
  'W $C(27)_"[m"_12345',
  'W $C(27)_"[m",$C(65,66,67,68)',
  'W $C(27),"[m","abcdef"',
  'W *27,"[mabcdef"',
  'W $C(27)_"[m"_Z',
  'W E_"abcdef"',
  'W E_Z',
  'W ""_$C(27)_"[mabcdef"',
  'W Z_$C(27)_"[m"_"abcdef"',
  'W "a"_E_"abcdef"',
  'W $C(27)_"[m",("abcdef")',
  'W $C(27)_"[m","ab",!,"abcdefabcdefabcdefabcdef"',
  'W @"$C(27)_""[m"",""abcdef"""',
  'X "W $C(27)_""[m"",""abcdef"""',
  'W:1 $C(27)_"[m","abcdef"',
  'W $C(27)_"[m",+"12345"',
  'W $C(27)_"[m",-12345',
]
LASTING = [
  'W $C(27)_"[m" W "abcdefghijklmnopqrstuvwxyz"',
  'W $C(27)_"[m" W ! W "abcdefghijklmnopqrstuvwxyz"',
  'W $C(27)_"[m" S $X=0 W "abcdefghijklmnopqrstuvwxyz"',
  'W $C(27)_"[m" S $X=18 W "abcdefghijklmnopqrstuvwxyz"',
  'W $C(27)_"[m" U $P W "abcdefghijklmnopqrstuvwxyz"',
  'W $C(27)_"[m" U $P:WIDTH=20 W "abcdefghijklmnopqrstuvwxyz"',
  'W $C(27)_"[m" W # W "abcdefghijklmnopqrstuvwxyz"',
  'W $C(27)_"[m" W $C(13) W "abcdefghijklmnopqrstuvwxyz"',
  'W $C(27)_"[m" W "abc" W ! W "abcdefghijklmnopqrstuvwxyz"',
  'W $C(27)_"[m" W "abc" W $C(27)_"[m" W "abcdefghijklmnopqrstuvwxyz"',
  'W $C(27)_"[m" W "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz"',
  'W $C(27)_"[m" W ?30,"abc"',
  'W $C(27)_"[m" S $X=19 W $C(27)_"[m" S $X=5 W "abcdefghijklmnopqrstuvwxyz"',
  'W $C(27)_"[m" U $P:NOWRAP U $P:WRAP W "abcdefghijklmnopqrstuvwxyz"',
  'W $C(27)_"[m" W $C(10) W "abcdefghijklmnopqrstuvwxyz"',
]
EDGE = [
  'D S(30) W $C(27)_"[m"',
  'D S(20) W $C(27)_"[m"',
  'D S(19) W $C(27)_"[m"',
  'D S(30) W $C(27)_"[m"_"ab"',
  'D S(19) W "ab"_$C(27)_"[m"',
  'D S(18) W "ab"_$C(27)_"[m"',
  'D S(18) W "ab"_$C(27)_"[m"_"cd"',
  'D S(18) W "ab" W $C(27)_"[m" W "cd"',
  'D S(19) W $C(27)_"[m"_"abc"_$C(27)_"[7m"_"de"',
  'D S(30) W *27 W "[m"',
  'D S(30) W *27,*91,*109',
  'D S(20) W *7',
  'D S(20) W $C(7)',
  'D S(20) W $C(13)',
  'D S(20) W $C(8)',
  'D S(20) W $C(10)',
  'D S(20) W $C(13,10)',
  'D S(20) W ""',
  'D S(20) W $C(7)_"a"',
  'D S(30) W $C(27)_"[5;7H"',
  'W "0123456789"_$C(27)_"[m"_"0123456789"_$C(27)_"[m"_"0123456789012345"',
  'W "0123456789"_$C(27)_"[m"_"01234567890123456789012345678901234567890"_$C(27)_"[m"',
  'D S(20) W ?25',
  'D S(20) W ?25,$C(27)_"[m"',
  'D S(20) W $C(9)',
  'D S(18) W "a"_$C(9)_"b"',
  'D S(20) W $C(0)',
  'D S(18) W "a"_$C(13)_"b"',
  'W "0123456789012345678901234"_$C(13)_"b"',
  'W "01234567890123456789"_$C(10)_"b"',
]

FILTERS = r'''A ;
 F I="E","ES","ESC","ESCA","ESCAPE","ESCAPES","ESCAPESX","C","CH","CHA","CHAR","CHARACTER","CHARACTERS","NOE","NOES","NOESC","NOESCAPES","NOC","NOCH","NOCHA","NOCHAR","NO","","esc","NOFILTER","ESCAPES,CHARACTERS","CHAR,X","ESC,","ESC X",",ESC" D T(I,"NOFILTER"),T(I,"FILTER=""ESC"":FILTER=""CHAR""")
 U $P:NOFILTER W "DONE"
 Q
T(I,P) N Z U @("$P:(WIDTH=0:"_P_")") U $P:FILTER=I ZSHOW "D":Z W !,"{",I,"|",$E(P),"} ",$P($P($G(Z("D",1)),"FIL=",2),"TTSYNC"),!
 Q
'''
CUT = r'''A ;
 F W=20,33,0 F N="WRAP","NOWRAP" D T(W,N,0),T(W,N,7)
 U $P:(WIDTH=80:WRAP) W !,"DONE"
 Q
T(W,N,X) N A,B U $P:(WIDTH=80:WRAP) W !,"{",W,N,X,!
 S A="abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz",B(1)="short" U @("$P:(WIDTH="_W_":"_N_")") W $J("",X) ZSHOW "V" W "<",$X,">",!
 W $J("",X) ZWR A,B W "<",$X,">",! Q
'''


CONTROL = [c for c in range(1, 32) if c not in (3, 10, 13, 17, 19, 26, 27, 28)] + [0, 34, 128, 160, 200, 255]
CASES = {
 'write': writes(['W #', 'W "ab",#,"c"', 'W !', 'W "ab",*7,"c"', 'W "ab",*10,"c"', 'W "ab",*13,"c"', 'W "ab",*8,"c"', 'W "ab",*9,"c"', 'W "ab",*12,"c"', 'W "ab",*0,"c"', 'W "ab",*127,"c"', 'W "ab",*200,"c"',
   'W "ab",*300,"c"', 'W "ab",*-1,"c"', 'W "ab"_$C(10)_"c"', 'W "ab"_$C(13,10)_"c"', 'W $C(27)_"[1mc"', 'W $C(0,1,2)', 'W ?10,"a"', 'W ?2,"a"', 'W ?-5,"a"', 'W ?10.7,"a"', 'W ?"x","a"', 'W ?5,?3,?8', 'W $J("",295),"abcdef"',
   'W $J("",297)', 'W ?310,"a"', 'W ?298', 'W ?300,"b"', 'W ?303,"b"', 'W $J("",600)', 'W ?620,"b"', 'S $X=5 W ?8,"a"', 'S $Y=70 W !', 'S $Y=65 W !', 'S $X=299 W "ab"', 'S $X=305 W "ab"', 'S $X=-3 W "a"', 'S $Y=-3 W "a"',
   'S $X=70000 W "a"', 'S $X="3abc" W "a"', 'W !!!', 'W !,?5,"x"', 'W /CUP(3,4),"a"', 'W /EL', 'W /FOO', 'W /EOF']),
 'use': writes(['U $P:X=5', 'U $P:(X=5:Y=3) W "a"', 'U $P:CLEARSCREEN', 'U $P:ERASELINE', 'U $P:UPSCROLL', 'U $P:DOWNSCROLL', 'U $P:(X=500:Y=500)', 'U $P:(X=-1)', 'U $P:WIDTH=20 W "abcdefghijklmnopqrstuvwxyz"', 'W ?30,"a"',
   'U $P:(WIDTH=20:NOWRAP) W "abcdefghijklmnopqrstuvwxyz"', 'W "b"', 'W ?30,"a"', 'U $P:WRAP W "b"', 'U $P:WIDTH=30 W "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz"', 'U $P:(WIDTH=0) W $J("",100)', 'U $P:(WIDTH=0:WRAP) W $J("",100)',
   'U $P:WIDTH=1', 'U $P:WIDTH=-1', 'U $P:WIDTH=2 W "abcd"', 'U $P:(WIDTH=80:WRAP:LENGTH=5) W !!!!!!!', 'U $P:LENGTH=0 W !!!!!', 'U $P:LENGTH=-1', 'U $P:LENGTH=24 W #,"a"', 'U $P:(X=1:Y=22) W !!!!']),
 'filter': writes(['U $P:FILTER="CHARACTERS" W "ab"_$C(8)_"c"', 'W "ab"_$C(13)_"c"', 'W "ab"_$C(10)_"c"', 'W "ab"_$C(9)_"c"', 'W "ab"_$C(7)_"c"', 'W "ab"_$C(12)_"c"', 'W "ab",*10,"c"', 'W *13,"c"', 'W *12,"c"', 'W $C(27)_"[1mc"',
   'U $P:FILTER="ESCAPE" W $C(27)_"[1mc"', 'W $C(27)_"[1"', 'W "mc"', 'W "ab"_$C(8)_"c"', 'U $P:NOFILTER W $C(27)_"[1mc"', 'U $P:FILTER="XX"']),
 'margin-random': margin(random_strings(160)), 'margin-joined': margin(JOINED, x=12), 'margin-constant': margin(CONSTANT, x=18), 'margin-lasting': margin(LASTING, x=18),
 'margin-escapes': margin(EDGE), 'margin-characters': margin(EDGE, 'CHARACTERS'), 'margin-both': margin(EDGE, 'ESCAPES":FILTER="CHARACTERS'),
 'filter-words': dict(files={'A': FILTERS}, run='A', steps=[('<', 'DONE'), ('=', 200)]), 'zwrite-cut': dict(files={'A': CUT}, run='A', steps=[('<', 'DONE'), ('=', 200)]),
 'names': writes(['U $P:EXCEPTION="W 1"', 'U $P:EXCEPTION=""', 'U "nosuch"', 'U 5', 'U ""', 'U 0', 'C $P', 'C "nosuch"', 'O $P', 'O $P::"XX"', 'O 0 W $I', 'H 1 O "/dev/tty" U "/dev/tty" W $I," ",$X," ",$Y', 'W $P," ",$I," ",$ZIO H 1',
   'C "/dev/tty" W $I', 'ZSHOW "D"', 'U $P:(LENGTH=66:WIDTH=300:NOECHO:ESCAPE) ZSHOW "D"', 'U $P:(ECHO:NOESCAPE:NOWRAP:PASTHRU:NOCENABLE:CTRAP=$C(1,2):TERM=$C(5):HOSTSYNC:TTSYNC:NOTYPE:FILTER="ESCAPE":CONVERT) ZSHOW "D"',
   'U $P:(EDITING:CTRAP=$C(1,3):NOPASTHRU:LENGTH=0:EXCEPTION="S A=""b""") ZSHOW "D"', 'U $P:(FILTER="CHARACTERS":NOTTSYNC:READSYNC:TERM=$C(13,65):NOECHO:ESCAPE) ZSHOW "D"']),
 'control-chars': reads(''.join(f' W "<{c}>" R X D Z({c})\n' for c in CONTROL) + ' Q\n', [(b'<%d>' % c, b'ab' + bytes([c]) + b'c\r') for c in CONTROL]),
 'control-star': reads(''.join(f' W "<{c}>" R *X D Z({c})\n' for c in CONTROL + [13, 27, 127]) + ' Q\n', [(b'<%d>' % c, bytes([c])) for c in CONTROL + [13, 27, 127]]),
 'count': reads(''' W "<1>" R X#3 D Z(1)
 W "<2>" R X#3 D Z(2)
 W "<3>" R X#1 D Z(3)
 W "<4>" R X#3:5 D Z(4)
 W "<5>" R X#3:1 D Z(5)
 W "<6>" R X:1 D Z(6)
 W "<7>" R *X:1 D Z(7)
 K X W "<8>" R X:0 D Z(8)
 K X W "<9>" R *X:0 D Z(9)
 D RD0
 W "<11>" R X#5 D Z(11)
 Q
RD0 W "<10>" R X#0 Q
''', [(b'<1>', b'abc'), (b'<2>', b'a\r'), (b'<3>', b'\r'), (b'<4>', b'ab\r'), (b'<5>', b'ab'), (b'<6>', b'ab'), (b'<11>', b'abc\x7f\x7fxyzw')]),
 'erase': reads(''' W "<1>" R X D Z(1)
 W "<2>" R X D Z(2)
 W "<3>" R X D Z(3)
 W "<4>" R X D Z(4)
 W "<5>" R X D Z(5)
 W "<6>" R X D Z(6)
 W "<7>" R X D Z(7)
 U $P:NOECHO W "<8>" R X D Z(8)
 Q
''', [(b'<1>', b'abcd\x15e\r'), (b'<2>', b'\x15e\r'), (b'<3>', b'\x7f\x7fe\r'), (b'<4>', b'ab\x7f\x7f\x7fe\r'), (b'<5>', b'a\tb\x7f\x7fe\r'), (b'<6>', b'abc\x1b'), (b'<7>', b'\r'), (b'<8>', b'abc\x7f\x7fd\r')]),
 'escape': reads(' U $P:ESCAPE\n' + ''.join(f' W "<{i}>" R {a} D Z({i}),DR\n' for i, a in enumerate(['X', 'X', 'X', 'X', '*X', '*X', 'X:1', 'X#5', 'X#2', 'X', 'X', 'X:1', 'X', 'X', 'X', 'X#3', '*X', 'X', 'X', 'X', 'X', 'X:1'])) + ' Q\n',
   [(b'<%d>' % i, k) for i, k in enumerate([b'\x1b[A', b'ab\x1bOP', b'a\x1b[12;3~', b'a\x1bX', b'\x1b[B', b'q', b'a\x1b', b'abc\x1b[C', b'ab', b'ab\x1b\x01', b'\r', b'a\x1b[1', b'a\x1b[\x01', b'a\x1bO1', b'a\x1bO\x01', b'ab\x1b\x01',
     b'\x1b\x01', b'a\x1b[1;2H', b'a\x1b(B', b'a\x1b[ q', b'a\x1b0', b'a\x1b[<'])]),
 'terminators': reads(''' U $P:NOECHO W "<1>" R X D Z(1)
 W "<2>" R *X D Z(2)
 W "<3>" R X#2 D Z(3)
 U $P:ECHO U $P:TERM=$C(65,66) W "<4>" R X D Z(4)
 W "<5>" R X D Z(5)
 W "<6>" R *X D Z(6)
 U $P:NOTERM W "<7>" R X:1 D Z(7)
 U $P:TERM="" W "<8>" R X D Z(8)
 U $P:(PASTHRU:NOESCAPE:NOTERM) W "<9>" R X#7 D Z(9)
 U $P:(ESCAPE:TERMINATOR="":NOPASTHRU) W "<11>" R X D Z(11)
 U $P:(TERMINATOR=$C(0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,127)) W "<12>" R X D Z(12)
 W "<13>" R X D Z(13)
 W "<14>" R X D Z(14)
 W "<15>" R *X D Z(15)
 U $P:(NOESCAPE:TERMINATOR="":CONVERT) W "<16>" R X D Z(16)
 W "<17>" R *X D Z(17)
 U $P:NOCONVERT
 U $P:(ESCAPE:TERM=$C(27)) W "<18>" R X D Z(18)
 Q
''', [(b'<1>', b'abc\r'), (b'<2>', b'a'), (b'<3>', b'ab'), (b'<4>', b'xy\rA'), (b'<5>', b'xyB'), (b'<6>', b'A'), (b'<7>', b'ab\r\n\x7f'), (b'<8>', b'ab\r'), (b'<9>', b'a\x7f\x15\r\n\x1bz'), (b'<11>', b'a\x7f\x15b\r'), (b'<12>', b'a\x08'),
   (b'<13>', b'a\x7f'), (b'<14>', b'a\x15'), (b'<15>', b'\x15'), (b'<16>', b'abC1\r'), (b'<17>', b'a'), (b'<18>', b'a\x1b[A')]),
 'typeahead': reads(''' W "<1>" H 1 W "go" R X D Z(1)
 W "<2>" H 1 W "go" R X D Z(2)
 W "<3>" H 1 W "go" R *X D Z(3)
 R X:0 D Z("3b")
 W "<4>" H 1 W "go" R X:0 D Z(4)
 W "<5>" H 1 W "go" R X:0 D Z(5)
 W "<6>" H 1 W "go" R X#2 D Z(6)
 R X D Z("6b")
 U $P:(TYPEAHEAD:NOECHO) W "<8>" H 1 W "go" R X D Z(8)
 W "<9>" R X#2 W "z" H 1 D Z(9) R X D Z("9b")
 U $P:(ECHO:PASTHRU) W "<10>" H 1 R X D Z(10)
 Q
''', [(b'<1>', b'ab\r'), (b'<2>', b'ab\x7fc\r'), (b'<3>', b'ab\r'), (b'<4>', b'ab\r'), (b'<5>', b'ab'), (b'<6>', b'abcd\r'), (b'<8>', b'ab\r'), (b'<9>', b'ab'), (b'z', b'cd\r'), (b'<10>', b'a\x0eb\r')]),
 'no-typeahead': reads(''' U $P:NOTYPEAHEAD W "<7>" H 1 W "go" R X D Z(7)
 Q
''', [(b'<7>', b'ab\r'), (b'go', b'cd\r')]),
 'wrap': reads(' U $P:WIDTH=10\n W "<1>" R X D P(1)\n W "<2>" R X D P(2)\n W "<3>" R X D P(3)\n W "<4>" R X#7 D P(4)\n W "<5>1234567" R *X D P(5)\n W "<6>" R X D P(6)\n W "<7>123456" R *X D P(7)\n W "<8>1234567" H 1 R X D P(8)\n W "<9>123456" R X#1 D P(9)\n Q\n',
   [(b'<1>', b'abcdefg\r'), (b'<2>', b'abcdefgh\r'), (b'<3>', b'abcdefg\x7f\r'), (b'<4>', b'abcdefg'), (b'<5>', b'z'), (b'<6>', b'abcdefghijklmnopq\r'), (b'<7>', b'z'), (b'<8>1234567', b'xy\r'), (b'<9>123456', b'z')]),
 'wrap-more': reads(''' U $P:WIDTH=20
 W "<1>" R X D Z(1)
 W "<2>" R X D Z(2)
 W "<3>" R X#25 D Z(3)
 S $X=17 W "<4>" R X D Z(4)
 U $P:NOWRAP W "<5>" R X D Z(5)
 U $P:(WRAP:WIDTH=20:LENGTH=66) W "<6>12345678901234567" R X D Z(6)
 U $P:(WIDTH=20:NOECHO) W "<7>" R X D Z(7)
 Q
''', [(b'<1>', b'abcdefghijklmnopqrstuvwxyzabcdefg\r'), (b'<2>', b'abcdefghijklmnopqrst\x7f\x7f\x7f\x7f\x7fz\r'), (b'<3>', b'abcdefghijklmnopqrstuvwxyzab'), (b'<4>', b'cdefghi\r'), (b'<5>', b'abcdefghijklmnopqrstuvwxyzabc\x7f\x7fd\r'),
   (b'<6>', b'a\x7fbc\r'), (b'<7>', b'abcdefghijklmnopqrstuvwxyz\r')]),
 'editing': reads(''' U $P:EDITING
 W "<1>" R X D Z(1)
 W "<2>" R X D Z(2)
 W "<3>" R X:1 D Z(3)
 W "<4>" R X#3 D Z(4)
 W "<5>" R "pr:",X D Z(5)
 U $P:(ECHO:NOEDITING) W "<7>" R X D Z(7)
 U $P:EDITING W "<8>" R X D Z(8)
 W "<9>" R X D Z(9)
 W "<10>" R X D Z(10)
 W "<11>" R *X D Z(11),DR
 W "<12>" R X#3 D Z(12)
 Q
''', [(b'<1>', b'abc' + LEFT * 2 + b'\x7f\r'), (b'<2>', UP + LEFT + b'Q\r'), (b'<3>', b'xy'), (b'<4>', b'ab' + LEFT + b'c'), (b'pr:', b'\x15ab\x01c\x05d\r'), (b'<7>', b'x\r'), (b'<8>', b'ab\x1bOPc\r'), (b'<9>', b'ab\x1b\r'),
   (b'<10>', b'a\x01b\x0bc\x15d\x04\x04\r'), (b'<11>', LEFT), (b'<12>', b'ab\x7fcd')]),
 'editing-escape': reads(''' U $P:(EDITING:ESCAPE)
 W "<1>" R X D Z(1)
 W "<2>" R X D Z(2)
 W "<3>" R X D Z(3)
 U $P:WIDTH=20
 W "<4>" R X D Z(4)
 Q
''', [(b'<1>', b'ab' + LEFT + b'c\r'), (b'<2>', b'ab\x1bOP'), (b'<3>', b'ab\x1b[3~c\r'), (b'<4>', b'abcdefghijklmnopqrstuv' + LEFT * 3 + b'X\r')]),
 'trap': reads(''' U $P:CTRAP=$C(1,5)
 D T1,T2
 U $P:(CTRAP="":CENABLE) W "<3>" R X D Z(3)
 U $P:CTRAP=$C(3) D T4
 Q
T1 W "<1>" R X Q
T2 W "<2>" R *X Q
T4 W "<4>" R X Q
''', [(b'<1>', b'ab\x01'), (b'<2>', b'\x05'), (b'<3>', b'ab\x01\r'), (b'<4>', b'ab\x03')]),
 'nocenable': reads(' U $P:NOCENABLE W "<1>" R X D Z(1)\n Q\n', [(b'<1>', b'ab\x03c\r')]),
 'edges': reads(' U $P:WIDTH=10\n W !,"<1>",! R X D P(1)\n W "<2>" R X:1 D P(2)\n U $P:ESCAPE W "<3>" R X D P(3)\n U $P:(NOESCAPE:NOECHO) W "<4>" R X D P(4)\n U $P:ECHO W "<5>" R X D P(5)\n W "<6>" R X D P(6)\n W "<7>1234567" R X D P(7)\n W "<8>" S $X=15 R *X D P(8)\n W "<9>" R X#8 D P(9)\n W "<10>" R X#20 D P(10)\n Q\n',
   [(b'<1>', b'\r'), (b'<2>', b'abcdefg'), (b'<3>', b'abcdefg\x1bOP'), (b'<4>', b'abcdefg\r'), (b'<5>', b'abcdefghi\x7f\x7f\r'), (b'<6>', b'abcdefg\x7f\x7f\r'), (b'<7>', b'\r'), (b'<8>', b'q'), (b'<9>', b'abcdefg\r'), (b'<10>', b'abcdefabcd\r')]),
 'edges-more': reads(' U $P:WIDTH=10\n W "<1>1234567" U $P:NOECHO R X D P(1)\n U $P:ECHO W "<2>1234567" R X:1 D P(2)\n W "<3>1234567" R *X D P(3)\n W "<4>" S $X=15 R X D P(4)\n W "<5>" S $X=15 R X D P(5)\n W "<6>" S $X=25 R X D P(6)\n U $P:EDITING W "<7>1234567" R X D P(7)\n W "<8>1234567" R X D P(8)\n W "<9>" S $X=20 R X D P(9)\n W "<10>" R X D P(10)\n Q\n',
   [(b'<1>', b'\r'), (b'<2>', None), (b'<3>', b'\r'), (b'<4>', b'\r'), (b'<5>', b'a\r'), (b'<6>', b'\r'), (b'<7>', b'\r'), (b'<8>', b'z\r'), (b'<9>', b'\r'), (b'<10>', b'abcdef\r')]),
 'halt': dict(files={'A': 'A W "abc" H\n'}, run='A', steps=[('=', 500)]),
 'zsystem': reads(' ZSY "echo a; echo b 1>&2; exit 3" W $ZSY,!\n W "abc" ZSY "echo c" W $X,!\n Q\n', []),
 # direct mode
 'd-errors': direct('D ^T\r', 'W $ZLEVEL," ",A\r', 'ZSHOW "S"\r', 'ZC\r', 'W "a"\r', 'W "a",!\r', '\r', '  \r', '; c\r', 'S X=\r', 'S X=1 W X,!\r', 'Q\r', 'D BR^T\r', 'ZSHOW "S"\r', 'Q\r', 'W $ST,!\r', 'D NO^T\r', 'D ^NOSUCH\r', 'W $$Q^T,!\r', 'D Q^T\r',
   'G ^T\r', 'ZG\r', 'W $ZLEVEL\r', 'F I=1:1:3 W I,!\r', files={'T': 'T ;\n S A=1\n D SUB\n W "back",!\n Q\nSUB ;\n W UNDEFD\n W "after",!\n Q\nBR W "x" B  W "y",! Q\nQ() Q 5\n'}),
 'd-errors2': direct('W 1 W UND\r', 'W 1/0,!\r', 'W "x" W 1/0\r', 'W $D(A\r', 'foo\r', 'W ^NOG\r', 'W ^\r', 'S ^X=1 W ^X\r', 'X "W 1/0"\r', 'S B="a"_$C(1),B(1)=2 ZWR\r', 'D\r', 'E\r', 'W $ZS\r', 'W $ECODE\r', 'S $EC=",U1,"\r', 'O "a.txt":NEWVERSION U "a.txt" W "q",! W $I\r',
   'W $I,!\r', 'U $P W $I\r', 'W "a" B  W "b"\r', 'ZC\r'),
 'd-edit': direct('W "one",!\r', 'W "two",!\r', UP, UP, UP, UP, DOWN, DOWN, DOWN, UP + b'\r', 'abcdef', LEFT, LEFT, 'X', '\x7f', RIGHT, '\x01', '\x05', '\x02', '\x06', '\x02\x02\x02', '\x0b', '\x15', 'abc\x02\x02', '\x04', '\x15', 'W 12' + LEFT.decode(), '\x1b[2~', '3',
   '\x1b[2~', '4', '\r', 'W "a\tb"', '\x01', '\x05', '\x7f', '\x7f', '\x7f', '\x15', 'W "\xe9"\r', 'abc\x1bOPd\x15'),
 'd-recall': direct('RECALL\r', 'RECALL 1\r', '\r', 'rec W\r', 'recall ZZ\r', 'W 1\r', 'W 2\r', 'S A=1\r', 'W 2\r', 'RECALL\r', 'RECALL 2\r', '\r', 'RECALL S\r', '\x15', 'RECALL W\r', '\x05,!\r', 'REC\r', 'RECALLX\r', 'recall  2 \r', '\x15', 'RECALL 0\r', 'RECALL -1\r', 'recall 33\r'),
 'd-long': direct('W 111111111122222222223333333333444444444455555,!', LEFT * 3, 'X', '\x7f', LEFT * 12, '\x7f', 'Y', '\x01', '\x05', '\x7f' * 3, ',!\r', UP, '\x15', 'W 1234567890123456789012345678901234567', '8', '\x7f', '\x7f', '\r', size=[24, 40]),
 'd-ctrl-c': direct('\x03', 'abc\x03', 'W 3\r', 'D ^A\r', '\x03', 'ZSH\r', 'ZC\r', 'q', '\x03', 'ZC\r', 'R X\r', 'ab\x03', 'ZC\r', 'cd\r', 'W X\r', 'U $P:NOCENABLE\r', 'W 1\x03W 2\r', wait=300, files={'A': 'A ;\n R *X:0 F I=1:1 S X=I\n W "<2>" H 1 W "after",!\n Q\n'}),
 'zparams': writes([p + ' S A=$X ZSHOW "D":Z W "<",$E(Z("D",1),50,200),">" K Z' for p in ('U $P:ZWIDTH=20', 'U $P:ZLENGTH=9', 'U $P:(ZWIDTH=40:ZNOWRAP)', 'U $P:ZWRAP', 'U $P:ZWIDTH=0', 'U $P:ZWIDTH=300', 'U $P:FILTER="CHARACTERS"', 'U $P:ZNOFILTER')]),
 'd-eof': dict(files={}, steps=[('<', '@>'), ('=', 100), ('>', b'\x04'), ('=', 200)]),
}
