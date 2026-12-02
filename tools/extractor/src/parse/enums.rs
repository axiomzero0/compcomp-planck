// CEP:FILE: tools/extractor/src/parse/enums.rs
// CEP:WHAT: Closed enum declaration parsing and kind gating: collect_enums(_pub), parse_enum (bare vs argument-carrying constructor sets, the pinned Ok/Err Result pair), validate_enums_kind (v2 keeps exactly-Ok/Err shape; v3 accepts mixed data constructors).
// CEP:WHY: Closed enums are the pinned v2 extension record (DR-8.8); their parse must enforce the pinned constructor shapes.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: tools/extractor fixture tests; the foundation units' enums parse and DIF-qualify.
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none

use super::lex::{Lexer, Tok};
use super::ast::*;
use super::support::*;

/// and top-level Ok/Err data enums, in declaration order.
/// v2.4: collect closed inductive enumerations from Module PinnedEnums blocks
pub fn collect_enums_pub(lex: &Lexer) -> Vec<EnumDecl> {
    collect_enums("", lex)
}

pub(crate) fn collect_enums(file: &str, lex: &Lexer) -> Vec<EnumDecl> {
    let mut enums = Vec::new();
    let mut depth_paren = 0usize;
    let mut sentences: Vec<Vec<(Tok, usize)>> = Vec::new();
    let mut cur: Vec<(Tok, usize)> = Vec::new();
    for t in &lex.toks {
        match t.0 {
            Tok::LParen => depth_paren += 1,
            Tok::RParen => depth_paren -= 1,
            Tok::Dot if depth_paren == 0 => {
                cur.push(t.clone());
                sentences.push(std::mem::take(&mut cur));
                continue;
            }
            _ => {}
        }
        cur.push(t.clone());
    }
    for s in &sentences {
        if s.is_empty() {
            continue;
        }
        if let Tok::Ident(w) = &s[0].0 {
            if w == "Inductive" {
                enums.push(parse_enum(file, s));
            }
        }
    }
    enums
}

pub(crate) fn parse_enum(file: &str, s: &[(Tok, usize)]) -> EnumDecl {
    // Inductive <name> : Type := | C1 | C2 ... .
    // or: Inductive <name> : Type := | Ok : T -> <name> | Err : U -> <name> .
    // v3.2 (DR-8.9): data constructors may carry ANY ordered argument-type
    // list (C : T1 -> T2 -> <name>) and an enum may mix bare and data
    // constructors (lit_error's EmptyDigits alongside InvalidDigit : ...);
    // the v2 strictness (bare/data exclusivity, exactly the Ok/Err pair) is
    // re-enforced per unit kind in validate_enums_kind below.
    let name = match s.get(1).map(|t| &t.0) {
        Some(Tok::Ident(w)) => w.clone(),
        _ => fail(file, s, 1, "expected enum name"),
    };
    let mut i = 2usize;
    // ": Type :="
    expect(file, s, i, Tok::Colon, "':' after enum name");
    i += 1;
    match s.get(i).map(|t| &t.0) {
        Some(Tok::Ident(w)) if w == "Type" => i += 1,
        _ => fail(file, s, i, "expected Type in the pinned closed-enum shape"),
    }
    expect(file, s, i, Tok::ColonEq, "':=' after the enum sort");
    i += 1;

    let mut variants: Vec<String> = Vec::new();
    let mut data: Vec<(String, Vec<String>)> = Vec::new();
    let mut saw_bare = false;
    let mut saw_data = false;
    while i < s.len() {
        // optional leading Bar per constructor
        if matches!(s.get(i).map(|t| &t.0), Some(Tok::Bar)) {
            i += 1;
        }
        let cname = match s.get(i).map(|t| &t.0) {
            Some(Tok::Ident(w)) => w.clone(),
            _ => break,
        };
        i += 1;
        if matches!(s.get(i).map(|t| &t.0), Some(Tok::Colon)) {
            // data constructor: C : T1 -> T2 -> ... -> <name>
            saw_data = true;
            i += 1;
            let mut args: Vec<String> = Vec::new();
            loop {
                let arg = match s.get(i).map(|t| &t.0) {
                    Some(Tok::Ident(w)) => w.clone(),
                    _ => fail(file, s, i, "expected an argument type or the return enum of a data constructor"),
                };
                i += 1;
                if matches!(s.get(i).map(|t| &t.0), Some(Tok::Arrow)) {
                    // another argument follows
                    args.push(arg);
                    i += 1;
                    continue;
                }
                // no arrow: this ident IS the return type — must be the enum
                if arg != name {
                    fail(file, s, i - 1, "a data constructor must return its own enum (no recursion, DR-8.8 v2.4)");
                }
                break;
            }
            data.push((cname, args));
        } else {
            saw_bare = true;
            variants.push(cname);
        }
        if matches!(s.get(i).map(|t| &t.0), Some(Tok::Dot)) {
            break;
        }
    }
    if variants.is_empty() && data.is_empty() {
        fail(file, s, i, "empty enum");
    }
    EnumDecl {
        name,
        variants,
        data_kind: if saw_data { Some(data) } else { None },
    }
}

/// Kind-gated enum shape validation: the v2 foundation units keep the pinned
/// v2.4/v2.14 shapes (bare-only enums; the exactly-Ok/Err data pair); the v3
/// token unit accepts the generalized v3.2 shapes.
pub(crate) fn validate_enums_kind(file: &str, kind: &UnitKind, enums: &[EnumDecl]) {
    if matches!(kind, UnitKind::Token) {
        // v3.2: every argument type must be a pinned alias, a declared enum,
        // or a prelude type (byte/value/scalar/index/enums) — enforced by the
        // free-identifier rule; nothing further to reject here.
        return;
    }
    for e in enums {
        if let Some(data) = &e.data_kind {
            if !e.variants.is_empty() {
                eprintln!(
                    "ERROR {}: enum '{}' mixes bare and data constructors — outside the pinned subset (DR-8.8 v2.4)",
                    file, e.name
                );
                std::process::exit(1);
            }
            if data.len() != 2 {
                eprintln!(
                    "ERROR {}: data enum '{}' must have exactly the pinned Ok/Err pair shape (DR-8.8 v2.14)",
                    file, e.name
                );
                std::process::exit(1);
            }
            let names: Vec<&str> = data.iter().map(|(c, _)| c.as_str()).collect();
            if names != ["Ok", "Err"] {
                eprintln!(
                    "ERROR {}: data enum '{}' constructors must be exactly Ok/Err (DR-8.8 v2.14)",
                    file, e.name
                );
                std::process::exit(1);
            }
            for (_, args) in data {
                if args.len() != 1 {
                    eprintln!(
                        "ERROR {}: data enum '{}' constructor argument count outside the pinned one-argument v2.14 shape",
                        file, e.name
                    );
                    std::process::exit(1);
                }
            }
        }
    }
}
