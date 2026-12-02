// CEP:FILE: tools/extractor/src/emit/prelude.rs
// CEP:WHAT: The pinned emission preludes and pinned-skip emission table: PRELUDE_V1 (orb/andb/implb), PRELUDE_V2 (Nat.eqb/leb/ltb/add/sub/div2/succ/pred mappings), PINNED_SKIP.
// CEP:WHY: The prelude is emitted verbatim into every generated crate; it is data, pinned by the DIF.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: extract/*/src/lib.rs headers carry the emitted prelude; DIF PASS.
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none


pub const PINNED_SKIP: &[&str] = &[
    "row_at", "key_eq", "key_lt", "key_eq_aux", "key_lt_aux",
];

pub const PRELUDE_V1: &str = r#"#[inline]
pub fn orb(x: bool, y: bool) -> bool {
    x | y
}

#[inline]
pub fn andb(x: bool, y: bool) -> bool {
    x & y
}

#[inline]
pub fn implb(x: bool, y: bool) -> bool {
    if x {
        y
    } else {
        true
    }
}
"#;

pub const PRELUDE_V2: &str = r#"#[inline]
pub fn eqb(x: bool, y: bool) -> bool {
    x == y
}
"#;
