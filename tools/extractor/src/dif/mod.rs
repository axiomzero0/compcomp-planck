// CEP:FILE: tools/extractor/src/dif/mod.rs
// CEP:WHAT: Module facade of the DIF driver (CEP&CC 62 atomic file topology): one concern per submodule — artifact, check (the hand-edit ban), runio, dump, run — re-exported under the stable dif:: public API.
// CEP:WHY: main.rs keeps dif::run / dif::check_exit / dif::check; the split changes no behavior.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: cargo test; extractor check OK; extractor dif PASS.
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none

//! Module facade of the DIF driver (CEP&CC 62 atomic file topology): one
//! concern per submodule, re-exported under the stable dif:: public API.

mod artifact;
mod check;
mod dump;
mod run;
mod runio;

pub use artifact::{ArtifactKind, ARTIFACT_DIR};
pub use check::{check, check_exit, generated_files, parse_all_units};
pub use run::run;

pub(crate) use artifact::sha256_hex;
