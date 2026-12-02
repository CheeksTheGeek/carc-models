// Copyright (c) 2026 Chaitanya Sharma. All rights reserved. Proprietary and confidential.
//! The Hub Compliance Test gate (README 7.49): every test (`TD x.y` of the contents list) and every assertion of the USB 3.2 Hub Compliance Tests 1.21 has a target in
//! `docs/ref/usb3/hubcts_map.tsv`: a rule of the catalogue, a configuration of `tools/usb3/run_all.sh`, or a stated reason. `docs/ref/usb3/hubcts_ids.tsv` is the committed extraction of the
//! specification text (`tools/usb3/hubcts.py`); when the text is at hand (`HUBCTS_TXT`, default `/mnt/ssd/carc-models-specs/usbcts/USB_3.2_Hub_Compliance_Tests-ver_1.21.txt`) a fresh extraction
//! must equal it. The gate fails on an unmapped entry (`tests/hubcts.rs::an_unmapped_test_fails_the_gate` feeds it one).

use std::collections::{BTreeMap, BTreeSet};
use usb3::Rule;

fn root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(p: &str) -> String {
    std::fs::read_to_string(root().join(p)).unwrap_or_else(|e| panic!("{p}: {e}"))
}

/// `kind id text` rows of a TSV.
fn rows(s: &str) -> Vec<(String, String, String)> {
    s.lines().filter(|l| !l.trim().is_empty()).map(|l| {
        let mut f = l.splitn(3, '\t');
        (f.next().unwrap().to_string(), f.next().unwrap_or("").to_string(), f.next().unwrap_or("").to_string())
    }).collect()
}

/// The names of the configurations of run_all.sh (`"name|-G ..."` lines of CONFIGS).
fn run_names(sh: &str) -> BTreeSet<String> {
    let mut v = BTreeSet::new();
    let mut in_cfg = false;
    for l in sh.lines() {
        if l.starts_with("CONFIGS=(") {
            in_cfg = true;
            continue;
        }
        if in_cfg && l.starts_with(')') {
            break;
        }
        if in_cfg && let Some(n) = l.trim().strip_prefix('"').and_then(|x| x.split('|').next()) {
            v.insert(n.to_string());
        }
    }
    v
}

/// Check `map` against `ids`: returns the problems (empty: the gate passes) and the number of entries checked.
fn gate(ids: &str, map: &str, rules: &BTreeSet<String>, runs: &BTreeSet<String>) -> (Vec<String>, usize) {
    let mut bad = Vec::new();
    let mapped: BTreeMap<(String, String), String> = rows(map).into_iter().map(|(k, i, t)| ((k, i), t)).collect();
    let want = rows(ids);
    for (k, i, _) in &want {
        match mapped.get(&(k.clone(), i.clone())) {
            None => bad.push(format!("{k} {i}: not mapped")),
            Some(t) => {
                if t.trim().is_empty() {
                    bad.push(format!("{k} {i}: empty target"));
                }
                if let Some(r) = t.strip_prefix("reason:") {
                    if r.trim().len() < 12 {
                        bad.push(format!("{k} {i}: the stated reason is too short"));
                    }
                } else {
                    for x in t.split(',') {
                        match x.split_once(':') {
                            Some(("rule", r)) if rules.contains(r) => {}
                            Some(("run", r)) if runs.contains(r) => {}
                            _ => bad.push(format!("{k} {i}: unknown target `{x}`")),
                        }
                    }
                }
            }
        }
    }
    let have: BTreeSet<(String, String)> = want.iter().map(|(k, i, _)| (k.clone(), i.clone())).collect();
    for key in mapped.keys() {
        if !have.contains(key) {
            bad.push(format!("{} {}: mapped but not in the specification extraction", key.0, key.1));
        }
    }
    (bad, want.len())
}

fn ctx() -> (String, String, BTreeSet<String>, BTreeSet<String>) {
    let rules: BTreeSet<String> = Rule::ALL.iter().map(|r| r.id().to_string()).collect();
    (read("docs/ref/usb3/hubcts_ids.tsv"), read("docs/ref/usb3/hubcts_map.tsv"), rules, run_names(&read("tools/usb3/run_all.sh")))
}

#[test]
fn every_hub_cts_test_and_assertion_has_a_target() {
    let (ids, map, rules, runs) = ctx();
    let (bad, n) = gate(&ids, &map, &rules, &runs);
    assert!(n >= 600, "the extraction has only {n} entries");
    assert!(bad.is_empty(), "{} problems, first: {:?}", bad.len(), &bad[..bad.len().min(10)]);
    let t = rows(&ids).iter().filter(|r| r.0 == "T").count();
    assert_eq!(t, 33, "the contents list of the CTS has 33 tests");
    eprintln!("hub CTS: {n} entries ({t} tests) mapped");
}

#[test]
fn an_unmapped_test_fails_the_gate() {
    let (ids, map, rules, runs) = ctx();
    // one assertion and one test removed from the map, one invented target
    let cut: String = map.lines().filter(|l| !l.starts_with("A\t10.9.4.4.1#3\t") && !l.starts_with("T\tTD 10.27\t")).map(|l| format!("{l}\n")).collect();
    let (bad, _) = gate(&ids, &cut, &rules, &runs);
    assert!(bad.iter().any(|b| b.contains("10.9.4.4.1#3") && b.contains("not mapped")), "{bad:?}");
    assert!(bad.iter().any(|b| b.contains("TD 10.27") && b.contains("not mapped")), "{bad:?}");
    let invented = map.replacen("rule:U3-H1,", "rule:U3-H99,", 1);
    let (bad, _) = gate(&ids, &invented, &rules, &runs);
    assert!(bad.iter().any(|b| b.contains("U3-H99")), "{bad:?}");
    let ghost = map.replacen("run:hubr", "run:no_such_run", 1);
    let (bad, _) = gate(&ids, &ghost, &rules, &runs);
    assert!(bad.iter().any(|b| b.contains("no_such_run")), "{bad:?}");
}

#[test]
fn the_extraction_matches_the_specification_text_when_it_is_at_hand() {
    let p = std::env::var("HUBCTS_TXT").unwrap_or_else(|_| "/mnt/ssd/carc-models-specs/usbcts/USB_3.2_Hub_Compliance_Tests-ver_1.21.txt".into());
    if !std::path::Path::new(&p).exists() {
        eprintln!("hub CTS text not at hand ({p}): extraction not re-checked");
        return;
    }
    let out = std::env::temp_dir().join(format!("hubcts-{}.tsv", std::process::id()));
    let st = std::process::Command::new("python3").arg("-I").arg(root().join("tools/usb3/hubcts.py")).arg(&p).arg(&out).status().expect("python3");
    assert!(st.success());
    let fresh = std::fs::read_to_string(&out).unwrap();
    let _ = std::fs::remove_file(&out);
    let ids = read("docs/ref/usb3/hubcts_ids.tsv");
    let key = |s: &str| rows(s).into_iter().map(|(k, i, _)| (k, i)).collect::<BTreeSet<_>>();
    assert_eq!(key(&fresh), key(&ids), "docs/ref/usb3/hubcts_ids.tsv is out of date with the specification text");
}
