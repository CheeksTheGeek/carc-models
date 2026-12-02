#!/usr/bin/env python3
# Copyright (c) 2026 Chaitanya Sharma. All rights reserved. Proprietary and confidential.
"""Extract the tests of the USB 3.2 Hub Compliance Tests (revision 1.21) from the text of the specification.

Usage: python3 -I tools/usb3/hubcts.py SPEC.txt OUT.tsv

OUT.tsv has one line per entry, `kind<TAB>id<TAB>text`:
  `T`  a test description of the contents list (`TD 10.1`, `TD 5.19`, ...) with its title;
  `A`  an assertion of the assertion table (`10.9.4.4.1#3`) with the first line of the column "Test #" (what the CTS itself assigns it to: `TD 10.9`, `LVS`, `Untestable`, ...).
docs/ref/usb3/hubcts_ids.tsv is the committed snapshot; crates/usb3/tests/hubcts.rs checks docs/ref/usb3/hubcts_map.tsv against it (every test and every assertion has a target: a rule of the
catalogue, a Carcilator run of tools/usb3/run_all.sh or a stated reason) and, when the specification text is at hand (HUBCTS_TXT, default /mnt/ssd/carc-models-specs/usbcts/...), against a fresh
extraction made by this script.
"""
import re
import sys


def extract(path):
    lines = open(path, encoding='utf-8', errors='replace').read().split('\n')
    out = []
    seen = set()
    # the contents list: "    TD 10.1      Port Status Change Bits Default Value Test ......... 63"
    for ln in lines[:120]:
        m = re.match(r'^\s+(TD\s+[0-9]+\.[0-9]+)\s+(.*?)\s*\.{3,}\s*[0-9]+\s*$', ln)
        if m:
            tid = re.sub(r'\s+', ' ', m.group(1))
            if tid not in seen:
                seen.add(tid)
                out.append(('T', tid, m.group(2).strip()))
    seen_a = set()
    # the assertion table: "    10.1.1#4    description ...       10.26 (SS) LVS": the id, then the text; the column "Test #" starts at a fixed column (the header names it)
    for ln in lines:
        m = re.match(r'^\s+([0-9]+(?:\.[0-9]+)*#[0-9]+)(\s|$)', ln)
        if not m:
            continue
        aid = m.group(1)
        if aid in seen_a:
            continue
        seen_a.add(aid)
        # the first line of the row: id, description, and (when the row has it on that line) the column "Test #": the text after the last run of three spaces
        parts = re.split(r'\s{3,}', ln.strip())
        test = parts[-1] if len(parts) >= 3 else ''
        out.append(('A', aid, re.sub(r'\s+', ' ', test)))
    return out


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(2)
    rows = extract(sys.argv[1])
    with open(sys.argv[2], 'w') as f:
        for k, i, t in rows:
            f.write(f'{k}\t{i}\t{t}\n')
    print(f'{sum(1 for r in rows if r[0] == "T")} tests, {sum(1 for r in rows if r[0] == "A")} assertions')


if __name__ == '__main__':
    main()
