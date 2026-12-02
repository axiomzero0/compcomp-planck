// CEP:FILE: tools/extractor/src/emit/units.rs
// CEP:WHAT: Crate-level emission orchestration: crate_for (unit -> extract crate name), emit_all (writes the separated extract/ tree, one crate per foundation domain, CEP:PROVENANCE headers), sha_of.
// CEP:WHY: The separation boundary is materialized here: extracted code lands ONLY under extract/, one crate per domain (TRUST-BOUNDARY layer I).
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: extract/planck_effect, extract/planck_charclass, extract/planck_operator (generated); check gate.
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none

use super::*;
use super::header::sha256_hex;
use crate::parse::{ParseUnit, UnitKind};
use std::path::Path;

pub fn crate_for(u: &ParseUnit) -> &'static str {
    match u.kind {
        UnitKind::Row => "planck_effect",
        UnitKind::Byte => "planck_charclass",
        UnitKind::Operator => "planck_operator",
        UnitKind::Token => "planck_token",
    }
}

pub fn emit_all(root: &Path, units: &[ParseUnit]) {
    // group units by crate, preserving order
    let mut order: Vec<&str> = Vec::new();
    let mut grouped: Vec<(&str, Vec<&ParseUnit>)> = Vec::new();
    for u in units {
        let c = crate_for(u);
        if !order.contains(&c) {
            order.push(c);
            grouped.push((c, Vec::new()));
        }
        for g in grouped.iter_mut() {
            if g.0 == c {
                g.1.push(u);
            }
        }
    }

    for (crate_name, group) in &grouped {
        let dir_rel = format!("extract/{}", crate_name);
        let dir = root.join(&dir_rel);
        std::fs::create_dir_all(dir.join("src")).expect("mkdir extract src");
        std::fs::create_dir_all(dir.join("tests")).expect("mkdir extract tests");
        std::fs::create_dir_all(dir.join("ground_truth")).expect("mkdir ground_truth");

        let mut lib = String::new();
        // the constructor table is crate-wide: enums may be declared in one
        // unit and used in another (OperatorEnums declares, OperatorTable uses)
        let crate_enums: Vec<EnumDecl> =
            group.iter().flat_map(|u| u.enums.clone()).collect();
        for u in group {
            // v3 emission gate per unit (DR-8.9)
            EMIT_V3.with(|m| m.set(matches!(u.kind, UnitKind::Token)));
            let src_path = root.join(&u.file);
            let src_bytes = std::fs::read(&src_path).expect("read source for sha");
            let sha = sha256_hex(&src_bytes);
            let what = match u.kind {
                UnitKind::Row => String::from("the row domain (2^8-element tuple-of-bool lattice), the eight accessors, join/meet/leq, and the pinned v1 prelude mapping (orb -> x|y, andb -> x&y, implb -> if x { y } else { true })"),
                UnitKind::Byte => String::from("the pinned ASCII character-class predicates over the u8 domain (whitespace, decimal/hex digit, identifier start/continue, comment-introducer lead bytes), the pinned named constants, and the v1 prelude mapping"),
                UnitKind::Operator => String::from("the closed column enums (opid 44 variants, assoc, arity, overflow, ordering, lookup_error), the pinned operator-row data (keys as &'static str via the v2.6 mapping, 7-tuple rows, sorted table), the five column accessors, the OP-number projection, the precedence comparison, and the fuel-shaped binary-search lookup over the pinned const array"),
                UnitKind::Token => String::from("the v3 token-domain kernels (DR-8.9): the pinned value/scalar/index aliases (u128/u32/usize), the closed radix/ptr_width/int_ty/lit_error enums with argument-carrying variants, the lit_result Result mapping, per-radix digit classification, the guarded radix fold with the pinned failure set, exact integer-type range checks, the identifier grammar validator, and char-literal escape decoding"),
            };
            let is_first = lib.is_empty();
            if is_first {
                lib.push_str(&unit_header_pub(&u.file, &sha, &what, &dir_rel));
            } else {
                lib.push_str(&unit_header_plain(&u.file, &sha, &what, &dir_rel));
            }
            lib.push_str("\n");
            // preludes and enums are crate-level: emit them once, with the
            // first unit of the crate
            if is_first {
                match u.kind {
                    UnitKind::Row => {
                        lib.push_str(PRELUDE_V1);
                        lib.push_str("\n");
                    }
                    UnitKind::Byte => {
                        lib.push_str(PRELUDE_V1);
                        lib.push_str("\n");
                        lib.push_str(PRELUDE_V2);
                        lib.push_str("\n");
                    }
                    UnitKind::Operator => {
                        lib.push_str(PRELUDE_V1);
                        lib.push_str("\n");
                        lib.push_str(PRELUDE_V2);
                        lib.push_str("\n");
                        lib.push_str(&enums_to_rust(&crate_enums));
                    }
                    UnitKind::Token => {
                        lib.push_str(PRELUDE_V1);
                        lib.push_str("\n");
                        lib.push_str(PRELUDE_V2);
                        lib.push_str("\n");
                        lib.push_str(&enums_to_rust(&crate_enums));
                    }
                }
            }
            for d in &u.definitions {
                if PINNED_SKIP.contains(&d.name.as_str()) {
                    continue; // pinned-mapped: nothing is emitted
                }
                if d.fuel_fixpoint.is_some() {
                    lib.push_str(&fixpoint_to_rust(d, &crate_enums));
                } else {
                    lib.push_str(&def_to_rust(d, &crate_enums));
                }
                lib.push_str("\n\n");
            }
        }

        std::fs::write(dir.join("src").join("lib.rs"), &lib).expect("write lib.rs");

        let cargo = format!(
            "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2021\"\ndescription = \"Mechanically extracted Rust of the pinned foundation proofs (generated by planck-extractor; DO NOT EDIT).\"\n\n[lib]\npath = \"src/lib.rs\"\n",
            crate_name.replace('_', "-")
        );
        std::fs::write(dir.join("Cargo.toml"), &cargo).expect("write Cargo.toml");

        // DIF test per crate kind
        let test = match group[0].kind {
            UnitKind::Row => {
                let u0 = group[0];
                let (ty_name, width) = u0.row_type.clone().expect("row type alias");
                dif_test_source(
                    &u0.file,
                    &sha_of(root, &u0.file),
                    &ty_name,
                    width,
                    &crate::gt::tabulated_functions(u0),
                )
            }
            UnitKind::Byte => dif_test_source_charclass(root, group),
            UnitKind::Operator => dif_test_source_operator(root, group),
            UnitKind::Token => dif_test_source_token(root, group),
        };
        std::fs::write(dir.join("tests").join("dif_test.rs"), &test).expect("write dif test");
    }
}

pub(crate) fn sha_of(root: &Path, rel: &str) -> String {
    let bytes = std::fs::read(root.join(rel)).expect("read source for sha");
    sha256_hex(&bytes)
}
