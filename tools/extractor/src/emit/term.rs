// CEP:FILE: tools/extractor/src/emit/term.rs
// CEP:WHAT: Gallina term-to-Rust emission: ty_to_rust, term_to_rust (the pinned v1/v2/v3 term mappings incl. the infix prelude and n2v casts), emit_pattern with owner-qualified constructor patterns, emit_list_literal, and the constructor ownership helpers (ctor_owner, qualify_ctor).
// CEP:WHY: One Gallina term maps to exactly one Rust item; the mapping table here is the extraction contract at term level (DR-8.8 v2.9).
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: extract/planck_* generated lib.rs files; DIF PASS over the complete domains.
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none

use super::*;
use crate::parse::{EnumDecl, ListElem, Pattern, Term, Ty};

pub fn ty_to_rust(ty: &Ty) -> String {
    match ty {
        Ty::Bool => String::from("bool"),
        Ty::Nat => String::from("u8"),
        Ty::Named(n) => match n.as_str() {
            "nat" => String::from("u8"),
            _ => n.clone(),
        },
        Ty::List(el) => match &**el {
            Ty::Nat => {
                if emit_v3() {
                    // v3.3: list byte arguments are &[u8]
                    String::from("&[u8]")
                } else {
                    String::from("&'static str") // the pinned key mapping
                }
            }
            Ty::Named(t) => {
                if emit_v3() {
                    format!("&[{}]", t)
                } else {
                    format!("&'static [{}]", t)
                }
            }
            _ => String::from("&'static str"),
        },
        Ty::Tuple(comps) => {
            let inner: Vec<String> = comps.iter().map(ty_to_rust).collect();
            format!("({})", inner.join(", "))
        }
    }
}

/// The unit-wide constructor -> owning-enum table (for qualified emission).
pub(crate) fn ctor_owner<'a>(enums: &'a [EnumDecl], ctor: &str) -> Option<&'a str> {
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

pub(crate) fn qualify_ctor(enums: &[EnumDecl], ctor: &str) -> String {
    match ctor_owner(enums, ctor) {
        Some(owner) => {
            // Ok/Err stay bare (they map to Result)
            if ctor == "Ok" || ctor == "Err" {
                ctor.to_string()
            } else {
                format!("{}::{}", owner, ctor)
            }
        }
        None => ctor.to_string(),
    }
}

/// Emit a term. v1 mappings: fst/snd as projection chains; orb/andb/implb as
/// prelude calls. v2 mappings (DR-8.8 v2.8): Nat.* arithmetic/comparison
/// operators, key_eq/key_lt/row_at pinned mappings, if/let/match structural
/// forms, Ok/Err, constructor qualification, nat literals.
pub fn term_to_rust(t: &Term, enums: &[EnumDecl]) -> String {
    match t {
        Term::BoolLit(b) => {
            if *b {
                String::from("true")
            } else {
                String::from("false")
            }
        }
        Term::NatLit(n) => n.to_string(),
        Term::Ident(n) => match n.as_str() {
            "Ok" | "Err" => n.clone(),
            _ => match ctor_owner(enums, n) {
                Some(_) if n != "Ok" && n != "Err" => qualify_ctor(enums, n),
                _ => n.clone(),
            },
        },
        Term::Pair(comps) => {
            let inner: Vec<String> = comps.iter().map(|c| term_to_rust(c, enums)).collect();
            format!("({})", inner.join(", "))
        }
        Term::NatList(elems) => emit_list_literal(elems, enums),
        Term::If(c, a, b) => format!(
            "if {} {{ {} }} else {{ {} }}",
            term_to_rust(c, enums),
            term_to_rust(a, enums),
            term_to_rust(b, enums)
        ),
        Term::Let(x, v, b) => format!(
            "{{ let {} = {}; {} }}",
            x,
            term_to_rust(v, enums),
            term_to_rust(b, enums)
        ),
        Term::Match(scrut, arms) => {
            let s = term_to_rust(scrut, enums);
            let mut out = format!("match {} {{\n", s);
            for arm in arms {
                let pats: Vec<String> = arm
                    .patterns
                    .iter()
                    .map(|p| emit_pattern(p, enums))
                    .collect();
                out.push_str(&format!(
                    "        {} => {},\n",
                    pats.join(" | "),
                    term_to_rust(&arm.body, enums)
                ));
            }
            out.push_str("    }");
            out
        }
        Term::App(head, args) => {
            // pinned operator mappings
            if let Term::Ident(n) = &**head {
                let a0 = args.first().map(|x| term_to_rust(x, enums));
                let a1 = args.get(1).map(|x| term_to_rust(x, enums));
                match (n.as_str(), args.len()) {
                    ("Nat.eqb", 2) => return format!("{} == {}", a0.unwrap(), a1.unwrap()),
                    ("Nat.leb", 2) => return format!("{} <= {}", a0.unwrap(), a1.unwrap()),
                    ("Nat.ltb", 2) => return format!("{} < {}", a0.unwrap(), a1.unwrap()),
                    ("Nat.add", 2) => {
                        if emit_v3() {
                            // v3.5 (DR-8.9): the plain forms — every use site
                            // is guarded by a kernel-proven bound
                            return format!("({}) + ({})", a0.unwrap(), a1.unwrap());
                        }
                        return format!(
                            "({}).saturating_add({})",
                            a0.unwrap(),
                            a1.unwrap()
                        )
                    }
                    ("Nat.sub", 2) => {
                        if emit_v3() {
                            return format!("({}) - ({})", a0.unwrap(), a1.unwrap());
                        }
                        return format!(
                            "({}).saturating_sub({})",
                            a0.unwrap(),
                            a1.unwrap()
                        )
                    }
                    ("Nat.mul", 2) if emit_v3() => {
                        return format!("({}) * ({})", a0.unwrap(), a1.unwrap())
                    }
                    ("Nat.div", 2) if emit_v3() => {
                        return format!("({}) / ({})", a0.unwrap(), a1.unwrap())
                    }
                    ("n2v", 1) if emit_v3() => {
                        // v3.5: the promotion is a pinned-skip name mapped at
                        // call sites to (<arg> as u128)
                        return format!("({}) as u128", a0.unwrap());
                    }
                    ("Nat.div2", 1) => return format!("({}) / 2", a0.unwrap()),
                    ("Nat.succ", 1) => {
                        return format!("({}).saturating_add(1)", a0.unwrap())
                    }
                    ("Nat.pred", 1) => {
                        return format!("({}).saturating_sub(1)", a0.unwrap())
                    }
                    ("eqb", 2) => return format!("{} == {}", a0.unwrap(), a1.unwrap()),
                    ("key_eq", 2) => return format!("{} == {}", a0.unwrap(), a1.unwrap()),
                    ("key_lt", 2) => return format!("{} < {}", a0.unwrap(), a1.unwrap()),
                    ("row_at", 1) => {
                        return format!(
                            "operator_table_sorted[({}) as usize]",
                            a0.unwrap()
                        )
                    }
                    _ => {}
                }
            }
            match &**head {
                Term::Ident(n) if n == "fst" && args.len() == 1 => {
                    format!("({}).0", term_to_rust(&args[0], enums))
                }
                Term::Ident(n) if n == "snd" && args.len() == 1 => {
                    format!("({}).1", term_to_rust(&args[0], enums))
                }
                _ => {
                    if args.is_empty() {
                        term_to_rust(head, enums)
                    } else {
                        let a: Vec<String> =
                            args.iter().map(|x| term_to_rust(x, enums)).collect();
                        format!("{}({})", term_to_rust(head, enums), a.join(", "))
                    }
                }
            }
        }
    }
}

pub(crate) fn emit_pattern(p: &Pattern, enums: &[EnumDecl]) -> String {
    match p {
        Pattern::Ctor(c) => {
            if c == "Ok" || c == "Err" {
                format!("{}(_)", c) // data constructors bind their payload
            } else {
                qualify_ctor(enums, c)
            }
        }
        Pattern::CtorWild(c) => {
            if c == "Ok" || c == "Err" {
                format!("{}(_)", c)
            } else {
                format!("{}(_)", qualify_ctor(enums, c))
            }
        }
        Pattern::Zero => String::from("0"),
        Pattern::Succ(_) => String::from("_"), // the fuel S-arm: base case is 0
        // v3.3 (DR-8.9): list patterns map to Rust slice patterns
        Pattern::Nil => String::from("[]"),
        Pattern::ConsBinds(binds, tail) => {
            let mut parts: Vec<String> = binds.clone();
            if tail != "<end>" {
                parts.push(format!("{} @ ..", tail));
            }
            format!("[{}]", parts.join(", "))
        }
        Pattern::Wild => String::from("_"),
    }
}

pub(crate) fn emit_list_literal(elems: &[ListElem], enums: &[EnumDecl]) -> String {
    // Decides between: a key string literal, an array of key strings, an
    // array of constructors, or an array of definition-name references.
    let all_nat = elems.iter().all(|e| matches!(e, ListElem::Nat(_)));
    if all_nat {
        // a single key: ASCII decode
        let mut s = String::new();
        for e in elems {
            if let ListElem::Nat(n) = e {
                s.push(char::from_u32(*n).unwrap_or('?'));
            }
        }
        return format!("{:?}", s);
    }
    let parts: Vec<String> = elems
        .iter()
        .map(|e| match e {
            ListElem::Nat(_) => String::from("?"),
            ListElem::SubList(codes) => {
                let s: String = codes
                    .iter()
                    .map(|c| char::from_u32(*c).unwrap_or('?'))
                    .collect();
                format!("{:?}", s)
            }
            ListElem::Ctor(c) => qualify_ctor(enums, c),
            ListElem::NameRef(n) => {
                // constructor references are owner-qualified; definition
                // references stay verbatim
                match ctor_owner(enums, n) {
                    Some(_) => qualify_ctor(enums, n),
                    None => n.clone(),
                }
            }
        })
        .collect();
    format!("[{}]", parts.join(", "))
}
