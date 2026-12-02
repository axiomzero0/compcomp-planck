// CEP:FILE: tools/extractor/src/parse/defs.rs
// CEP:WHAT: Definition and fuel-Fixpoint parsing: reparse_with_lemma_skip (structural Prop erasure of Lemma..Qed blocks), parse_definition, parse_fixpoint with the pinned fuel shape validation (validate_fuel_shape, DR-8.9 v3.4), recursive-call counting and argument checks.
// CEP:WHY: Recursion outside the pinned fuel shape must be a hard reject; the fuel discipline is the termination contract of the extracted code.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: tools/extractor fixture tests (fuel-shape violations); the foundation fixpoints parse and DIF-qualify.
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none

use super::lex::{Lexer, Tok};
use super::ast::*;
use super::accept::*;
use super::support::*;
use super::terms::{parse_term, parse_ty};
use super::unit::v3_mode;

/// Re-walk sentences, skipping Lemma..Qed blocks by state machine.
pub(crate) fn reparse_with_lemma_skip(file: &str, lex: &Lexer) -> Vec<Definition> {
    // Reuse the sentence splitting from parse_unit by re-doing it here with
    // block awareness.
    let mut sentences: Vec<Vec<(Tok, usize)>> = Vec::new();
    let mut cur: Vec<(Tok, usize)> = Vec::new();
    let mut depth = 0usize;
    for t in &lex.toks {
        match t.0 {
            Tok::LParen => depth += 1,
            Tok::RParen => depth -= 1,
            Tok::Dot if depth == 0 => {
                cur.push(t.clone());
                sentences.push(std::mem::take(&mut cur));
                continue;
            }
            _ => {}
        }
        cur.push(t.clone());
    }
    let mut defs = Vec::new();
    let mut in_lemma = false;
    for s in &sentences {
        if s.is_empty() {
            continue;
        }
        if let Tok::Ident(w) = &s[0].0 {
            match w.as_str() {
                "Lemma" | "Theorem" | "Remark" | "Fact" | "Corollary" | "Proposition" => {
                    in_lemma = true;
                    continue;
                }
                "Qed" | "Abort" => {
                    in_lemma = false;
                    continue;
                }
                "Proof" => continue,
                "Require" => {
                    // pinned accept-list (v1: Bool; v2: Arith/List/Lia/PeanoNat +
                    // the Effect foundation units)
                    let words: Vec<&str> = s
                        .iter()
                        .filter_map(|t| match &t.0 {
                            Tok::Ident(x) => Some(x.as_str()),
                            _ => None,
                        })
                        .collect();
                    let joined = words.join(" ");
                    let trimmed = joined.trim_end_matches("").to_string();
                    let base = trimmed
                        .strip_suffix("").unwrap_or(&trimmed)
                        .to_string();
                    // the sentence ends with a Dot token; the word list has no
                    // trailing dot — match the accept list directly
                    if REQUIRE_ACCEPT.contains(&base.as_str())
                        || REQUIRE_ACCEPT.iter().any(|a| base == *a)
                    {
                        continue;
                    }
                    eprintln!(
                        "ERROR {}: Require of '{}' is outside the pinned accept-list (DR-8.8)",
                        file, joined
                    );
                    std::process::exit(1);
                }
                "Import" => {
                    let words: Vec<&str> = s
                        .iter()
                        .filter_map(|t| match &t.0 {
                            Tok::Ident(x) => Some(x.as_str()),
                            _ => None,
                        })
                        .collect();
                    let joined = words.join(" ");
                    if IMPORT_ACCEPT.contains(&joined.as_str()) {
                        continue;
                    }
                    eprintln!(
                        "ERROR {}: Import of '{}' is outside the pinned accept-list (DR-8.8)",
                        file, joined
                    );
                    std::process::exit(1);
                }
                "Unset" => {
                    // pinned: Unset Automatic Proposition Inductives.
                    let words: Vec<&str> = s
                        .iter()
                        .filter_map(|t| match &t.0 {
                            Tok::Ident(x) => Some(x.as_str()),
                            _ => None,
                        })
                        .collect();
                    if words == ["Unset", "Automatic", "Proposition", "Inductives"] {
                        continue;
                    }
                    eprintln!(
                        "ERROR {}: only 'Unset Automatic Proposition Inductives' is pinned",
                        file
                    );
                    std::process::exit(1);
                }
                "Module" => {
                    // pinned name-hygiene wrapper (v2.12): Module PinnedEnums.
                    let words: Vec<&str> = s
                        .iter()
                        .filter_map(|t| match &t.0 {
                            Tok::Ident(x) => Some(x.as_str()),
                            _ => None,
                        })
                        .collect();
                    if words == ["Module", "PinnedEnums"] {
                        continue;
                    }
                    eprintln!(
                        "ERROR {}: only the PinnedEnums module wrapper is pinned (DR-8.8 v2.12)",
                        file
                    );
                    std::process::exit(1);
                }
                "End" => {
                    let words: Vec<&str> = s
                        .iter()
                        .filter_map(|t| match &t.0 {
                            Tok::Ident(x) => Some(x.as_str()),
                            _ => None,
                        })
                        .collect();
                    if words == ["End", "PinnedEnums"] {
                        continue;
                    }
                    eprintln!(
                        "ERROR {}: only 'End PinnedEnums' is pinned (DR-8.8 v2.12)",
                        file
                    );
                    std::process::exit(1);
                }
                "Inductive" => {
                    // v2.4 closed enums: collected structurally by
                    // collect_enums; the reparse walker skips the sentence.
                    if in_lemma {
                        eprintln!("ERROR {}: Inductive inside a Lemma block", file);
                        std::process::exit(1);
                    }
                    continue;
                }
                "Definition" => {
                    if in_lemma {
                        eprintln!("ERROR {}: Definition inside a Lemma block", file);
                        std::process::exit(1);
                    }
                    defs.push(parse_definition(file, s));
                    continue;
                }
                "Fixpoint" => {
                    if in_lemma {
                        eprintln!("ERROR {}: Fixpoint inside a Lemma block", file);
                        std::process::exit(1);
                    }
                    defs.push(parse_fixpoint(file, s));
                    continue;
                }
                _ => {
                    if !in_lemma {
                        eprintln!(
                            "ERROR {}: top-level '{}' is outside the pinned extraction subset",
                            file, w
                        );
                        std::process::exit(1);
                    }
                    continue; // tactic sentences inside Lemma..Qed are erased
                }
            }
        }
        if !in_lemma {
            eprintln!("ERROR {}: unexpected top-level token", file);
            std::process::exit(1);
        }
    }
    defs
}

pub(crate) fn parse_definition(file: &str, s: &[(Tok, usize)]) -> Definition {
    // Definition <name> [<binders>] [: <ty>] := <term> .
    let mut i = 1usize;
    let name = match s.get(i).map(|t| &t.0) {
        Some(Tok::Ident(w)) => w.clone(),
        _ => fail(file, s, i, "expected definition name"),
    };
    i += 1;
    let mut binders = Vec::new();
    loop {
        match s.get(i).map(|t| &t.0) {
            Some(Tok::LParen) => {
                // binder group: ( ident+ : ty )
                i += 1;
                let mut names = Vec::new();
                loop {
                    match s.get(i).map(|t| &t.0) {
                        Some(Tok::Ident(w)) => {
                            names.push(w.clone());
                            i += 1;
                        }
                        _ => break,
                    }
                }
                if names.is_empty() {
                    fail(file, s, i, "empty binder group");
                }
                expect(file, s, i, Tok::Colon, "':' in binder group");
                i += 1;
                let (ty, ni) = parse_ty(file, s, i)
                    .unwrap_or_else(|e| fail(file, s, i, &e));
                i = ni;
                expect(file, s, i, Tok::RParen, "')' closing binder group");
                i += 1;
                for n in names {
                    binders.push((n, ty.clone()));
                }
            }
            _ => break,
        }
    }
    let ret;
    if let Some(Tok::Colon) = s.get(i).map(|t| &t.0) {
        i += 1;
        let (ty, ni) = parse_ty(file, s, i)
            .unwrap_or_else(|e| fail(file, s, i, &e));
        ret = ty;
        i = ni;
    } else {
        fail(file, s, i, "missing explicit result type (pinned subset requires 'Definition name : ty := ...')");
    }
    expect(file, s, i, Tok::ColonEq, "':=' after result type");
    i += 1;
    if ret == Ty::Named(String::from("Type")) {
        // Type alias: parse the body as a TYPE, not a term.
        let (ty, ni) = parse_ty(file, s, i)
            .unwrap_or_else(|e| fail(file, s, i, &e));
        i = ni;
        expect(file, s, i, Tok::Dot, "'.' ending the type alias");
        return Definition {
            name,
            binders: Vec::new(),
            ret,
            body: Term::Ident(String::from("<type-alias>")),
            ty_alias: Some(ty),
            fuel_fixpoint: None,
        };
    }
    if PINNED_SKIP.contains(&name.as_str()) {
        // v2.8/v2.14: proof-side body, pinned extraction mapping at call sites;
        // skip the body tokens to the sentence end without parsing.
        return Definition {
            name,
            binders,
            ret,
            body: Term::Ident(String::from("<pinned-mapped>")),
            ty_alias: None,
            fuel_fixpoint: None,
        };
    }
    let (body, ni) = parse_term(file, s, i);
    i = ni;
    expect(file, s, i, Tok::Dot, "'.' ending the definition");
    let _ = s.last();
    Definition {
        name,
        binders,
        ret,
        body,
        ty_alias: None,
        fuel_fixpoint: None,
    }
}

pub(crate) fn parse_fixpoint(file: &str, s: &[(Tok, usize)]) -> Definition {
    // v2.7 pinned fuel shape:
    // Fixpoint <name> (fuel : nat) (args...) : T := match fuel with
    //   | 0 => <default> | S f => <body whose recursive calls decrease the
    //   fuel to f; at most 2 call sites, one per branch (the amended rule)>. end.
    let mut i = 1usize;
    let name = match s.get(i).map(|t| &t.0) {
        Some(Tok::Ident(w)) => w.clone(),
        _ => fail(file, s, i, "expected fixpoint name"),
    };
    i += 1;
    if PINNED_SKIP.contains(&name.as_str()) {
        // key_eq_aux / key_lt_aux: proof-side, pinned mappings.
        return Definition {
            name,
            binders: Vec::new(),
            ret: Ty::Bool,
            body: Term::Ident(String::from("<pinned-mapped>")),
            ty_alias: None,
            fuel_fixpoint: None,
        };
    }
    let mut binders = Vec::new();
    loop {
        match s.get(i).map(|t| &t.0) {
            Some(Tok::LParen) => {
                i += 1;
                let mut names = Vec::new();
                loop {
                    match s.get(i).map(|t| &t.0) {
                        Some(Tok::Ident(w)) => {
                            names.push(w.clone());
                            i += 1;
                        }
                        _ => break,
                    }
                }
                if names.is_empty() {
                    fail(file, s, i, "expected binder name");
                }
                expect(file, s, i, Tok::Colon, "':' in binder");
                i += 1;
                let (ty, ni) = parse_ty(file, s, i)
                    .unwrap_or_else(|e| fail(file, s, i, &e));
                i = ni;
                expect(file, s, i, Tok::RParen, "')' closing binder");
                i += 1;
                for n in names {
                    binders.push((n, ty.clone()));
                }
            }
            _ => break,
        }
    }
    if binders.is_empty() {
        fail(file, s, i, "a fuel Fixpoint needs a (fuel : nat) first binder (DR-8.8 v2.7)");
    }
    let fuel_name = binders[0].0.clone();
    // v2.7: (fuel : nat); v3.1 (DR-8.9): the pinned nat aliases (index/value/
    // scalar/byte) are nat-equivalent type synonyms
    let fuel_ty_ok = matches!(binders[0].1, Ty::Nat)
        || (v3_mode() && matches!(&binders[0].1, Ty::Named(n) if matches!(n.as_str(), "index" | "value" | "scalar" | "byte")));
    if !fuel_ty_ok {
        fail(file, s, i, "the first Fixpoint binder must be (fuel : nat) (DR-8.8 v2.7)");
    }
    expect(file, s, i, Tok::Colon, "':' before the fixpoint result type");
    i += 1;
    let (ret, ni) = parse_ty(file, s, i)
        .unwrap_or_else(|e| fail(file, s, i, &e));
    i = ni;
    expect(file, s, i, Tok::ColonEq, "':=' after the fixpoint result type");
    i += 1;
    let (body, ni) = parse_term(file, s, i);
    i = ni;
    expect(file, s, i, Tok::Dot, "'.' ending the fixpoint");
    // validate the pinned fuel shape
    validate_fuel_shape(file, s, name.clone(), &fuel_name, &body);
    Definition {
        name,
        binders,
        ret,
        body,
        ty_alias: None,
        fuel_fixpoint: Some(fuel_name),
    }
}

pub(crate) fn validate_fuel_shape(file: &str, _s: &[(Tok, usize)], name: String, fuel: &str, body: &Term) {
    match body {
        Term::Match(scrut, arms) => {
            if **scrut != Term::Ident(fuel.to_string()) {
                eprintln!(
                    "ERROR {}: the fuel Fixpoint '{}' must match on the fuel binder '{}' (DR-8.8 v2.7)",
                    file, name, fuel
                );
                std::process::exit(1);
            }
            if arms.len() != 2 {
                eprintln!(
                    "ERROR {}: the fuel Fixpoint '{}' must have exactly the two arms 0 / S f (DR-8.8 v2.7)",
                    file, name
                );
                std::process::exit(1);
            }
            // arm 1: pattern 0 (the pinned total default), arm 2: S f
            let p0 = &arms[0].patterns;
            if p0.len() != 1 || p0[0] != Pattern::Zero {
                eprintln!(
                    "ERROR {}: the fuel Fixpoint '{}' first arm must be the 0 pattern (DR-8.8 v2.7)",
                    file, name
                );
                std::process::exit(1);
            }
            let p1 = &arms[1].patterns;
            if p1.len() != 1 {
                eprintln!(
                    "ERROR {}: the fuel Fixpoint '{}' second arm must be a single S pattern (DR-8.8 v2.7)",
                    file, name
                );
                std::process::exit(1);
            }
            let f_name = match &p1[0] {
                Pattern::Succ(f) => f.clone(),
                _ => {
                    eprintln!(
                        "ERROR {}: the fuel Fixpoint '{}' second arm must be S f (DR-8.8 v2.7)",
                        file, name
                    );
                    std::process::exit(1);
                }
            };
            // every recursive call site decreases the fuel to f; the call-site
            // count is bounded by the arm count (pinned: <= 2, DR-8.8 v2.7)
            let count = count_recursive_calls(&arms[1].body, &name);
            if count > 2 {
                eprintln!(
                    "ERROR {}: the fuel Fixpoint '{}' has {} recursive call sites; the pinned bound is 2 (DR-8.8 v2.7)",
                    file, name, count
                );
                std::process::exit(1);
            }
            if count > 0 && !all_recursive_args_are(&arms[1].body, &name, &f_name) {
                eprintln!(
                    "ERROR {}: every recursive call of '{}' must decrease the fuel to '{}' (DR-8.8 v2.7)",
                    file, name, f_name
                );
                std::process::exit(1);
            }
        }
        _ => {
            eprintln!(
                "ERROR {}: the fuel Fixpoint '{}' body must be the pinned match shape (DR-8.8 v2.7)",
                file, name
            );
            std::process::exit(1);
        }
    }
}

pub(crate) fn count_recursive_calls(t: &Term, name: &str) -> usize {
    match t {
        Term::Ident(w) => usize::from(w == name),
        Term::NatLit(_) | Term::BoolLit(_) | Term::NatList(_) => 0,
        Term::App(head, args) => {
            let self_call = usize::from(matches!(&**head, Term::Ident(w) if w == name));
            self_call + args.iter().map(|a| count_recursive_calls(a, name)).sum::<usize>()
        }
        Term::Pair(comps) => comps.iter().map(|c| count_recursive_calls(c, name)).sum(),
        Term::If(a, b, c) => {
            count_recursive_calls(a, name)
                + count_recursive_calls(b, name)
                + count_recursive_calls(c, name)
        }
        Term::Let(_, a, b) => count_recursive_calls(a, name) + count_recursive_calls(b, name),
        Term::Match(scrut, arms) => {
            count_recursive_calls(scrut, name)
                + arms.iter().map(|arm| count_recursive_calls(&arm.body, name)).sum::<usize>()
        }
    }
}

/// Every recursive call's fuel argument must be exactly the S-arm binder.
pub(crate) fn all_recursive_args_are(t: &Term, name: &str, fuel: &str) -> bool {
    match t {
        Term::Ident(_) | Term::NatLit(_) | Term::BoolLit(_) | Term::NatList(_) => true,
        Term::App(head, args) => {
            let head_ok = if matches!(&**head, Term::Ident(w) if w == name) {
                matches!(args.first(), Some(Term::Ident(x)) if x == fuel)
            } else {
                all_recursive_args_are(head, name, fuel)
            };
            head_ok && args.iter().all(|a| all_recursive_args_are(a, name, fuel))
        }
        Term::Pair(comps) => comps.iter().all(|c| all_recursive_args_are(c, name, fuel)),
        Term::If(a, b, c) => {
            all_recursive_args_are(a, name, fuel)
                && all_recursive_args_are(b, name, fuel)
                && all_recursive_args_are(c, name, fuel)
        }
        Term::Let(_, a, b) => {
            all_recursive_args_are(a, name, fuel) && all_recursive_args_are(b, name, fuel)
        }
        Term::Match(scrut, arms) => {
            all_recursive_args_are(scrut, name, fuel)
                && arms.iter().all(|arm| all_recursive_args_are(&arm.body, name, fuel))
        }
    }
}
