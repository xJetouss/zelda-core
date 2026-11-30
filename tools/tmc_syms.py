"""Symboltabelle von tmc_core.dll für Savestates über DLL-Fassungen hinweg.

Ein Savestate der PC-Fassung ist ein Abbild der Spielvariablen (Abschnitte .tmcd/.tmcb der DLL). Ändert sich die DLL,
liegen Variablen und Funktionen woanders – mit dieser Tabelle übersetzt Zelda Core einen alten Savestate in die neue
Anordnung (Variablen nach Namen, Zeiger auf Funktionen/Tabellen/Variablen nach Name + Versatz).

Aufruf:  python tools/tmc_syms.py <ungestrippte tmc_core.dll> <ausgabe.syms>

Format (Text):  B <ImageBase hex>
                S <Abschnitt> <RVA hex> <Größe hex>
                Y <RVA hex> <Schlüssel>      (Schlüssel: Name, bei dateilokalen Symbolen Datei:Name)
"""
import os
import re
import subprocess
import sys
from pathlib import Path

MSYS = Path(os.environ.get('TMC_MSYS', r'C:\msys64\ucrt64'))
OBJDUMP = str(MSYS / 'bin' / 'objdump.exe')

SYM = re.compile(r'^\[\s*\d+\]\(sec\s+(-?\d+)\)\(fl 0x[0-9a-f]+\)\(ty\s+[0-9a-f]+\)\(scl\s+(\d+)\) \(nx \d+\) 0x([0-9a-f]+) (.*)$')
SEC = re.compile(r'^\s*(\d+) (\S+)\s+([0-9a-f]+)\s+([0-9a-f]+)\s+')


def main():
    dll, out = sys.argv[1], sys.argv[2]
    hdr = subprocess.run([OBJDUMP, '-h', '-p', dll], capture_output=True, text=True).stdout
    base = int(re.search(r'ImageBase\s+([0-9a-f]+)', hdr).group(1), 16)
    secs = {}
    lines = [f'B {base:x}']
    for l in hdr.splitlines():
        m = SEC.match(l)
        if m:
            idx, name, size, vma = int(m.group(1)), m.group(2), int(m.group(3), 16), int(m.group(4), 16)
            secs[idx + 1] = (name, vma - base)
            lines.append(f'S {name} {vma - base:x} {size:x}')
    tab = subprocess.run([OBJDUMP, '-t', dll], capture_output=True, text=True).stdout
    cur = ''
    seen = {}
    syms = []
    for l in tab.splitlines():
        m = SYM.match(l)
        if not m:
            continue
        sec, scl, val, name = int(m.group(1)), int(m.group(2)), int(m.group(3), 16), m.group(4).strip()
        if scl == 103:
            cur = name
            continue
        if sec <= 0 or sec not in secs or name.startswith('.') or scl not in (2, 3):
            continue
        key = name if scl == 2 else f'{cur}:{name}'
        n = seen.get(key, 0)
        seen[key] = n + 1
        if n:
            key = f'{key}#{n}'
        syms.append((secs[sec][1] + val, key))
    syms.sort()
    lines += [f'Y {rva:x} {key}' for rva, key in syms]
    Path(out).write_text('\n'.join(lines) + '\n', encoding='utf-8')
    print('ok', out, len(syms), 'Symbole')


if __name__ == '__main__':
    main()
