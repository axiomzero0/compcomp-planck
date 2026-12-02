// CEP:FILE: tools/extractor/src/parse/unit.rs
// CEP:WHAT: Unit-level parsing and pinned-subset validation: parse_unit (Definitions + closed enums from one .v), the v3 mode gate (DR-8.9), UnitKind detection, the parse-time free-identifier rule (v2.11), term identifier resolution (check_term_idents), and the kind-gated exhaustiveness pre-walk.
// CEP:WHY: The unit is the extraction granularity; acceptance/rejection decisions concentrate here and must reject, never guess.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: Every extractor subcommand loads units through parse_unit; fixture tests enumerate the decisions (EXH).
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none

use super::lex::{Lexer, Tok};
use super::ast::*;
use super::accept::*;
use super::enums::*;
use super::defs::*;
use super::exhaust::*;



pub fn parse_unit(file: &str, src: &str) -> ParseUnit {
    let lex = Lexer::lex(src).unwrap_or_else(|e| {
        eprintln!("ERROR lexing {}: {}", file, e);
        std::process::exit(1);
    });
    // v3 gate pre-scan (DR-8.9): the literal/alias/enum accept-list is enabled
    // BEFORE the definition parse (the kind detection needs the parsed defs,
    // but the lexer/parser gates fire during that parse). The pre-scan and the
    // post-parse detect_kind must agree; a disagreement is a loud error.
    {
        let mut pre_v3 = false;
        let n = lex.toks.len();
        for i in 0..n {
            if let Tok::Ident(w) = &lex.toks[i].0 {
                if matches!(w.as_str(), "value" | "scalar" | "index")
                    && i + 3 < n
                    && lex.toks[i + 1].0 == Tok::Colon
                    && matches!(&lex.toks[i + 2].0, Tok::Ident(x) if x == "Type")
                    && lex.toks[i + 3].0 == Tok::ColonEq
                {
                    pre_v3 = true;
                }
                if w == "Inductive"
                    && i + 1 < n
                    && matches!(&lex.toks[i + 1].0, Tok::Ident(x)
                        if matches!(x.as_str(), "radix" | "ptr_width" | "int_ty" | "lit_error" | "lit_result"))
                {
                    pre_v3 = true;
                }
            }
        }
        V3_MODE.with(|m| m.set(pre_v3));
    }
    // Banned token sweep (before any statement splitting)
    for (tok, line) in &lex.toks {
        if let Tok::Ident(w) = tok {
            if BANNED.contains(&w.as_str()) {
                eprintln!(
                    "ERROR {}:{}: '{}' is outside the pinned extraction subset (banned)",
                    file, line, w
                );
                std::process::exit(1);
            }
        }
    }
    // Split into sentences at top-level Dots (paren depth 0)
    let mut sentences: Vec<Vec<(Tok, usize)>> = Vec::new();
    let mut cur: Vec<(Tok, usize)> = Vec::new();
    let mut depth = 0usize;
    for t in &lex.toks {
        match t.0 {
            Tok::LParen => depth += 1,
            Tok::RParen => {
                if depth == 0 {
                    eprintln!("ERROR {}: unbalanced ')'", file);
                    std::process::exit(1);
                }
                depth -= 1;
            }
            Tok::Dot if depth == 0 => {
                cur.push(t.clone());
                sentences.push(std::mem::take(&mut cur));
                continue;
            }
            _ => {}
        }
        cur.push(t.clone());
    }
    if !cur.is_empty() {
        eprintln!("ERROR {}: trailing tokens after last sentence", file);
        std::process::exit(1);
    }

    let _ = sentences; // sentence walk happens in reparse_with_lemma_skip
    let defs = reparse_with_lemma_skip(file, &lex);
    // find width from the type alias: Definition name : Type := (bool * (bool * ...)).
    let mut row_type = None;
    for d in &defs {
        if let Some(w) = type_alias_width(&d) {
            row_type = Some((d.name.clone(), w));
        }
    }
    // v2.4 closed enums in declaration order
    let enums = collect_enums(file, &lex);
    let kind = detect_kind(&row_type, &defs, &enums);
    // v3 gate (DR-8.9): the token unit enables the subset-v3 accept-list
    V3_MODE.with(|m| m.set(matches!(kind, UnitKind::Token)));
    validate_enums_kind(file, &kind, &enums);
    let mut unit = ParseUnit {
        file: file.to_string(),
        definitions: defs,
        row_type,
        enums,
        kind: UnitKind::Row,
    };
    unit.kind = kind;
    // v2.11: parse-time free-identifier check (Definition/Fixpoint bodies and
    // match arms; lemma blocks are erased before this point) + v2.5
    // exhaustiveness over the crate-visible enum table (this unit's enums
    // plus the pinned cross-unit constructors)
    let enums_known = crate_enums_for_check(&unit);
    free_identifier_check(file, &unit, &enums_known);
    unit
}

// v3 subset gate (DR-8.9): set per parse_unit invocation; single-threaded
// per extractor run, so a plain Cell is the deterministic mechanism.
thread_local! {
    static V3_MODE: std::cell::Cell<bool> = std::cell::Cell::new(false);
}

pub(crate) fn v3_mode() -> bool {
    V3_MODE.with(|m| m.get())
}

pub(crate) fn detect_kind(row_type: &Option<(String, usize)>, defs: &[Definition], enums: &[EnumDecl]) -> UnitKind {
    if row_type.is_some() {
        return UnitKind::Row;
    }
    // v3 (DR-8.9): the token unit pins the value/scalar/index aliases and the
    // closed token enums (radix/ptr_width/int_ty/lit_error/lit_result)
    let has_token_alias = defs.iter().any(|d| {
        matches!(&d.ty_alias, Some(Ty::Nat))
            && (d.name == "value" || d.name == "scalar" || d.name == "index")
    });
    let has_token_enum = enums.iter().any(|e| {
        e.name == "radix" || e.name == "lit_error" || e.name == "lit_result"
            || e.name == "ptr_width" || e.name == "int_ty"
    });
    if has_token_alias || has_token_enum {
        return UnitKind::Token;
    }
    let has_byte_binder = defs.iter().any(|d| {
        d.binders.iter().any(|(_, t)| matches!(t, Ty::Named(n) if n == "byte"))
    });
    let has_byte_alias = defs.iter().any(|d| {
        matches!(&d.ty_alias, Some(Ty::Named(n)) if n == "nat") && d.name == "byte"
    });
    if has_byte_binder || has_byte_alias {
        return UnitKind::Byte;
    }
    if !enums.is_empty()
        || defs.iter().any(|d| matches!(&d.ty_alias, Some(Ty::List(_))))
        || defs.iter().any(|d| matches!(&d.ret, Ty::Named(n) if n == "opid" || n == "oprow"))
    {
        return UnitKind::Operator;
    }
    eprintln!("ERROR: cannot detect the unit kind mechanically (no row alias, no byte domain, no closed enums)");
    std::process::exit(1);
}

/// v2.11: every identifier in a Definition/Fixpoint body or match arm must
/// resolve to a binder (including let-bindings and the S-arm binder), a
/// definition of the same unit (forward references allowed), an enum
/// constructor declared in the unit or in a pinned required unit, or a name
/// of the pinned v1/v2 preludes or a pinned-skip mapped name. The walker
/// below also applies the v2.5 closed-match exhaustiveness enforcement.
pub(crate) fn validate_match_exhaustiveness_walk(
    file: &str,
    unit: &ParseUnit,
    t: &Term,
    def: &str,
    enums_known: &[EnumDecl],
) {
    match t {
        Term::Match(_, arms) => {
            validate_match_exhaustiveness(file, enums_known, arms, def);
            for arm in arms {
                validate_match_exhaustiveness_walk(file, unit, &arm.body, def, enums_known);
            }
        }
        Term::If(_, a, b) => {
            validate_match_exhaustiveness_walk(file, unit, a, def, enums_known);
            validate_match_exhaustiveness_walk(file, unit, b, def, enums_known);
        }
        Term::Let(_, a, b) => {
            validate_match_exhaustiveness_walk(file, unit, a, def, enums_known);
            validate_match_exhaustiveness_walk(file, unit, b, def, enums_known);
        }
        Term::App(head, args) => {
            validate_match_exhaustiveness_walk(file, unit, head, def, enums_known);
            for a in args {
                validate_match_exhaustiveness_walk(file, unit, a, def, enums_known);
            }
        }
        Term::Pair(comps) => {
            for c in comps {
                validate_match_exhaustiveness_walk(file, unit, c, def, enums_known);
            }
        }
        _ => {}
    }
}

/// The enum table visible to a unit: its own declarations plus the pinned
/// closed enums of the required Effect.OperatorEnums (declaration order).
pub(crate) fn crate_enums_for_check(unit: &ParseUnit) -> Vec<EnumDecl> {
    let mut enums = unit.enums.clone();
    if unit.definitions.iter().any(|d| {
        matches!(&d.ret, Ty::Named(n) if n == "opid" || n == "oprow" || n == "lookup_result")
    }) || unit
        .definitions
        .iter()
        .any(|d| matches!(&d.ty_alias, Some(Ty::List(_))))
    {
        // the pinned operator enums (the required unit's declarations)
        enums.push(EnumDecl {
            name: String::from("opid"),
            variants: [
                "Assign", "AddAssign", "SubAssign", "MulAssign", "DivAssign", "RemAssign",
                "BitAndAssign", "BitOrAssign", "BitXorAssign", "ShlAssign", "ShrAssign",
                "Range", "RangeInclusive", "RangeFrom", "RangeTo", "RangeFull",
                "LogicalOr", "LogicalAnd", "BitOr", "BitXor", "BitAnd", "Eq", "Ne", "Lt", "Gt",
                "Le", "Ge", "Shl", "Shr", "Add", "Sub", "Mul", "Div", "Rem", "Cast",
                "Neg", "Not", "Deref", "Borrow", "Field", "MethodCall", "Index", "Call", "Try",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
            data_kind: None,
        });
        for (name, variants) in [
            ("assoc", vec!["Left", "Right", "None"]),
            ("arity", vec!["Zero", "One", "Two"]),
            (
                "overflow",
                vec!["Panic", "Wrap", "Unchecked", "NotApplicable"],
            ),
            ("ordering", vec!["Less", "Equal", "Greater"]),
            ("lookup_error", vec!["UnknownToken"]),
        ] {
            enums.push(EnumDecl {
                name: name.to_string(),
                variants: variants.into_iter().map(|v| v.to_string()).collect(),
                data_kind: None,
            });
        }
        enums.push(EnumDecl {
            name: String::from("lookup_result"),
            variants: Vec::new(),
            data_kind: Some(vec![
                (String::from("Ok"), vec![String::from("oprow")]),
                (String::from("Err"), vec![String::from("lookup_error")]),
            ]),
        });
    }
    enums
}

pub(crate) fn free_identifier_check(file: &str, unit: &ParseUnit, enums_known: &[EnumDecl]) {
    let mut known: Vec<String> = Vec::new();
    for d in &unit.definitions {
        known.push(d.name.clone());
    }
    for e in &unit.enums {
        match &e.data_kind {
            None => {
                for v in &e.variants {
                    known.push(v.clone());
                }
            }
            Some(pairs) => {
                for (c, _) in pairs {
                    known.push(c.clone());
                }
            }
        }
    }
    let pinned: &[&str] = &[
        // v1 prelude
        "orb", "andb", "implb", "fst", "snd",
        // v2 mapped names (stdlib + extension prelude)
        "Nat.eqb", "Nat.leb", "Nat.ltb", "Nat.add", "Nat.sub", "Nat.div2",
        "Nat.succ", "Nat.pred", "key_eq", "key_lt", "row_at",
        // v3.5 (DR-8.9): the token-lane arithmetic prelude
        "Nat.mul", "Nat.div",
        // v3.5/v3.1 (DR-8.9): pinned-skip call-site mappings (n2v e ->
        // (<e> as u128)) and the pinned constant mapping (U128_MAX -> the
        // 2^128-1 literal)
        "n2v", "U128_MAX",
        // type names usable in bodies
        "bool", "nat", "byte", "key", "oprow", "opid", "assoc", "arity",
        "overflow", "ordering", "lookup_error", "lookup_result",
        // v3.1 (DR-8.9): the pinned token aliases and enum type names
        "value", "scalar", "index", "radix", "ptr_width", "int_ty",
        "lit_error", "lit_result", "N",
        // row/sorted table names come from the unit itself or the required units
        "operator_table_sorted", "all_opids", "delimiter_keys", "true", "false",
        // the pinned row projections of the required Effect.OperatorTableData
        "row_key", "row_opid", "row_precedence", "row_assoc", "row_arity",
        "row_overloadable", "row_overflow", "oprow", "bsearch_aux",
        // the pinned closed-enum constructors of the required Effect.OperatorEnums
        "Assign", "AddAssign", "SubAssign", "MulAssign", "DivAssign", "RemAssign",
        "BitAndAssign", "BitOrAssign", "BitXorAssign", "ShlAssign", "ShrAssign",
        "Range", "RangeInclusive", "RangeFrom", "RangeTo", "RangeFull",
        "LogicalOr", "LogicalAnd", "BitOr", "BitXor", "BitAnd", "Eq", "Ne", "Lt", "Gt",
        "Le", "Ge", "Shl", "Shr", "Add", "Sub", "Mul", "Div", "Rem", "Cast",
        "Neg", "Not", "Deref", "Borrow", "Field", "MethodCall", "Index", "Call", "Try",
        "Left", "Right", "None", "Zero", "One", "Two",
        "Panic", "Wrap", "Unchecked", "NotApplicable", "Less", "Equal", "Greater",
        "UnknownToken", "Ok", "Err", "nil",
    ];
    for w in pinned {
        known.push((*w).to_string());
    }
    for d in &unit.definitions {
        if d.ty_alias.is_some() || PINNED_SKIP.contains(&d.name.as_str()) {
            continue;
        }
        let mut local: Vec<String> = known.clone();
        for (b, _) in &d.binders {
            local.push(b.clone());
        }
        if let Some(fuel) = &d.fuel_fixpoint {
            local.push(fuel.clone());
        }
        // v2.5: closed-enum match exhaustiveness (skipped for fuel fixpoints,
        // whose shape the v2.7 validator owns)
        if d.fuel_fixpoint.is_none() {
            validate_match_exhaustiveness_walk(file, unit, &d.body, &d.name, enums_known);
        }
        check_term_idents(file, unit, &d.body, &local, &d.name, enums_known);
    }
}

pub(crate) fn check_term_idents(
    file: &str,
    unit: &ParseUnit,
    t: &Term,
    known: &[String],
    def: &str,
    enums_known: &[EnumDecl],
) {
    match t {
        Term::Ident(w) => {
            if !known.contains(w) {
                // allow enum constructor references (qualified at emission)
                let is_ctor = enums_known.iter().any(|e| {
                    e.variants.iter().any(|v| v == w)
                        || e.data_kind
                            .as_ref()
                            .map_or(false, |ps| ps.iter().any(|(c, _)| c == w))
                });
                if !is_ctor {
                    eprintln!(
                        "ERROR {}: unresolved identifier '{}' in definition '{}' (DR-8.8 v2.11 parse-time free-identifier rule)",
                        file, w, def
                    );
                    std::process::exit(1);
                }
            }
        }
        Term::NatLit(_) | Term::BoolLit(_) | Term::NatList(_) => {}
        Term::App(head, args) => {
            check_term_idents(file, unit, head, known, def, enums_known);
            for a in args {
                check_term_idents(file, unit, a, known, def, enums_known);
            }
        }
        Term::Pair(comps) => {
            for c in comps {
                check_term_idents(file, unit, c, known, def, enums_known);
            }
        }
        Term::If(a, b, c) => {
            check_term_idents(file, unit, a, known, def, enums_known);
            check_term_idents(file, unit, b, known, def, enums_known);
            check_term_idents(file, unit, c, known, def, enums_known);
        }
        Term::Let(x, a, b) => {
            check_term_idents(file, unit, a, known, def, enums_known);
            // the binding name scopes over the body
            let mut scoped: Vec<String> = known.to_vec();
            scoped.push(x.clone());
            check_term_idents(file, unit, b, &scoped, def, enums_known);
        }
        Term::Match(scrut, arms) => {
            check_term_idents(file, unit, scrut, known, def, enums_known);
            for arm in arms {
                // the S-arm binder scopes over its arm body; v3.3 list-pattern
                // binders scope the same way
                let mut scoped: Vec<String> = known.to_vec();
                for p in &arm.patterns {
                    match p {
                        Pattern::Succ(b) => scoped.push(b.clone()),
                        Pattern::ConsBinds(binds, tail) => {
                            for b in binds {
                                scoped.push(b.clone());
                            }
                            if tail != "<end>" {
                                scoped.push(tail.clone());
                            }
                        }
                        _ => {}
                    }
                }
                check_term_idents(file, unit, &arm.body, &scoped, def, enums_known);
            }
        }
    }
}
