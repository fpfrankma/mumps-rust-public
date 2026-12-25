"""Compares two outputs of harness/session.py:  python harness/screens.py YDB.out OURS.out [--keep]

Shows the lines that differ. Unless --keep: escape sequences of the prompt's line editor are dropped, a warning about them is not, and
dates, times, job numbers and folders become <date>, <time>, <job>, <dir>, since they differ between any two runs.
"""
import difflib, re, sys


def lines(p, keep):
    s = open(p, 'rb').read().decode('latin-1')
    s = re.sub(r'(?=\x1b\[\d+;\d+H)', '\n', s)   # a full-screen program goes from place to place instead of from line to line
    if keep: return s.replace('\x1b', '<ESC>').split('\n')
    s = re.sub(r'\x1b\[\?1[hl]\x1b[=>]', '', s); s = re.sub(r'\x08\x1b\[C|(?<=.)\x08(?=\x1b\[C)|\x1b\[C', '', s)   # the prompt draws each key as: key, back, right
    s = re.sub(r'[/A-Za-z:.\-\d]*/(?:mrust/vista|work/vista)/(?:w/)?', '<dir>/', s)
    s = re.sub(r'(?i)\b(?:JAN|FEB|MAR|APR|MAY|JUN|JUL|AUG|SEP|OCT|NOV|DEC)[A-Z]*\.? ?\d{1,2}, ?\d{4}|\b\d{1,2}[- ](?:JAN|FEB|MAR|APR|MAY|JUN|JUL|AUG|SEP|OCT|NOV|DEC)[A-Z]*[- ]\d{2,4}', '<date>', s)
    s = re.sub(r"(?m)^( *)\.\.\.(?:EXCUSE ME|SORRY|HMMM|LET ME)[A-Z,.' ]*\.\.\.", r'\1<please wait>', s)   # FileMan picks one at random
    s = re.sub(r'\b3\d{6}\.\d{1,6}\b', '<when>', s)   # FileMan's date and time
    s = re.sub(r'@?\b\d{1,2}:\d{2}(?::\d{2})?(?: ?[ap]m)?', '<time>', s); s = re.sub(r'(?i)(job|pid|\$J)( ?[#:=]? ?)\d{3,}', r'\1\2<job>', s)
    return [l.rstrip(' ') for l in s.replace('\r', '').replace('\x1b', '<ESC>').split('\n')]


def main():
    a = [x for x in sys.argv[1:] if x != '--keep']; y, o = (lines(p, '--keep' in sys.argv) for p in a); d = [l for l in difflib.unified_diff(y, o, 'YottaDB', 'ours', lineterm='', n=0) if not l.startswith('@@')]
    same = sum(m.size for m in difflib.SequenceMatcher(None, y, o, autojunk=False).get_matching_blocks()); print(f'{same} lines the same, YottaDB {len(y)}, ours {len(o)}'); print('\n'.join(d[2:62])); sys.exit(bool(d))


if __name__ == '__main__': main()
