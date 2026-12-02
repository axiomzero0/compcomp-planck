// CEP:FILE: tools/extractor/src/dif/run.rs
// CEP:WHAT: The DIF run orchestration: run (regenerates ground truth, builds the three crates, runs the complete-domain DIF harnesses, writes dated sha256 artifacts), sha_of.
// CEP:WHY: DR-8.3: complete-domain differential qualification — kernel vs extracted, no sampling.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: tools/fv/extract/artifacts/dif-* dated PASS records.
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none

use super::artifact::{ARTIFACT_DIR, utc_stamp_now, sha256_hex};
use super::check::{check, die, parse_all_units};
use super::dump::build_dump_plan;
use super::runio::{parse_list_nat, parse_nat_len, run_capture};
use crate::{gt, parse, transcribe};
use std::path::Path;
use std::process::Command;

pub fn run(root: &Path) {
    // 0. One-time migration (DR-8.7): remove superseded plain-text ground
    //    truth mechanically over all crates.
    for crate_name in ["planck_effect", "planck_charclass", "planck_operator"] {
        let gt_dir = root.join("extract").join(crate_name).join("ground_truth");
        if let Ok(rd) = std::fs::read_dir(&gt_dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().map(|x| x == "txt").unwrap_or(false) {
                    std::fs::remove_file(&p).expect("remove legacy txt ground truth");
                    println!("dif: migrated superseded plain-text ground truth out: {}", p.display());
                }
            }
        }
    }

    // 0.5 Reference transcription (DR-8.8 v2.15): regenerate the operator
    //     data unit from the reference source — regeneration is the only
    //     edit path.
    transcribe::transcribe(root);

    // 1. Enforce the hand-edit ban first: drift fails the run loudly.
    if let Err(e) = check(root) {
        eprintln!("ERROR: {}", e);
        std::process::exit(1);
    }

    // 2. Kernel-check the proof layer and build the .vo the oracle Requires.
    let (so, se, ok) = run_capture(Command::new("bash").arg("build.sh").current_dir(root.join("rocq")));
    if !ok {
        eprintln!("ERROR: rocq/build.sh failed:\n{}\n{}", so, se);
        std::process::exit(1);
    }

    // 2.5 CEP lint of the proof layer (DR-8.4 mechanical enforcement).
    let exe = std::env::current_exe().expect("current exe");
    let (so, se, ok) = run_capture(Command::new(exe).arg("lint-cep").current_dir(root));
    if !ok {
        eprintln!("ERROR: lint-cep failed:\n{}\n{}", so, se);
        std::process::exit(1);
    }

    // 3. Compile the ground-truth oracle and capture the kernel dumps.
    let (so, se, ok) = run_capture(
        Command::new("coqc")
            .args(["-Q", "Effect", "Effect", "Effect/DifGroundTruth.v"])
            .current_dir(root.join("rocq")),
    );
    if !ok {
        eprintln!("ERROR: coqc DifGroundTruth.v failed:\n{}\n{}", so, se);
        std::process::exit(1);
    }

    // 4. Parse the dumps per the mechanical plan.
    let gtv = std::fs::read_to_string(root.join("rocq/Effect/DifGroundTruth.v")).expect("gtv");
    let plan = build_dump_plan(&gtv);
    let list_region = match so.find(" : nat\n") {
        Some(p) => &so[p + " : nat\n".len()..],
        None => die("cannot locate the length-dump terminator"),
    };
    let enum_len = parse_nat_len(&so).unwrap_or_else(|e| die(&format!("parsing enumeration length: {}", e)));
    if enum_len != 256 {
        die(&format!(
            "enumeration length dump mismatch: {} vs expected 256",
            enum_len
        ));
    }
    // assemble effect tables from chunks (256 per chunk, one chunk per row)
    let mut tables: std::collections::HashMap<String, Vec<usize>> = std::collections::HashMap::new();
    let mut effect_chunk_rows: std::collections::HashMap<String, Vec<Vec<usize>>> =
        std::collections::HashMap::new();
    let mut dump_i = 0usize;
    for d in plan.iter() {
        if d.name == "<length>" {
            // the length dump is ': nat', not a list dump — skip it without
            // consuming a list-dump index
            continue;
        }
        let chunk = parse_list_nat(list_region, dump_i)
            .unwrap_or_else(|e| die(&format!("parsing kernel dump {} for {}: {}", dump_i, d.name, e)));
        if chunk.len() != d.size {
            die(&format!(
                "dump {} for {} has {} entries, expected {}",
                dump_i,
                d.name,
                chunk.len(),
                d.size
            ));
        }
        if d.crate_name == "planck_effect" {
            effect_chunk_rows
                .entry(d.name.clone())
                .or_default()
                .push(chunk);
        } else {
            tables.insert(d.name.clone(), chunk);
        }
        dump_i += 1;
    }
    for (name, chunks) in effect_chunk_rows {
        let flat: Vec<usize> = chunks.into_iter().flatten().collect();
        if flat.len() != 65_536 {
            die(&format!(
                "effect table {} has {} entries, expected 65536",
                name,
                flat.len()
            ));
        }
        tables.insert(name, flat);
    }

    // 5. Reference-axis data (mechanical transcription from the reference
    //    sources) + ground-truth emission as generated Rust source (DR-8.7).
    let op_ref_src = std::fs::read_to_string(root.join(transcribe::REF_OPERATOR)).expect("ref op");
    let op_ref_sha = sha256_hex(op_ref_src.as_bytes());
    let (ref_rows, decl_order, _prec) = transcribe::parse_ref_operator(&op_ref_src);
    let ref_keys_sorted: Vec<String> = ref_rows.iter().map(|r| r.token.clone()).collect();
    let sweep = gt::sweep_keys(&ref_keys_sorted);
    let sweep_expect: Vec<usize> = {
        // the reference axis of the sweep: independent linear scan over the
        // reference keys (the generator's own implementation, distinct from
        // both the extracted binary search and the kernel's list machinery),
        // encoded as the OP NUMBER of the hit row (the same encoding as the
        // kernel oracle's lookup_ix: opid_index of the hit row's opid)
        let mut op_of_sorted_key: Vec<usize> = Vec::new();
        {
            let by_token: std::collections::HashMap<&str, &transcribe::RefRow> =
                ref_rows.iter().map(|r| (r.token.as_str(), r)).collect();
            for tk in &ref_keys_sorted {
                let r = by_token.get(tk.as_str())
                    .unwrap_or_else(|| die(&format!("no reference row for key {}", tk)));
                let pos = decl_order.iter().position(|o| o == &r.id)
                    .unwrap_or_else(|| die(&format!("no OP number for {}", r.id)));
                op_of_sorted_key.push(pos + 1);
            }
        }
        let mut out = Vec::new();
        for k in &sweep {
            let mut hit = 0usize;
            for (i, rk) in ref_keys_sorted.iter().enumerate() {
                let rkb: Vec<u32> = rk.chars().map(|c| c as u32).collect();
                if k == &rkb {
                    hit = op_of_sorted_key[i];
                    break;
                }
            }
            out.push(hit);
        }
        assert_eq!(out.len(), 16_563);
        out
    };

    // effect GT files
    let effect_gt_dir = root.join("extract/planck_effect/ground_truth");
    std::fs::create_dir_all(&effect_gt_dir).expect("mkdir gt");
    let mut all_hashes: Vec<(String, String, String, usize)> = Vec::new(); // (crate, file, sha, entries)
    for name in ["row_join", "row_meet", "row_leq"] {
        let vals = match tables.get(name) {
            Some(v) => v,
            None => die(&format!("effect table {} missing from the kernel dumps", name)),
        };
        let text = gt::ground_truth_rs(name, vals, "rocq/Effect/RowAlgebra.v", &sha_of(root, "rocq/Effect/RowAlgebra.v"));
        let h = sha256_hex(text.as_bytes());
        all_hashes.push(("planck_effect".into(), format!("{}_table.rs", name), h, vals.len()));
        std::fs::write(effect_gt_dir.join(format!("{}_table.rs", name)), &text).expect("write gt");
    }

    // charclass GT files + reference axis
    let cc_gt_dir = root.join("extract/planck_charclass/ground_truth");
    std::fs::create_dir_all(&cc_gt_dir).expect("mkdir gt");
    let cc_src = std::fs::read_to_string(root.join(transcribe::REF_CHARCLASS)).expect("ref cc");
    let cc_sha = sha256_hex(cc_src.as_bytes());
    for u in parse_all_units(root).iter() {
        if u.kind != parse::UnitKind::Byte {
            continue;
        }
        for name in gt::tabulated_byte_functions(u) {
            let vals = match tables.get(&name) {
                Some(v) => v,
                None => die(&format!("charclass table {} missing from the kernel dumps", name)),
            };
            let text = gt::ground_truth_rs(&name, vals, "rocq/Effect/CharClass.v", &sha_of(root, "rocq/Effect/CharClass.v"));
            let h = sha256_hex(text.as_bytes());
            all_hashes.push(("planck_charclass".into(), format!("{}_table.rs", name), h, vals.len()));
            std::fs::write(cc_gt_dir.join(format!("{}_table.rs", name)), &text).expect("write gt");
        }
    }
    let ref_cc = gt::ref_charclass_tables_rs(&cc_src, &cc_sha);
    all_hashes.push((
        "planck_charclass".into(),
        "ref_charclass_tables.rs".into(),
        sha256_hex(ref_cc.as_bytes()),
        6 * 256,
    ));
    std::fs::write(cc_gt_dir.join("ref_charclass_tables.rs"), &ref_cc).expect("write ref cc");

    // operator GT files (bundled) + sweep + reference axis
    let op_gt_dir = root.join("extract/planck_operator/ground_truth");
    std::fs::create_dir_all(&op_gt_dir).expect("mkdir gt");
    let op_src_sha = sha_of(root, "rocq/Effect/OperatorTable.v");
    let bundle = |name: &str, members: &[(&str, &str)]| -> String {
        let mut parts = Vec::new();
        for (k, src) in members {
            let vals = match tables.get(*k) {
                Some(v) => v,
                None => die(&format!("operator table {} missing from the kernel dumps", k)),
            };
            let member = gt::ground_truth_rs(k, vals, "rocq/Effect/OperatorTable.v", &op_src_sha)
                .replace(&format!("{}_TABLE", k.to_uppercase()), src)
                .replace(
                    &format!("// CEP:FILE: (generated ground truth) {}_table.rs", k),
                    &format!("// CEP:FILE: (member of bundle) extract/planck_operator/ground_truth/{}", name),
                );
            parts.push(member);
        }
        let joined = parts.join("\n\n");
        // one shared header for the bundle
        let header = format!(
            "// GENERATED FILE - DO NOT EDIT.\n//\n// Generated mechanically by planck-extractor (dif) from the Coq kernel's\n// vm_compute output over the complete closed domains (CEP-DR-01 §8 DR-8.7:\n// extraction deliverables are Rust compilation units, never plain-text\n// dumps). Hand edits are non-conforming (DR-8.2).\n// CEP:FILE: extract/planck_operator/ground_truth/{}\n// CEP:PROVENANCE: source rocq/Effect/OperatorTable.v (sha256 {}); kernel oracle rocq/Effect/DifGroundTruth.v (vm_compute, Coq 8.20.1); extractor planck-extractor (dif); generated mechanically.\n// CEP:WHAT: Kernel ground-truth tables ({}) over the complete closed domains, as compiled Rust const data consumed by the generated DIF test via include!.\n// CEP:WHY: The DIF oracle is the kernel itself; DR-8.7 requires generated artifacts under extract/ to be Rust compilation units.\n// CEP:STATUS: complete (generated)\n// CEP:FAILURE: A value edit breaks equivalence and fails the DIF loudly; a format edit fails cargo or planck-extractor check.\n// CEP:SECURITY: repository-trusted inputs.\n// CEP:ASSUMES: kernel vm_compute output (Coq 8.20.1, pinned).\n// CEP:COST: compile-time only.\n// CEP:EVIDENCE: rocq/Effect/DifGroundTruth.v; DIF artifacts under tools/fv/extract/artifacts/.\n// CEP:FV-CLASS: FV-2 (generated oracle data; qualified by the DIF it feeds)\n// CEP:FV-PROVER: Coq 8.20.1 kernel (vm_compute)\n// CEP:FV-SCRIPT: tools/extractor (extractor dif; extractor check)\n// CEP:FV-SORRY-COUNT: N/A\n// CEP:FV-REFINEMENT: complete closed-domain oracle data; no sampling.\n// CEP:FV-AXIOMS: none\n\n",
            name, op_src_sha,
            members.iter().map(|(k, _)| *k).collect::<Vec<_>>().join(", ")
        );
        header + &joined
    };
    let op_columns = bundle(
        "op_columns.rs",
        &[
            ("opid_index", "OPID_INDEX_TABLE"),
            ("precedence", "PRECEDENCE_TABLE"),
            ("assoc", "ASSOC_TABLE"),
            ("arity", "ARITY_TABLE"),
            ("arity_count", "ARITY_COUNT_TABLE"),
            ("overloadable", "OVERLOADABLE_TABLE"),
            ("overflow", "OVERFLOW_TABLE"),
        ],
    );
    let op_tbl_columns = bundle(
        "op_table_columns.rs",
        &[
            ("tbl_precedence", "TBL_PRECEDENCE_TABLE"),
            ("tbl_assoc", "TBL_ASSOC_TABLE"),
            ("tbl_arity", "TBL_ARITY_TABLE"),
            ("tbl_overloadable", "TBL_OVERLOADABLE_TABLE"),
            ("tbl_overflow", "TBL_OVERFLOW_TABLE"),
        ],
    );
    let op_key_pairs = bundle(
        "op_key_pairs.rs",
        &[("key_eq", "KEY_EQ_TABLE"), ("key_lt", "KEY_LT_TABLE")],
    );
    let op_prec_pairs = bundle(
        "op_precedence_pairs.rs",
        &[("precedence_compare", "PRECEDENCE_COMPARE_TABLE")],
    );
    let op_sweep = bundle("op_lookup_sweep.rs", &[("lookup_sweep", "LOOKUP_SWEEP_TABLE")]);
    let sweep_keys_text = gt::sweep_keys_rs(&sweep, &op_ref_sha);
    let ref_op = gt::ref_operator_tables_rs(&ref_rows, &decl_order, &ref_keys_sorted, &sweep_expect, &op_ref_sha);
    for (fname, text) in [
        ("op_columns.rs", op_columns),
        ("op_table_columns.rs", op_tbl_columns),
        ("op_key_pairs.rs", op_key_pairs),
        ("op_precedence_pairs.rs", op_prec_pairs),
        ("op_lookup_sweep.rs", op_sweep),
        ("op_sweep_keys.rs", sweep_keys_text),
        ("ref_operator_tables.rs", ref_op),
    ] {
        let h = sha256_hex(text.as_bytes());
        let entries = match fname {
            "op_columns.rs" => 7 * 44,
            "op_table_columns.rs" => 5 * 44,
            "op_key_pairs.rs" => 2 * 1936,
            "op_precedence_pairs.rs" => 1936,
            "op_lookup_sweep.rs" => 16_563,
            "op_sweep_keys.rs" => 16_563,
            "ref_operator_tables.rs" => 7 * 44 + 44 + 16_563,
            _ => 0,
        };
        all_hashes.push(("planck_operator".into(), fname.to_string(), h, entries));
        std::fs::write(op_gt_dir.join(fname), &text).expect("write gt");
    }

    // 6. cargo test in debug AND release for every crate (VR-4 discipline).
    for crate_name in ["planck_effect", "planck_charclass", "planck_operator"] {
        let pkg = root.join("extract").join(crate_name);
        for profile in ["", "--release"] {
            let (so, se, ok) = run_capture(
                Command::new("cargo")
                    .args(["test", profile])
                    .current_dir(&pkg),
            );
            if !ok {
                eprintln!(
                    "ERROR: cargo test {} in {} failed:\n{}\n{}",
                    profile, crate_name, so, se
                );
                std::process::exit(1);
            }
        }
    }

    // 7. Artifacts (VR-4: actual outcomes only; VR-14(a): time-qualified names).
    let art_dir = root.join(ARTIFACT_DIR);
    std::fs::create_dir_all(&art_dir).expect("mkdir artifacts");
    let (date, time) = utc_stamp_now();

    let group = |c: &str| -> Vec<(String, String, usize)> {
        all_hashes
            .iter()
            .filter(|(cc, _, _, _)| cc == c)
            .map(|(_, f, h, n)| (f.clone(), h.clone(), *n))
            .collect()
    };
    let rows_table = |g: &Vec<(String, String, usize)>| -> String {
        g.iter()
            .map(|(f, h, n)| format!("| {} | {} | {} |\n", f, n, h))
            .collect::<Vec<_>>()
            .join("")
    };

    let mk_artifact = |slug: &str, title: &str, what: &str, evidence: &str, tables: String| -> String {
        format!(
            r#"# DIF artifact — {title}

CEP:FILE: tools/fv/extract/artifacts/dif-{slug}-{date}{time}.md
CEP:WHAT: {what}
CEP:WHY: CEP-DR-01 DR-1.5 method DIF; the standing standard requires mechanically extracted code proven equivalent under all workloads of its domain (DR-8.8 v2.9: the complete target domain).
CEP:STATUS: complete
CEP:FAILURE: any mismatch would have failed the run and this artifact would record the failure instead.

STATUS: pass
CEP:ASSUMES: Coq 8.20.1 kernel (oracle); pinned enumerations and encodings shared by both sides (single generator); the reference axis generated mechanically from the reference sources (DR-8.8 v2.15).
CEP:COST: kernel evaluation + cargo test.
CEP:EVIDENCE: {evidence}
CEP:SECURITY: repository-trusted inputs.

## Ground truth and reference tables (sha256)

| file | entries | sha256 |
| ---- | ------- | ------ |
{tables}
## Result

- {result}
- cargo test debug: PASS
- cargo test release: PASS
- verdict: DIF PASS — function-level equivalence over the complete pinned domain(s)
"#,
            slug = slug,
            title = title,
            date = date,
            time = time,
            what = what,
            evidence = evidence,
            tables = tables,
            result = evidence
        )
    };

    let art_effect = mk_artifact(
        "rowalgebra",
        "extracted row functions vs Coq kernel (complete domain)",
        "DIF differential-equivalence record: planck_effect extracted Rust vs kernel vm_compute ground truth over the complete 2^8 x 2^8 domain (65,536 pairs per function; join, meet, leq), in debug AND release. Ground truth is emitted as generated Rust source under extract/planck_effect/ground_truth/ (DR-8.7).",
        "the table below; ground truth under extract/planck_effect/ground_truth/ (generated Rust source, sha256 recorded); lint-cep exit 0; cargo test exit 0 in both profiles; pairing counterpart: math/crates/planck-effect-math full-domain EXH (exh_leq_subset_characterization_524288 and the effect-lattice certificates)",
        rows_table(&group("planck_effect")),
    );
    let art_cc = mk_artifact(
        "charclass",
        "extracted character-class predicates vs Coq kernel and the reference (complete 256-byte domain)",
        "DIF differential-equivalence record: planck_charclass extracted Rust vs kernel vm_compute ground truth over the complete 256-byte domain (13 tabulated byte->bool functions) AND vs the reference kernel's EXH-certified truth tables (three-way agreement), in debug AND release (DR-8.8 v2.9: every value the target u8 can hold is checked).",
        "the table below; ground truth under extract/planck_charclass/ground_truth/ (generated Rust source, sha256 recorded); lint-cep exit 0; cargo test exit 0 in both profiles; kernel laws: rocq/Effect/CharClass.v (complete-domain, zero admits)",
        rows_table(&group("planck_charclass")),
    );
    let art_op = mk_artifact(
        "operator",
        "extracted operator table vs Coq kernel and the reference (closed domains + 16,563-key sweep)",
        "DIF differential-equivalence record: planck_operator extracted Rust vs kernel vm_compute ground truth over the closed domains (44 rows x 12 column/accessor tables, 44 sorted-table columns, 1936 key_eq/key_lt pairs, 1936 precedence_compare pairs) and the pinned 16,563-key lookup sweep, AND vs the reference kernel (three-way agreement), in debug AND release; discharges the pinned v2.8 mappings (key_eq -> ==, key_lt -> <, row_at -> array index, nat -> u8) over the complete pinned domains.",
        "the table below; ground truth under extract/planck_operator/ground_truth/ (generated Rust source, sha256 recorded); lint-cep exit 0; cargo test exit 0 in both profiles; kernel laws: rocq/Effect/OperatorTable.v + OperatorEnums.v (complete closed domains, zero admits)",
        rows_table(&group("planck_operator")),
    );
    for (slug, art) in [
        ("rowalgebra", art_effect),
        ("charclass", art_cc),
        ("operator", art_op),
    ] {
        let art_path = art_dir.join(format!("dif-{}-{}{}.md", slug, date, time));
        std::fs::write(&art_path, art).expect("write artifact");
        println!("dif: PASS ({}), artifact {}", slug, art_path.display());
    }
}

pub(crate) fn sha_of(root: &Path, rel: &str) -> String {
    let bytes = std::fs::read(root.join(rel)).expect("read source for sha");
    sha256_hex(&bytes)
}
