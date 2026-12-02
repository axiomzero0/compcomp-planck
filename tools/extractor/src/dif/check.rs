// CEP:FILE: tools/extractor/src/dif/check.rs
// CEP:WHAT: The hand-edit ban check: parse_all_units, generated_files (the generated-file inventory), check (regenerate + diff for kernel-independent files), check_ground_truth (header/boundary/declared-and-actual-count guards, DR-8.7 plain-text ban), check_exit.
// CEP:WHY: DR-8.2/DR-8.7 enforcement: a hand edit to a generated artifact is a detected violation, not an exception.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: extractor check: OK — all generated files match their mechanical provenance.
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none

use super::artifact::sha256_hex;
use crate::{emit, gt, parse, transcribe};
use std::path::{Path, PathBuf};

// ------- generated-file inventory (for the hand-edit ban) -------

pub fn parse_all_units(root: &Path) -> Vec<parse::ParseUnit> {
    let mut units = Vec::new();
    for rel in crate::ROOT_FILES {
        let src = std::fs::read_to_string(root.join(rel))
            .unwrap_or_else(|e| {
                eprintln!("ERROR: cannot read {}: {}", rel, e);
                std::process::exit(2);
            });
        units.push(parse::parse_unit(rel, &src));
    }
    units
}

pub fn generated_files(root: &Path, units: &[parse::ParseUnit]) -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();

    // the transcribed data unit (regenerate + diff — DR-8.8 v2.15)
    let op_src = std::fs::read_to_string(root.join(transcribe::REF_OPERATOR))
        .unwrap_or_else(|e| die(&format!("cannot read the reference source: {}", e)));
    let op_sha = sha256_hex(op_src.as_bytes());
    let (rows, decl_order, _prec) = transcribe::parse_ref_operator(&op_src);
    out.push((
        root.join("rocq/Effect/OperatorTableData.v"),
        transcribe::transcribe_operator_data_v(&rows, &decl_order, &op_sha),
    ));

    // per-crate generated sources: lib.rs, Cargo.toml, dif test
    let mut order: Vec<&'static str> = Vec::new();
    for u in units {
        let c = emit::crate_for(u);
        if !order.contains(&c) {
            order.push(c);
        }
    }
    for c in order {
        let group: Vec<&parse::ParseUnit> = units.iter().filter(|u| emit::crate_for(u) == c).collect();
        let dir = root.join("extract").join(c);

        // regenerate lib.rs exactly as emit_all does
        let mut lib = String::new();
        let crate_enums: Vec<parse::EnumDecl> =
            group.iter().flat_map(|u| u.enums.clone()).collect();
        for u in &group {
            let src_bytes = std::fs::read(root.join(&u.file)).expect("read source for sha");
            let sha = sha256_hex(&src_bytes);
            let dir_rel = format!("extract/{}", c);
            let what = match u.kind {
                parse::UnitKind::Row => String::from("the row domain (2^8-element tuple-of-bool lattice), the eight accessors, join/meet/leq, and the pinned v1 prelude mapping (orb -> x|y, andb -> x&y, implb -> if x { y } else { true })"),
                parse::UnitKind::Byte => String::from("the pinned ASCII character-class predicates over the u8 domain (whitespace, decimal/hex digit, identifier start/continue, comment-introducer lead bytes), the pinned named constants, and the v1 prelude mapping"),
                parse::UnitKind::Operator => String::from("the closed column enums (opid 44 variants, assoc, arity, overflow, ordering, lookup_error), the pinned operator-row data (keys as &'static str via the v2.6 mapping, 7-tuple rows, sorted table), the five column accessors, the OP-number projection, the precedence comparison, and the fuel-shaped binary-search lookup over the pinned const array"),
                parse::UnitKind::Token => String::from("the v3 token-domain kernels (DR-8.9): the pinned aliases, the closed token enums, per-radix digit classification, the guarded radix fold, exact integer-type range checks, the identifier grammar validator, and char-literal escape decoding"),
            };
            let is_first = lib.is_empty();
            if is_first {
                lib.push_str(&emit::unit_header_pub(&u.file, &sha, &what, &dir_rel));
            } else {
                lib.push_str(&emit::unit_header_plain(&u.file, &sha, &what, &dir_rel));
            }
            lib.push_str("\n");
            // preludes and enums are crate-level: emit them once, with the
            // first unit of the crate
            if is_first {
                match u.kind {
                    parse::UnitKind::Row => {
                        lib.push_str(emit::PRELUDE_V1);
                        lib.push_str("\n");
                    }
                    _ => {
                        lib.push_str(emit::PRELUDE_V1);
                        lib.push_str("\n");
                        lib.push_str(emit::PRELUDE_V2);
                        lib.push_str("\n");
                    }
                }
                if u.kind == parse::UnitKind::Operator || u.kind == parse::UnitKind::Token {
                    lib.push_str(&emit::enums_to_rust(&crate_enums));
                }
            }
            for d in &u.definitions {
                if emit::PINNED_SKIP.contains(&d.name.as_str()) {
                    continue; // pinned-mapped: nothing is emitted
                }
                if d.fuel_fixpoint.is_some() {
                    lib.push_str(&emit::fixpoint_to_rust(d, &crate_enums));
                } else {
                    lib.push_str(&emit::def_to_rust(d, &crate_enums));
                }
                lib.push_str("\n\n");
            }
        }
        out.push((dir.join("src").join("lib.rs"), lib));

        let cargo = format!(
            "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2021\"\ndescription = \"Mechanically extracted Rust of the pinned foundation proofs (generated by planck-extractor; DO NOT EDIT).\"\n\n[lib]\npath = \"src/lib.rs\"\n",
            c.replace('_', "-")
        );
        out.push((dir.join("Cargo.toml"), cargo));

        let test = match group[0].kind {
            parse::UnitKind::Row => {
                let u0 = group[0];
                let (ty_name, width) = u0.row_type.clone().expect("row type alias");
                emit::dif_test_source(
                    &u0.file,
                    &sha256_hex(&std::fs::read(root.join(&u0.file)).expect("src")),
                    &ty_name,
                    width,
                    &gt::tabulated_functions(u0),
                )
            }
            parse::UnitKind::Byte => emit::dif_test_source_charclass(root, &group),
            parse::UnitKind::Operator => emit::dif_test_source_operator(root, &group),
            parse::UnitKind::Token => emit::dif_test_source_token(root, &group),
        };
        out.push((dir.join("tests").join("dif_test.rs"), test));
    }

    // the kernel oracle .v (all units)
    let gtv = gt::ground_truth_v(units);
    out.push((root.join("rocq").join("Effect").join("DifGroundTruth.v"), gtv));
    out
}

pub(crate) fn die(msg: &str) -> ! {
    eprintln!("ERROR: {}", msg);
    std::process::exit(1);
}

pub fn check(root: &Path) -> Result<(), String> {
    let units = parse_all_units(root);
    let mut drift = Vec::new();
    for (path, expected) in generated_files(root, &units) {
        let actual = std::fs::read_to_string(&path).unwrap_or_default();
        if actual != expected {
            drift.push(path.display().to_string());
        }
    }
    let failures: Vec<String> = drift
        .into_iter()
        .map(|p| format!("{} drifted from its mechanical provenance", p))
        .collect();
    check_ground_truth(root, &units)?;
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "HAND-EDIT BAN VIOLATION (CEP-DR-01 §4 layer 2): the following generated files are non-conforming — regenerate with `planck-extractor extract` and re-run `planck-extractor dif`:\n  {}",
            failures.join("\n  ")
        ))
    }
}

/// DR-8.7 guard, extended to all three crates: ground truth under extract/ is
/// generated Rust source with the pinned header/provenance/boundary form and
/// mechanically-known declared lengths; value truth stays the DIF's job.
pub(crate) fn check_ground_truth(root: &Path, units: &[parse::ParseUnit]) -> Result<(), String> {
    // expected declared sizes per const name (mechanically derived from the
    // parsed units and the pinned domain sizes)
    let mut sizes: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for u in units {
        match u.kind {
            parse::UnitKind::Row => {
                let (_, row_fns, bool_fns) = effect_tables(u);
                for name in row_fns.iter().chain(bool_fns.iter()) {
                    sizes.insert(format!("{}_TABLE", name.to_uppercase()), 65_536);
                }
            }
            parse::UnitKind::Byte => {
                for name in gt::tabulated_byte_functions(u) {
                    sizes.insert(format!("{}_TABLE", name.to_uppercase()), 256);
                }
                for (name, _) in REF_CC_TABLES {
                    sizes.insert(name.to_string(), 256);
                }
            }
            parse::UnitKind::Operator => {
                for (name, sz) in OP_TABLE_SIZES {
                    sizes.insert(name.to_string(), sz);
                }
            }
            parse::UnitKind::Token => {
                // the v3.8 token-domain table sizes (DR-8.9)
                sizes.insert(String::from("DIGIT_VALUE_TABLE"), 1_024);
                sizes.insert(String::from("FOLD_STATUS_TABLE"), 44_616);
                sizes.insert(String::from("FOLD_VALUE_TABLE"), 44_616);
                sizes.insert(String::from("IDENT_TABLE"), 423);
                sizes.insert(String::from("CHAR_RAW_STATUS_TABLE"), 256);
                sizes.insert(String::from("CHAR_RAW_VALUE_TABLE"), 256);
                sizes.insert(String::from("CHAR_XHH_STATUS_TABLE"), 256);
                sizes.insert(String::from("CHAR_XHH_VALUE_TABLE"), 256);
                sizes.insert(String::from("CHAR_NAMED_STATUS_TABLE"), 7);
                sizes.insert(String::from("CHAR_NAMED_VALUE_TABLE"), 7);
                sizes.insert(String::from("CHAR_U_STATUS_TABLE"), 8);
                sizes.insert(String::from("CHAR_U_VALUE_TABLE"), 8);
            }
        }
    }
    for crate_name in ["planck_effect", "planck_charclass", "planck_operator"] {
        let gt_dir = root.join("extract").join(crate_name).join("ground_truth");
        if let Ok(rd) = std::fs::read_dir(&gt_dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().map(|x| x == "txt").unwrap_or(false) {
                    return Err(format!(
                        "DR-8.7 VIOLATION: legacy plain-text ground truth {} — extraction deliverables are Rust compilation units; run `planck-extractor dif` to regenerate as generated Rust source",
                        p.display()
                    ));
                }
                if p.extension().map(|x| x == "rs").unwrap_or(false) {
                    let text = std::fs::read_to_string(&p)
                        .map_err(|e| format!("{}: {}", p.display(), e))?;
                    if !text.starts_with("// GENERATED FILE - DO NOT EDIT.") {
                        return Err(format!(
                            "{}: header tampered or missing (hand-edit ban)",
                            p.display()
                        ));
                    }
                    if !text.contains("CEP:PROVENANCE:") {
                        return Err(format!(
                            "{}: missing CEP:PROVENANCE (DR-8.2)",
                            p.display()
                        ));
                    }
                    if !text.trim_end().ends_with("];") {
                        return Err(format!(
                            "{}: trailing content after the last const block (hand-edit ban)",
                            p.display()
                        ));
                    }
                    // per-const declared length + entry count
                    let mut rest = text.as_str();
                    while let Some(pos) = rest.find("pub const ") {
                        let after = &rest[pos + "pub const ".len()..];
                        let name_end = after.find(':').unwrap_or(0);
                        let name = after[..name_end].trim().to_string();
                        let decl_end = after.find("= [").unwrap_or_else(|| {
                            die(&format!("{}: malformed const {}", p.display(), name))
                        });
                        let type_seg = &after[name_end + 1..decl_end];
                        let bracket = type_seg.find(']').unwrap_or_else(|| {
                            die(&format!("{}: malformed const type {}", p.display(), name))
                        });
                        let declared: usize = type_seg[..bracket]
                            .split(';')
                            .nth(1)
                            .unwrap_or("")
                            .trim()
                            .parse()
                            .map_err(|_| {
                                format!(
                                    "{}: missing or bad declared length for {}",
                                    p.display(),
                                    name
                                )
                            })?;
                        let expected = sizes.get(&name).unwrap_or_else(|| {
                            die(&format!(
                                "{}: const {} is not in the mechanical size table",
                                p.display(),
                                name
                            ))
                        });
                        if declared != *expected {
                            return Err(format!(
                                "{}: {} declares {} entries, expected {}",
                                p.display(),
                                name,
                                declared,
                                expected
                            ));
                        }
                        let body = &after[decl_end + 3..];
                        let body_end = find_array_terminator(body).unwrap_or_else(|| {
                            die(&format!("{}: malformed const body {}", p.display(), name))
                        });
                        let count = count_array_entries(&body[..body_end]);
                        if count != *expected {
                            return Err(format!(
                                "{}: {} has {} entries, expected {} (value edits also fail the DIF)",
                                p.display(),
                                name,
                                count,
                                expected
                            ));
                        }
                        rest = &body[body_end + 2..];
                    }
                }
            }
        }
    }
    Ok(())
}

pub(crate) const REF_CC_TABLES: [(&str, ()); 6] = [
    ("REF_WS", ()),
    ("REF_DEC", ()),
    ("REF_HEX", ()),
    ("REF_IDS", ()),
    ("REF_IDC", ()),
    ("REF_COMMENT", ()),
];

pub(crate) const OP_TABLE_SIZES: [(&str, usize); 26] = [
    ("OPID_INDEX_TABLE", 44),
    ("PRECEDENCE_TABLE", 44),
    ("ASSOC_TABLE", 44),
    ("ARITY_TABLE", 44),
    ("ARITY_COUNT_TABLE", 44),
    ("OVERLOADABLE_TABLE", 44),
    ("OVERFLOW_TABLE", 44),
    ("TBL_PRECEDENCE_TABLE", 44),
    ("TBL_ASSOC_TABLE", 44),
    ("TBL_ARITY_TABLE", 44),
    ("TBL_OVERLOADABLE_TABLE", 44),
    ("TBL_OVERFLOW_TABLE", 44),
    ("KEY_EQ_TABLE", 1_936),
    ("KEY_LT_TABLE", 1_936),
    ("PRECEDENCE_COMPARE_TABLE", 1_936),
    ("LOOKUP_SWEEP_TABLE", 16_563),
    ("SWEEP_KEYS", 16_563),
    ("REF_LOOKUP_SWEEP_TABLE", 16_563),
    ("REF_KEYS_TABLE", 44),
    ("REF_OP_OF_SORTED_KEY_TABLE", 44),
    ("REF_PRECEDENCE_TABLE", 44),
    ("REF_ASSOC_TABLE", 44),
    ("REF_ARITY_TABLE", 44),
    ("REF_COUNT_TABLE", 44),
    ("REF_OVERLOADABLE_TABLE", 44),
    ("REF_OVERFLOW_TABLE", 44),
];

/// String-aware scan for the array terminator `];` at depth 0 (outside any
/// string literal) — a &str array whose elements contain the substring `];`
/// (e.g. the two-byte ASCII sweep keys) must not truncate the body scan.
pub(crate) fn find_array_terminator(body: &str) -> Option<usize> {
    let bytes = body.as_bytes();
    let mut i = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if in_string {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        match c {
            '"' => in_string = true,
            ']' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b';' && !in_string {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Escape-aware top-level element counter for a Rust array literal body:
/// walks the text tracking string literals (with backslash escapes) and
/// counts depth-0 separating commas. Works for both numeric and &str arrays.
pub(crate) fn count_array_entries(body: &str) -> usize {
    let mut count = 0usize;
    let mut seen_any = false;
    let mut in_string = false;
    let mut escaped = false;
    for c in body.chars() {
        if in_string {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match c {
            '"' => {
                in_string = true;
                seen_any = true;
            }
            ',' => {
                if seen_any {
                    count += 1;
                    seen_any = false;
                }
            }
            c if !c.is_whitespace() => {
                seen_any = true;
            }
            _ => {}
        }
    }
    if seen_any {
        count += 1;
    }
    count
}

pub(crate) fn effect_tables(u: &parse::ParseUnit) -> (usize, Vec<String>, Vec<String>) {
    let (w, row_fns, bool_fns) = {
        let (r, b) = gt::tabulated_functions(u);
        (u.row_type.clone().expect("row").1, r, b)
    };
    (w, row_fns, bool_fns)
}

pub fn check_exit(root: &Path) {
    match check(root) {
        Ok(()) => println!("check: OK — all generated files match their mechanical provenance"),
        Err(e) => {
            eprintln!("ERROR: {}", e);
            std::process::exit(1);
        }
    }
}
