// CEP:FILE: tools/extractor/src/parse/exhaust.rs
// CEP:WHAT: Match exhaustiveness validation over closed enums: validate_match_exhaustiveness and the constructor ownership lookup (ctor_owner_of).
// CEP:WHY: An in-exhaustive match over a closed enum would emit a non-total Rust match; totality is enforced at parse time.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: tools/extractor fixture tests (in-exhaustive match fixture); the foundation matches pass.
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none

use super::ast::*;

/// fuel shape (0 / S f patterns) are validated by the fuel-shape validator.
/// v2.5 exhaustiveness: for a match whose patterns are constructors of ONE
/// declared closed enum (mechanically detected via the unit's enum table),
/// the arm set must cover exactly that enum's variant set — no wildcard arm,
/// no missing variant, no duplicate. Data-ctor binding wildcards (Ok _) are
/// patterns of the Ok/Err pair and are checked the same way. Matches on the
pub(crate) fn validate_match_exhaustiveness(
    file: &str,
    enums: &[EnumDecl],
    arms: &[MatchArm],
    def: &str,
) {
    // collect the ctor owners across all patterns
    let mut owners: Vec<&str> = Vec::new();
    let mut covered: Vec<(String, String)> = Vec::new(); // (owner, ctor)
    for arm in arms {
        for p in &arm.patterns {
            match p {
                Pattern::Ctor(c) | Pattern::CtorWild(c) => {
                    if c == "Ok" || c == "Err" {
                        // the pinned data pair: both arms must be present
                        covered.push(("lookup_result_data".to_string(), c.clone()));
                        if !owners.contains(&"lookup_result_data") {
                            owners.push("lookup_result_data");
                        }
                    } else if let Some(owner) = ctor_owner_of(enums, c) {
                        covered.push((owner.to_string(), c.clone()));
                        if !owners.iter().any(|o| o == &owner) {
                            owners.push(owner);
                        }
                    } else {
                        eprintln!(
                            "ERROR {}: definition '{}': match pattern '{}' is not a constructor of any declared closed enum (DR-8.8 v2.5)",
                            file, def, c
                        );
                        std::process::exit(1);
                    }
                }
                Pattern::Zero | Pattern::Succ(_) => {}
                // v3.3: list patterns carry no enum-coverage obligation
                Pattern::Nil | Pattern::ConsBinds(_, _) | Pattern::Wild => {}
            }
        }
    }
    if owners.len() != 1 {
        return; // mixed/absent owners: either the fuel shape (validated elsewhere) or a parse error already reported
    }
    let owner = owners[0];
    let variants: Vec<String> = if owner == "lookup_result_data" {
        vec![String::from("Ok"), String::from("Err")]
    } else {
        enums
            .iter()
            .find(|e| e.name == owner)
            .map(|e| e.variants.clone())
            .unwrap_or_default()
    };
    let mut seen: Vec<&str> = Vec::new();
    for (o, c) in &covered {
        if o != owner {
            continue;
        }
        if seen.contains(&c.as_str()) {
            eprintln!(
                "ERROR {}: definition '{}': match covers constructor '{}' more than once (DR-8.8 v2.5 exhaustive closed matches)",
                file, def, c
            );
            std::process::exit(1);
        }
        seen.push(c);
    }
    if seen.len() != variants.len() {
        eprintln!(
            "ERROR {}: definition '{}': match over '{}' covers {} of {} variants — matches must be exhaustive over the closed domain with no wildcard arm (DR-8.8 v2.5)",
            file,
            def,
            owner,
            seen.len(),
            variants.len()
        );
        std::process::exit(1);
    }
}

pub(crate) fn ctor_owner_of<'a>(enums: &'a [EnumDecl], ctor: &str) -> Option<&'a str> {
    for e in enums {
        if e.variants.iter().any(|v| v == ctor) {
            return Some(&e.name);
        }
        if let Some(pairs) = &e.data_kind {
            if pairs.iter().any(|(c, _)| c == ctor) {
                return Some(&e.name);
            }
        }
    }
    None
}
