#!/usr/bin/env python3
# Copyright (c) 2026 Chaitanya Sharma. All rights reserved. Proprietary and confidential.
"""Generate docs/ref/usb3/hubcts_map.tsv: the target of every test and assertion of the USB 3.2 Hub Compliance Tests 1.21 (docs/ref/usb3/hubcts_ids.tsv, made by hubcts.py).

Usage: python3 -I tools/usb3/hubcts_map.py docs/ref/usb3/hubcts_ids.tsv docs/ref/usb3/hubcts_map.tsv

A target is a comma separated list of `rule:<ID>` (a rule of the catalogue, docs/ref/usb3/rules.md, that judges the behaviour), `run:<name>` (a configuration of tools/usb3/run_all.sh whose
runs exercise it) or one `reason:<text>` (why it is not covered: no commas in the text). Assertions inherit the target of their section (SECTIONS, longest prefix); the CTS's own column
"Test #" decides what an assertion without a section target becomes: a TD (the target of that test, TESTS), `LVS` (the Link Validation Suite), `Untestable`, or implicit in other tests.
An assertion the CTS calls untestable stays a stated reason even inside a covered section. crates/usb3/tests/hubcts.rs checks the result (every target exists, nothing is unmapped).
"""
import re
import sys

R_LVS = 'reason:assigned by the CTS to the Link Validation Suite (a lab link / electrical test); no hub-chapter run of the models drives it'
R_UNT = 'reason:untestable per the CTS (no externally observable behaviour); not driven'
R_IMP = 'reason:implicit in other tests per the CTS; not driven separately'
R_USB2 = 'reason:USB 2.0 half of the hub (a high speed / full speed behaviour): the models are SuperSpeed hubs only (README 9)'
R_HOST = 'reason:host root port / device upstream port behaviour (not a hub requirement): the host and device models of the link rules cover it'
R_NOMOD = 'reason:not modelled (README 9)'

# the tests of the CTS (contents list)
TESTS = {
    'TD 10.1': 'run:hubr,run:hubp',
    'TD 10.2': 'run:hubr',
    'TD 10.3': 'reason:the RTL hub and the hub model serve the device descriptor, the hub descriptor and SET_CONFIGURATION only; no configuration descriptor of the hub is served (README 9)',
    'TD 10.4': 'reason:no configuration / interface descriptor of the hub is served (README 9)',
    'TD 10.5': 'reason:no endpoint descriptor of the hub is served (README 9)',
    'TD 10.6': 'reason:no endpoint companion descriptor of the hub is served (README 9)',
    'TD 10.7': 'reason:no BOS descriptor (and no SSP capability descriptor) of the hub is served (README 9)',
    'TD 10.8': 'run:hubr,run:hubp,run:hubm',
    'TD 10.9': 'reason:no run sends invalid standard request parameters to the hub (README 9)',
    'TD 10.10': 'run:hubr,run:hg2,rule:U3-X2',
    'TD 10.11': 'run:hubr,run:hubp',
    'TD 10.12': 'reason:no bus / self powered operating mode, hub status or over-current input is modelled (README 9)',
    'TD 10.13': 'reason:no DSPORT.Error / C_PORT_CONFIG_ERROR is modelled (README 9)',
    'TD 10.14': 'run:hubr',
    'TD 10.15': 'run:hubm,run:hubp',
    'TD 10.16': 'reason:PORT_REMOTE_WAKE_MASK is not modelled (README 7.48 item 5, README 9)',
    'TD 10.17': 'reason:the global group remote wake bits are not modelled (README 9)',
    'TD 10.18': 'reason:group remote wake is not modelled (README 9)',
    'TD 10.19': 'run:hubwk,rule:U3-H11',
    'TD 10.20': 'run:hubr,run:hubm',
    'TD 10.21': 'reason:power off of a suspended port is not driven (README 9)',
    'TD 10.22': 'reason:detach of a suspended device is not driven (README 9)',
    'TD 10.23': 'reason:over-current is not modelled (README 9)',
    'TD 10.24': 'reason:non-removable device notification (DeviceRemovable bits, remote wake mask) is not modelled (README 9)',
    'TD 10.25': 'reason:connect remote wake is not modelled (README 7.48 item 5)',
    'TD 10.26': 'run:hg1',
    'TD 10.27': 'run:hg2,run:hg2m',
    'TD 10.28': 'reason:the extended port status (GetPortStatus type EXT_PORT_STATUS) and the BOS speed table it refers to are not modelled (README 9); the speeds are judged on the line (hg2m)',
    'TD 5.1': 'run:hubr,run:hg2',
    'TD 5.2': 'run:hubr,run:hubrs,run:hg2',
    'TD 5.3': 'reason:no interrupt endpoint loopback in the device models (README 9)',
    'TD 5.4': 'run:hubrs,rule:U3-I1',
    'TD 5.19': 'reason:mixed speed traffic needs the USB 2.0 half of the hub (README 9); the mix of Gen 1 and Gen 2 devices is run in hg2m',
}

# section prefix -> target (longest prefix wins)
SECTIONS = [
    ('8.4.2', 'reason:SetPortFeature(FORCE_LINKPM_ACCEPT) / Set Link Function is not modelled (README 9)'),
    ('9.4.14', 'rule:U3-H9,rule:U3-H8'),
    ('10.1.1', 'run:hg2,run:hg1,rule:U3-N6'),
    ('10.1.2', R_USB2),
    ('10.1.3.1', 'rule:U3-H2,run:hubm,run:hub2,run:hub5'),
    ('10.1.3.2', 'rule:U3-H2,rule:U3-H4,run:hubux'),
    ('10.1.3.3', 'rule:U3-H2,run:hg2m'),
    ('10.1.4', 'rule:U3-H11,run:hubwk'),
    ('10.1.5', R_UNT),
    ('10.1.6.1', 'rule:U3-H13,run:hubq'),
    ('10.1.6.2', 'rule:U3-H13,rule:U3-H14,run:hg2m'),
    ('10.1.6', 'rule:U3-H13,run:hubq'),
    ('10.1', 'run:hubr'),
    ('10.2.2', 'rule:U3-H8,run:hubpm'),
    ('10.2', 'rule:U3-H8,rule:U3-P1,run:hubpm,run:hubux'),
    ('10.3.1.6', 'rule:U3-H7,rule:U3-H9,run:hubr,run:hubrst,run:hg2r'),
    ('10.3.1.5', 'rule:U3-H7,rule:U3-H8,run:hubr,run:hubpm'),
    ('10.3.1.1', 'run:hubr,run:hubp'),
    ('10.3.1.2', 'run:hubr,run:hubp'),
    ('10.3.1.3', 'run:hubr,run:hg2'),
    ('10.3.1.4', R_NOMOD),
    ('10.3.1.7', R_NOMOD),
    ('10.3.1.8', R_NOMOD),
    ('10.3.1.9', R_NOMOD),
    ('10.3.1.10', 'run:hubp'),
    ('10.3.1.11', R_NOMOD),
    ('10.3.3', R_UNT),
    ('10.3', 'run:hubr'),
    ('10.4.1', 'rule:U3-H8,run:hubpm'),
    ('10.4.2.1', 'rule:U3-H8,rule:U3-H5,run:hubpm,run:hub2'),
    ('10.4.2.2', 'rule:U3-H8,rule:U3-P1,run:hubpm'),
    ('10.4.2.3', 'rule:U3-H8,rule:U3-P1,run:hubpm'),
    ('10.4.2.4', 'rule:U3-H3,rule:U3-H4,run:hubux,run:hg2u'),
    ('10.4.2.5', 'rule:U3-H3,rule:U3-H4,run:hubux,run:hg2u'),
    ('10.4.2.6', 'rule:U3-H11,run:hubwk'),
    ('10.4', 'rule:U3-H8,run:hubpm'),
    ('10.5.1.5', R_NOMOD),
    ('10.5', 'rule:U3-T1,rule:U3-X2,run:hubr,run:hg2'),
    ('10.6', 'rule:U3-P1,rule:U3-P8,rule:U3-X8,run:hubr,run:hubwk,run:hubpm'),
    ('10.7.3', R_UNT),
    ('10.7.4', 'rule:U3-H13,run:hubq'),
    ('10.7.5', 'rule:U3-H2,run:hubm'),
    ('10.7', 'rule:U3-H1,run:hubr'),
    ('10.8.4', 'rule:U3-H13,run:hg2m'),
    ('10.8.5', 'rule:U3-H13,run:hg2m'),
    ('10.8.6', 'rule:U3-H14,run:hg2m'),
    ('10.8.7', 'rule:U3-H14,run:hg2m'),
    ('10.8.8', 'rule:U3-H5,run:hg2,run:hg2s'),
    ('10.8', 'rule:U3-H14,run:hg2m'),
    ('10.9.2.3', 'rule:U3-H12,run:hubr'),
    ('10.9.2.4', 'rule:U3-H6,run:hubr'),
    ('10.9.2', 'rule:U3-H1,run:hubr'),
    ('10.9.4.1', 'rule:U3-H1,run:hubr'),
    ('10.9.4.2', 'rule:U3-H6,run:hubr'),
    ('10.9.4.3', 'rule:U3-H1,run:hubr'),
    ('10.9.4.4.1', 'rule:U3-H2,rule:U3-H3,rule:U3-H4,rule:U3-H5,run:hubux,run:hubux2,run:hubr'),
    ('10.9.4.4.2', 'rule:U3-H2,rule:U3-H3,rule:U3-H4,rule:U3-H14,run:hg2m,run:hg2u'),
    ('10.9.4.4.3', 'rule:U3-H2,rule:U3-H14,run:hubq,run:hg2m'),
    ('10.9.4.4.4', 'rule:U3-H14,run:hg2m'),
    ('10.9.4.4', 'rule:U3-H2,rule:U3-H4,run:hubux'),
    ('10.9.4', 'rule:U3-H1,run:hubr'),
    ('10.9', 'rule:U3-H1,run:hubr'),
    ('10.10', 'rule:U3-H11,run:hubwk'),
    ('10.11', 'rule:U3-H9,run:hubrst,run:hg2r'),
    ('10.12', 'reason:the hub only powers a port on SetPortFeature(PORT_POWER); ganging, power switching and power sensing are not modelled (README 9)'),
    ('10.13.5', R_NOMOD),
    ('10.13', 'rule:U3-H10,run:hubsc'),
    ('10.14', 'reason:SetConfiguration / hub configuration values beyond configuration 1 are not modelled (README 9)'),
    ('10.15.1', 'run:hubr'),
    ('10.15.2', 'run:hubr,run:hubp,run:hubm'),
    ('10.15', 'run:hubr'),
    ('10.16.1', 'run:hubr'),
    ('10.16.2.1', 'reason:ClearHubFeature (C_HUB_LOCAL_POWER / C_HUB_OVER_CURRENT) is not modelled (README 9)'),
    ('10.16.2.2', 'rule:U3-H10,run:hubsc,run:hubr'),
    ('10.16.2.3', 'run:hubr,run:hubp'),
    ('10.16.2.4', 'reason:GetHubStatus is not modelled (README 9)'),
    ('10.16.2.5', 'reason:the port error count is not modelled (README 9)'),
    ('10.16.2.6.3', 'reason:the extended port status is not modelled (README 9)'),
    ('10.16.2.6', 'rule:U3-H7,rule:U3-H10,run:hubr,run:hubrst,run:hubsc'),
    ('10.16.2.7', R_UNT),
    ('10.16.2.9', 'run:hubr'),
    ('10.16.2.10', 'rule:U3-H7,rule:U3-H8,rule:U3-H9,run:hubr,run:hubpm,run:hubrst'),
    ('10.16', 'run:hubr'),
    ('10.17', R_HOST),
    ('10.18', R_HOST),
    ('10.19', 'rule:U3-H1,rule:U3-H11,run:hubr'),
    ('11.', R_USB2),
]


def section_target(aid):
    sec = aid.split('#')[0]
    for pre, tgt in SECTIONS:
        if sec == pre.rstrip('.') or sec.startswith(pre.rstrip('.') + '.') or (pre.endswith('.') and sec.startswith(pre)):
            return tgt
    return None


def cts_class(col):
    c = col.strip()
    if c.startswith('LVS'):
        return 'LVS'
    m = re.search(r'TD\s*([0-9]+\.[0-9]+)', c)
    if m and not c.lower().startswith('chapter') and 'Link' not in c:
        return 'TD ' + m.group(1)
    if re.search(r'ntestable|Not [Tt]est|Not being|TBD|Not Testing', c):
        return 'UNT'
    return 'OTHER'


def main():
    ids, out = sys.argv[1], sys.argv[2]
    rows = [l.rstrip('\n').split('\t') for l in open(ids) if l.strip()]
    with open(out, 'w') as f:
        for kind, rid, text in rows:
            if kind == 'T':
                f.write(f'T\t{rid}\t{TESTS[rid]}\n')
                continue
            cls = cts_class(text)
            sec = section_target(rid)
            if cls == 'UNT':
                tgt = R_UNT
            elif cls.startswith('TD ') and cls in TESTS and not TESTS[cls].startswith('reason:'):
                tgt = TESTS[cls]
            elif sec is not None:
                tgt = sec
            elif cls.startswith('TD ') and cls in TESTS:
                tgt = TESTS[cls]
            elif cls == 'LVS':
                tgt = R_LVS
            elif cls == 'OTHER':
                tgt = R_IMP
            else:
                tgt = R_NOMOD
            f.write(f'A\t{rid}\t{tgt}\n')


if __name__ == '__main__':
    main()
