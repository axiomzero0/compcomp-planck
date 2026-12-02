// CEP:FILE: tools/extractor/src/parse/accept.rs
// CEP:WHAT: The pinned accept/skip tables of the extraction subset: banned vernaculars (BANNED), the pinned-skip set of proof-side bodies with pinned extraction mappings at call sites (PINNED_SKIP, incl. the DR-8.9 v3.6 amendment), and the Require/Import accept lists.
// CEP:WHY: The accept-list is the pinned contract between proof layer and extraction layer; it is data, not logic, and changes only by a recorded amendment.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: tools/extractor fixture tests {valid,invalid}; the foundation units parse under exactly these tables.
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none



pub(crate) const BANNED: &[&str] = &[
    "Admitted", "admit", "Axiom", "Parameter", "Hypothesis", "Conjecture", "Variable",
    "Variables", "Program", "CoFixpoint", "Notation", "Declare", "Ltac", "CoInductive",
    "Definition_nonexistent_marker",
];

// v2.8/v2.14: pinned-skip names — proof-side bodies whose Rust behavior comes
// from the pinned extraction mappings (key_eq/key_lt -> core str ==/<, row_at
// -> const-array indexing). Their bodies are kernel-checked by coqc but are
// never emitted and never free-identifier-checked.
pub(crate) const PINNED_SKIP: &[&str] = &[
    "row_at", "key_eq", "key_lt", "key_eq_aux", "key_lt_aux",
    // v3.6 (DR-8.9): the token-lane SPEC-side reference characterizations
    // (kernel-checked, never emitted, never identifier-checked)
    "ref_fold_spec", "plain_fold", "n2v",
    "raw_status_truth", "raw_value_truth",
    "xhh_status_truth", "xhh_value_truth",
    "u_status_truth", "u_value_truth",
    "ident_truth", "digit_truth", "dv_of",
    // the fold wiring judge: SPEC-side helper whose Rust behavior is the
    // proven wiring chain (fold_judge_holds), used by the generated harness
    // and the kernel oracle, never shipped
    "fold_judge", "forallb",
    // the pinned v3.8 domain enumerations: the gt.rs generator emits the
    // SAME enumerations into the kernel oracle and the harness (v3.7's
    // one-generator rule); the unit's own copies stay kernel-checked but
    // are never emitted into lib.rs
    "DIGIT_ALPHABET", "FOLD_ALPHA", "fold_len1", "fold_len2", "fold_len3",
    "IDENT_ALPHA", "ident_len1", "ident_len2", "ident_len3",
    "ident_single_bytes", "ident_curated", "HEXCHARS", "dec_digits_le",
    // the binary-N mirror apparatus: proof-side only (the full-scale DIF
    // evaluates through it in the GENERATED oracle, never in lib.rs)
    "fold_specN", "U128_MAX_N", "U128_MAX",
    "dec_digits_of", "decimal_digit_char",
    // the pinned v3.7 result-encoding basis: emitted mechanically by the
    // generator into the kernel oracle and the DIF harness, never into lib.rs
    "res_status", "res_value",
];

pub(crate) const REQUIRE_ACCEPT: &[&str] = &[
    "Require Import Bool",
    "Require Import Arith",
    "Require Import List",
    "Require Import Lia",
    "Require Import PeanoNat",
    "Require Import BinNat",
    "Require Import Effect.RowAlgebra",
    "Require Import Effect.OperatorEnums",
    "Require Import Effect.OperatorTableData",
    "Require Import Effect.CharClass",
];

pub(crate) const IMPORT_ACCEPT: &[&str] = &["Import ListNotations", "Import PinnedEnums"];
