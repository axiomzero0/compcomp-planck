// CEP:FILE: tools/extractor/src/emit/mod.rs
// CEP:WHAT: Module facade of Rust emission (CEP&CC 62 atomic file topology): one concern per submodule — term, defs, prelude, header, units, and the four per-lane DIF harness generators — re-exported under the stable emit:: public API; carries the shared v3 emission gate.
// CEP:WHY: Consumers keep the emit:: paths; the atomic split changes no emitted byte.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: cargo test; extractor check (byte-identical regeneration); extractor dif (PASS).
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none

//! Module facade of Rust emission (CEP&CC 62 atomic file topology): one
//! concern per submodule, re-exported under the stable emit:: public API.

mod defs;
mod harness_charclass;
mod harness_foundation;
mod harness_operator;
mod harness_token;
mod header;
mod prelude;
mod term;
mod units;

pub use defs::{def_to_rust, enums_to_rust, fixpoint_to_rust};
pub use header::{unit_header_plain, unit_header_pub};
pub use prelude::{PINNED_SKIP, PRELUDE_V1, PRELUDE_V2};
pub use term::{term_to_rust, ty_to_rust};
pub use units::{crate_for, emit_all};
pub use harness_charclass::dif_test_source_charclass;
pub use harness_foundation::dif_test_source;
pub use harness_operator::dif_test_source_operator;
pub use harness_token::dif_test_source_token;

use crate::parse::EnumDecl;

// v3 emission gate (DR-8.9): set per unit by emit_all; single-threaded per
// extractor run.
thread_local! {
    static EMIT_V3: std::cell::Cell<bool> = std::cell::Cell::new(false);
}

pub(crate) fn emit_v3() -> bool {
    EMIT_V3.with(|m| m.get())
}

pub(crate) fn set_emit_v3(v: bool) {
    EMIT_V3.with(|m| m.set(v))
}
