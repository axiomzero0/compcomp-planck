// CEP:FILE: tools/extractor/src/emit/header.rs
// CEP:WHAT: CEP provenance header emission: sha256_hex, unit_header_pub/unit_header_plain/unit_header — every emitted artifact carries CEP:PROVENANCE (source .v, sha256, extractor identity, hand-edit ban).
// CEP:WHY: Provenance is the enforcement hook of the hand-edit ban (DR-8.2): the header names the source and forbids edits.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: extract/*/src/lib.rs and */ground_truth/*_table.rs headers; planck-extractor check.
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none


pub(crate) fn sha256_hex(data: &[u8]) -> String {
    crate::dif::sha256_hex(data)
}

pub fn unit_header_pub(source_rel: &str, source_sha: &str, what: &str, extract_dir: &str) -> String {
    unit_header(source_rel, source_sha, what, extract_dir, true)
}

/// A per-unit provenance header; for non-first units in a crate the inner
/// doc comments (//!) become plain comments (//) because they cannot appear
/// after items.
pub fn unit_header_plain(source_rel: &str, source_sha: &str, what: &str, extract_dir: &str) -> String {
    unit_header(source_rel, source_sha, what, extract_dir, false)
}

pub(crate) fn unit_header(source_rel: &str, source_sha: &str, what: &str, extract_dir: &str, inner: bool) -> String {
    let raw = format!(
        r#"//! GENERATED FILE - DO NOT EDIT.
//!
//! Generated mechanically by planck-extractor from {src} (sha256 {sha}).
//! Hand edits are non-conforming: CEP-DR-01 section 4 layer 2 treats
//! extraction output as unverified until qualified, and the standing
//! standard requires every executable artifact to be mechanically
//! extracted. Regenerate with `planck-extractor extract`; drift is
//! detected by `planck-extractor check`.
//!
//! The proofs in {src} are Prop-erased: Lemma..Qed blocks never enter
//! this file (structural erasure in the extractor lexer).
// CEP:FILE: {dir}/src/lib.rs
// CEP:PROVENANCE: source {src} (sha256 {sha}); extractor planck-extractor; generated mechanically — hand edits are non-conforming (CEP-DR-01 §8 DR-8.2), regenerate with `planck-extractor extract`.
// CEP:WHAT: Mechanically extracted Rust of the {src} computational content (pinned Gallina subset v1+v2 per DR-8.8): {what}
// CEP:WHY: CEP-DR-01 DR-1.4 proof-to-Rust extraction; the standing standard bans hand-written compiler code — this file IS the extracted artifact and is never edited by hand.
// CEP:STATUS: complete (generated; qualified by DIF against the Coq kernel over the complete finite domain)
// CEP:FAILURE: Any disagreement with the kernel ground truth fails the DIF test; a hand edit is detected by planck-extractor check (regenerate + diff).
// CEP:ASSUMES: the pinned Gallina subset (DR-8.1/DR-8.8); Rust 2021; the pinned prelude mappings (tools/extractor/src/emit.rs); core str Ord is byte-lexicographic.
// CEP:COST: runtime: O(1)/O(log n) per operation; build-time: cargo.
// CEP:EVIDENCE: source sha256 {sha}; ground truth {dir}/ground_truth/*_table.rs (generated Rust source, kernel vm_compute output, Coq 8.20.1); DIF artifacts under tools/fv/extract/artifacts/.
// CEP:SECURITY: repository-trusted inputs; generated mechanically — hand edits are non-conforming.
// CEP:FV-CLASS: FV-0-equivalent-by-DIF (function-level equivalence over the complete finite domain; the extraction step itself is FV-2 tooling)
// CEP:FV-PROVER: Coq 8.20.1 kernel (oracle for the DIF ground truth)
// CEP:FV-SCRIPT: tools/extractor (extractor dif; cargo test in {dir})
// CEP:FV-SORRY-COUNT: N/A (generated Rust; equivalence discharged by DIF, not admitted)
// CEP:FV-REFINEMENT: function-level (definitional) equivalence with {src} over the complete pinned domain (DR-8.8 v2.9); the proofs stay in rocq/ (Prop erasure is structural).
// CEP:FV-AXIOMS: none
"#,
        src = source_rel,
        sha = source_sha,
        what = what,
        dir = extract_dir
    );
    if inner {
        raw
    } else {
        raw.replace("//!", "//")
    }
}
