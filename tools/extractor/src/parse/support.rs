// CEP:FILE: tools/extractor/src/parse/support.rs
use super::lex::Tok;
// CEP:WHAT: Parser failure primitives: expect, fail, fail_usize, and PResult — every subset violation aborts loudly with file/line context; the parser never guesses.
// CEP:WHY: The never-guess discipline lives here: one failure path, one message format, no silent defaults (CEP-DR-01 §8 DR-8.1).
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: all parse failures across the parser route through these primitives; fixture tests enumerate the rejections (EXH).
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none

pub(crate) fn expect(file: &str, s: &[(Tok, usize)], i: usize, t: Tok, what: &str) {
    match s.get(i) {
        Some((got, _)) if *got == t => {}
        _ => fail(file, s, i, &format!("expected {} ({:?})", what, t)),
    }
}

pub(crate) fn fail(file: &str, s: &[(Tok, usize)], i: usize, msg: &str) -> ! {
    let line = s.get(i).map(|t| t.1).unwrap_or(0);
    eprintln!("ERROR {}:{}: {} (in Definition sentence)", file, line, msg);
    std::process::exit(1);
}

/// Parse a type. Pinned: `bool`, `nat` (v2.1), identifiers, `(list nat)` /
/// `(list key)` (v2.6), and right-nested tuples `(T1 * (T2 * ...))`. A paren
/// group with 2+ top-level `*` (flat tuple, Coq's left-associated default) is
/// REJECTED — the kernel-check finding that motivated explicit right-nesting
/// is pinned here forever.
pub(crate) type PResult<T> = Result<T, String>;

pub(crate) fn fail_usize(file: &str, s: &[(Tok, usize)], i: usize, msg: &str) -> ! {
    let line = s.get(i).map(|t| t.1).unwrap_or(0);
    eprintln!("ERROR {}:{}: {}", file, line, msg);
    std::process::exit(1);
}
