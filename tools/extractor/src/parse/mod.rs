// CEP:FILE: tools/extractor/src/parse/mod.rs
// CEP:WHAT: Module facade of the pinned-subset parser (CEP&CC 62 atomic file topology): one concern per submodule — lex, ast, accept, unit, enums, defs, terms, spans, exhaust, support — re-exported under the stable parse:: public API; the facade is the interface unit and carries the parser's regression tests.
// CEP:WHY: Consumers (main, emit, gt, dif) keep the parse:: paths; the atomic split changes no behavior.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: cargo test (parser + fixture tests); extractor check regenerates the extract/ tree byte-identically.
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none

//! Module facade of the pinned-subset parser (CEP&CC 62 atomic file
//! topology): one concern per submodule, re-exported under the stable
//! parse:: public API so consumers are unchanged.

mod accept;
mod ast;
mod defs;
mod enums;
mod exhaust;
mod lex;
mod spans;
mod support;
mod terms;
mod unit;

pub use ast::{
    Definition, EnumDecl, ListElem, MatchArm, ParseUnit, Pattern, Term, Ty, UnitKind,
};
pub use enums::collect_enums_pub;
pub use lex::{Lexer, Tok};
pub use terms::{parse_term, parse_ty};
pub use unit::parse_unit;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_parse_alias() {
        let src = "Definition row : Type :=\n  (bool * (bool * bool))%type.\n";
        let lex = Lexer::lex(src).expect("lex");
        for (t, ln) in &lex.toks {
            eprintln!("{:?} @{}", t, ln);
        }
        let u = parse_unit("test.v", src);
        eprintln!("unit: {:#?}", u);
    }

    #[test]
    fn v2_key_literal_parses() {
        let src = "Require Import List.\nDefinition key : Type := (list nat).\nDefinition k : key := [33; 61].\n";
        let u = parse_unit("t.v", src);
        assert_eq!(u.definitions.len(), 2);
    }

    #[test]
    fn qualified_idents_lex_as_one() {
        let toks = Lexer::lex("Definition f (b : byte) : bool := Nat.eqb b 9.")
            .expect("lex")
            .toks
            .into_iter()
            .map(|t| t.0)
            .collect::<Vec<_>>();
        assert!(toks.iter().any(|t| matches!(t, Tok::Ident(w) if w == "Nat.eqb")));
        assert!(toks.iter().any(|t| matches!(t, Tok::NatLit(9))));
    }
}
