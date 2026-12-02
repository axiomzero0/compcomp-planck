// CEP:FILE: tools/extractor/src/parse/terms.rs
// CEP:WHAT: Type and term parsing of the pinned subset: parse_ty (right-nested tuple types), the Pratt term parser (application, the infix arithmetic prelude * / + - with Coq precedence desugared to the Nat.* longhands, if/let/match, pairs, list literals, atoms), parse_match_body.
// CEP:WHY: The term grammar is the widest accept-list surface; parsing is strictly accept-list-driven with hard rejects.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: tools/extractor fixture tests; the extracted foundation units are produced through this parser.
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none

use super::lex::Tok;
use super::ast::*;
use super::support::*;
use super::spans::parse_term_span;
use super::unit::v3_mode;
use super::spans::is_reserved;


pub(crate) fn parse_ty_atom(file: &str, s: &[(Tok, usize)], i: usize) -> PResult<(Ty, usize)> {
    match s.get(i).map(|t| &t.0) {
        Some(Tok::Ident(w)) if w == "bool" => Ok((Ty::Bool, i + 1)),
        Some(Tok::Ident(w)) if w == "nat" => Ok((Ty::Nat, i + 1)),
        Some(Tok::Ident(w)) if w == "list" => {
            // pinned list-type atom: list <atom> (element must be nat or a
            // named type — the extraction mapping supports list-of-nat keys
            // and lists of unit-local types)
            let (el, ni) = parse_ty_atom(file, s, i + 1)?;
            match &el {
                Ty::Nat | Ty::Named(_) => Ok((Ty::List(Box::new(el)), ni)),
                _ => Err(format!(
                    "{}: 'list' of this element type is outside the pinned subset (DR-8.8 v2.6)",
                    file
                )),
            }
        }
        Some(Tok::Ident(w)) => Ok((Ty::Named(w.clone()), i + 1)),
        Some(Tok::LParen) => {
            // Structural tuple group: atom (Star atom)* RParen — or a
            // single-element group like (list nat).
            let mut comps: Vec<Ty> = Vec::new();
            let mut j = i + 1;
            loop {
                let (comp, nj) = parse_ty_atom(file, s, j)?;
                comps.push(comp);
                j = nj;
                match s.get(j).map(|t| &t.0) {
                    Some(Tok::Star) => {
                        j += 1;
                    }
                    Some(Tok::RParen) => {
                        j += 1;
                        break;
                    }
                    _ => {
                        return Err(format!(
                            "{}: expected '*' or ')' in tuple type group",
                            file
                        ));
                    }
                }
            }
            if comps.len() == 1 {
                // single-element paren group: unwrap (e.g. (list nat))
                return Ok((comps.pop().unwrap(), j));
            }
            // Pinned right-nesting: with more than two components, every
            // component after the first must itself be a tuple (the flat
            // left-associated form `A * B * C` is rejected — kernel-check
            // finding, first pinned build). A two-component group is the
            // unambiguous innermost pair and is accepted.
            if comps.len() > 2 {
                for c in &comps[1..] {
                    if !matches!(c, Ty::Tuple(_)) {
                        return Err(String::from(
                            "flat tuple type outside the pinned subset — write the right-nested form (T1 * (T2 * (T3 * ...))) (kernel-check finding, first pinned build)",
                        ));
                    }
                }
            }
            Ok((Ty::Tuple(comps), j))
        }
        _ => Err(format!(
            "{}: expected a type (bool, nat, identifier, list, or parenthesized tuple)",
            file
        )),
    }
}

pub fn parse_ty(file: &str, s: &[(Tok, usize)], i: usize) -> PResult<(Ty, usize)> {
    // A type in the pinned subset is one atom; bare star chains at this level
    // (Coq's flat form) are rejected by requiring the atom to end the type.
    let (ty, ni) = parse_ty_atom(file, s, i)?;
    if let Some(Tok::Star) = s.get(ni).map(|t| &t.0) {
        return Err(String::from(
            "bare tuple-type chain outside the pinned subset — write the right-nested parenthesized form",
        ));
    }
    Ok((ty, ni))
}

/// Parse a term until a structural boundary; entry point for definition bodies.
pub fn parse_term(file: &str, s: &[(Tok, usize)], i: usize) -> (Term, usize) {
    parse_term_at(file, s, i)
}

pub(crate) fn parse_term_at(file: &str, s: &[(Tok, usize)], i: usize) -> (Term, usize) {
    // v3.5 (DR-8.9): infix arithmetic folds with Coq's pinned precedence
    // (* /  at 40; + -  at 50 — here 4 and 3, left-associative), desugaring
    // to the longhand Nat.mul/div/add/sub forms the emitter maps.
    parse_term_infix(file, s, i, 0)
}

pub(crate) fn op_of(tok: &Tok) -> Option<(&'static str, u8)> {
    match tok {
        Tok::Star => Some(("Nat.mul", 4)),
        Tok::Slash => Some(("Nat.div", 4)),
        Tok::Plus => Some(("Nat.add", 3)),
        Tok::Minus => Some(("Nat.sub", 3)),
        _ => None,
    }
}

pub(crate) fn parse_term_infix(file: &str, s: &[(Tok, usize)], i: usize, min_prec: u8) -> (Term, usize) {
    let (mut lhs, mut ni) = parse_term_primary(file, s, i);
    loop {
        let (op, prec) = match s.get(ni).map(|t| &t.0).and_then(op_of) {
            Some(x) => x,
            None => break,
        };
        if prec < min_prec {
            break;
        }
        let (rhs, nj) = parse_term_infix(file, s, ni + 1, prec + 1);
        lhs = Term::App(Box::new(Term::Ident(String::from(op))), vec![lhs, rhs]);
        ni = nj;
    }
    (lhs, ni)
}

pub(crate) fn parse_term_primary(file: &str, s: &[(Tok, usize)], i: usize) -> (Term, usize) {
    match s.get(i).map(|t| &t.0) {
        Some(Tok::Ident(w)) if w == "if" => {
            // if t then t else t
            let (cond, ni) = parse_term_at(file, s, i + 1);
            let mut j = ni;
            match s.get(j).map(|t| &t.0) {
                Some(Tok::Ident(w)) if w == "then" => j += 1,
                _ => fail(file, s, j, "expected 'then'"),
            }
            let (thn, nj) = parse_term_at(file, s, j);
            let mut k = nj;
            match s.get(k).map(|t| &t.0) {
                Some(Tok::Ident(w)) if w == "else" => k += 1,
                _ => fail(file, s, k, "expected 'else'"),
            }
            let (els, nk) = parse_term_at(file, s, k);
            (
                Term::If(Box::new(cond), Box::new(thn), Box::new(els)),
                nk,
            )
        }
        Some(Tok::Ident(w)) if w == "let" => {
            // let x := t in t
            let x = match s.get(i + 1).map(|t| &t.0) {
                Some(Tok::Ident(w)) => w.clone(),
                _ => fail(file, s, i + 1, "expected a let binding name"),
            };
            expect(file, s, i + 2, Tok::ColonEq, "':=' in let");
            let (val, ni) = parse_term_at(file, s, i + 3);
            let mut j = ni;
            match s.get(j).map(|t| &t.0) {
                Some(Tok::Ident(w)) if w == "in" => j += 1,
                _ => fail(file, s, j, "expected 'in'"),
            }
            let (body, nj) = parse_term_at(file, s, j);
            (Term::Let(x, Box::new(val), Box::new(body)), nj)
        }
        Some(Tok::Ident(w)) if w == "match" => {
            // match scrut with | pats => body ... end
            let (scrut, ni) = parse_term_at(file, s, i + 1);
            let mut j = ni;
            match s.get(j).map(|t| &t.0) {
                Some(Tok::Ident(w)) if w == "with" => j += 1,
                _ => fail(file, s, j, "expected 'with'"),
            }
            let mut arms = Vec::new();
            loop {
                if matches!(s.get(j).map(|t| &t.0), Some(Tok::Bar)) {
                    j += 1;
                }
                let mut patterns = Vec::new();
                loop {
                    match s.get(j).map(|t| &t.0) {
                        Some(Tok::NatLit(n)) if *n == 0 => {
                            patterns.push(Pattern::Zero);
                            j += 1;
                        }
                        Some(Tok::Ident(w)) if w == "S" => {
                            let b = match s.get(j + 1).map(|t| &t.0) {
                                Some(Tok::Ident(x)) => x.clone(),
                                _ => fail(file, s, j + 1, "expected a binder after S"),
                            };
                            patterns.push(Pattern::Succ(b));
                            j += 2;
                        }
                        Some(Tok::Ident(w)) if w == "_" => {
                            // v3.3: the catch-all `_` — LIST matches only; the
                            // enum-match enforcement happens in the walker
                            patterns.push(Pattern::Wild);
                            j += 1;
                        }
                        Some(Tok::LBracket) => {
                            // v3.3: the list patterns [] and [x]
                            match s.get(j + 1).map(|t| &t.0) {
                                Some(Tok::RBracket) => {
                                    patterns.push(Pattern::Nil);
                                    j += 2;
                                }
                                Some(Tok::Ident(x)) if s.get(j + 2).map(|t| &t.0) == Some(&Tok::RBracket) => {
                                    patterns.push(Pattern::ConsBinds(vec![x.clone()], String::from("<end>")));
                                    j += 3;
                                }
                                _ => fail(file, s, j, "expected [] or [x] list pattern"),
                            }
                        }
                        Some(Tok::Ident(w)) => {
                            let ctor = w.clone();
                            j += 1;
                            // v3.3: cons chain x :: y :: rest (list patterns)
                            if matches!(s.get(j).map(|t| &t.0), Some(Tok::ColonColon)) {
                                let mut binds = vec![ctor];
                                while matches!(s.get(j).map(|t| &t.0), Some(Tok::ColonColon)) {
                                    j += 1;
                                    match s.get(j).map(|t| &t.0) {
                                        Some(Tok::Ident(x)) => binds.push(x.clone()),
                                        _ => fail(file, s, j, "expected a binder in a cons pattern"),
                                    }
                                    j += 1;
                                }
                                let tail = binds.pop().expect("non-empty");
                                patterns.push(Pattern::ConsBinds(binds, tail));
                            } else {
                                // constructor with a `_` binding wildcard (Ok _)
                                let wild = match s.get(j).map(|t| &t.0) {
                                    Some(Tok::Ident(x)) => x == "_",
                                    _ => false,
                                };
                                if wild {
                                    patterns.push(Pattern::CtorWild(ctor));
                                    j += 1;
                                } else {
                                    patterns.push(Pattern::Ctor(ctor));
                                }
                            }
                        }
                        _ => fail(file, s, j, "expected a pattern"),
                    }
                    if matches!(s.get(j).map(|t| &t.0), Some(Tok::Bar)) {
                        j += 1;
                        continue;
                    }
                    break;
                }
                expect(file, s, j, Tok::FatArrow, "'=>' after match patterns");
                j += 1;
                // the arm body extends to the next top-level Bar or 'end'
                let (body, nj) = parse_match_body(file, s, j);
                j = nj;
                arms.push(MatchArm { patterns, body });
                match s.get(j).map(|t| &t.0) {
                    Some(Tok::Ident(w)) if w == "end" => {
                        return (Term::Match(Box::new(scrut), arms), j + 1);
                    }
                    Some(Tok::Bar) => continue,
                    _ => fail(file, s, j, "expected '|' or 'end' in match"),
                }
            }
        }
        Some(Tok::LBracket) => {
            // v2.6 list literal: [ e; e; ... ] with e = nat literal, cons
            // chain of nat literals, constructor name, or definition name.
            parse_list_literal(file, s, i)
        }
        Some(Tok::LParen) => {
            // scan the group for top-level commas
            let mut depth = 0usize;
            let mut j = i + 1;
            let mut commas_top = 0usize;
            loop {
                match s.get(j).map(|t| &t.0) {
                    None => {
                        eprintln!("ERROR {}: unterminated '(' in term", file);
                        std::process::exit(1);
                    }
                    Some(Tok::LParen) => {
                        depth += 1;
                        j += 1;
                    }
                    Some(Tok::RParen) => {
                        if depth == 0 {
                            break;
                        }
                        depth -= 1;
                        j += 1;
                    }
                    Some(Tok::Comma) if depth == 0 => {
                        commas_top += 1;
                        j += 1;
                    }
                    _ => {
                        j += 1;
                    }
                }
            }
            if commas_top == 0 {
                let inner = parse_term_span(file, s, i + 1, j);
                (inner, j + 1)
            } else {
                let mut comps: Vec<Term> = Vec::new();
                let mut k = i + 1;
                let mut d2 = 0usize;
                let mut comp_start = k;
                loop {
                    match s.get(k).map(|t| &t.0) {
                        None => {
                            eprintln!("ERROR {}: unterminated pair", file);
                            std::process::exit(1);
                        }
                        Some(Tok::LParen) => {
                            d2 += 1;
                            k += 1;
                        }
                        Some(Tok::RParen) => {
                            if d2 == 0 {
                                break;
                            }
                            d2 -= 1;
                            k += 1;
                        }
                        Some(Tok::Comma) if d2 == 0 => {
                            let comp = parse_term_span(file, s, comp_start, k);
                            comps.push(comp);
                            k += 1;
                            comp_start = k;
                        }
                        _ => {
                            k += 1;
                        }
                    }
                }
                let last = parse_term_span(file, s, comp_start, k);
                comps.push(last);
                if comps.len() > 2 {
                    eprintln!(
                        "ERROR {}: flat tuple term (a, b, c) is outside the pinned subset — write the right-nested form (a, (b, (c, ...))) (kernel-check finding, first pinned build)",
                        file
                    );
                    std::process::exit(1);
                }
                (Term::Pair(comps), k + 1)
            }
        }
        Some(Tok::NatLit(n)) => {
            // v2.1: nat literals in extracted bodies are pinned to the byte
            // domain (the enumeration bound 256 appears only in erased law
            // statements, which never reach this parser).
            // v3.1 (DR-8.9): the token unit's literal domain is the pinned
            // alias space (u128 for value, u32 for scalar) — the bound is
            // the u128 range itself, enforced by the lexer.
            if !v3_mode() && *n > 255 {
                eprintln!(
                    "ERROR {}:{}: numeric literal {} outside the pinned byte domain (DR-8.8 v2.1)",
                    file,
                    s.get(i).map(|t| t.1).unwrap_or(0),
                    n
                );
                std::process::exit(1);
            }
            (Term::NatLit(*n), i + 1)
        }
        Some(Tok::Ident(w)) if w == "true" => (Term::BoolLit(true), i + 1),
        Some(Tok::Ident(w)) if w == "false" => (Term::BoolLit(false), i + 1),
        Some(Tok::Ident(w)) => {
            // application: head plus greedily consumed atoms
            let mut args = Vec::new();
            let mut k = i + 1;
            loop {
                let is_ident_atom = matches!(s.get(k).map(|t| &t.0), Some(Tok::Ident(w)) if !is_reserved(w));
                if is_ident_atom
                    || matches!(s.get(k).map(|t| &t.0), Some(Tok::LParen))
                    || matches!(s.get(k).map(|t| &t.0), Some(Tok::NatLit(_)))
                    || matches!(s.get(k).map(|t| &t.0), Some(Tok::LBracket))
                {
                    let (arg, ni) = parse_atom(file, s, k);
                    args.push(arg);
                    k = ni;
                } else {
                    break;
                }
            }
            if args.is_empty() {
                (Term::Ident(w.clone()), k)
            } else {
                (Term::App(Box::new(Term::Ident(w.clone())), args), k)
            }
        }
        _ => {
            eprintln!("ERROR {}: expected a term", file);
            std::process::exit(1);
        }
    }
}

pub(crate) fn parse_match_body(file: &str, s: &[(Tok, usize)], i: usize) -> (Term, usize) {
    // The arm body is ONE recursively parsed term: parse_term_at handles the
    // nested if/let/match forms and stops naturally at the reserved words
    // ('then'/'else'/'end') and at top-level Bars, which are the arm and
    // match boundaries.
    let (t, ni) = parse_term_at(file, s, i);
    // the caller (the arm loop) checks the terminator (Bar or 'end')
    let _ = ni;
    (t, ni)
}

pub(crate) fn parse_list_literal(file: &str, s: &[(Tok, usize)], i: usize) -> (Term, usize) {
    // Two-pass: collect raw elements (nat, cons chain, nested list, ctor
    // name, definition name), then decide the mapping mechanically:
    //  - all elements bare nats and no names       -> ONE key (list nat -> str)
    //  - any cons-chain/nested-list elements        -> list of keys -> [str; N]
    //  - any constructor/definition-name elements   -> list of refs -> [Name; N]
    let mut j = i + 1;
    enum RawElem {
        Nat(u32),
        Codes(Vec<u32>),
        Name(String),
    }
    let mut raw: Vec<RawElem> = Vec::new();
    loop {
        match s.get(j).map(|t| &t.0) {
            Some(Tok::RBracket) => {
                j += 1;
                break;
            }
            Some(Tok::NatLit(n)) => {
                // v2.6: ASCII key literals are pinned to the printable range;
                // v3.3 (DR-8.9): the token unit's list literals are byte
                // lists over 0..=255 (e.g. the multi-byte corpus entry)
                let max = if v3_mode() { 255u128 } else { 126u128 };
                if *n == 0 || *n > max {
                    eprintln!(
                        "ERROR {}:{}: byte code {} outside the pinned list-literal range (DR-8.8 v2.6 / DR-8.9 v3.3)",
                        file,
                        s.get(j).map(|t| t.1).unwrap_or(0),
                        n
                    );
                    std::process::exit(1);
                }
                let n32 = *n as u32;
                let mut codes = vec![n32];
                j += 1;
                let mut consed = false;
                while matches!(s.get(j).map(|t| &t.0), Some(Tok::ColonColon)) {
                    consed = true;
                    j += 1;
                    match s.get(j).map(|t| &t.0) {
                        Some(Tok::NatLit(m)) => {
                            if *m == 0 || *m > max {
                                eprintln!(
                                    "ERROR {}:{}: byte code {} outside the pinned list-literal range",
                                    file,
                                    s.get(j).map(|t| t.1).unwrap_or(0),
                                    m
                                );
                                std::process::exit(1);
                            }
                            codes.push(*m as u32);
                            j += 1;
                        }
                        Some(Tok::Ident(w)) if w == "nil" => {
                            j += 1;
                            break;
                        }
                        _ => fail(file, s, j, "expected a nat literal or nil in a cons chain"),
                    }
                }
                if consed {
                    raw.push(RawElem::Codes(codes));
                } else {
                    raw.push(RawElem::Nat(n32));
                }
            }
            Some(Tok::LParen) => {
                // parenthesized cons chain: (40 :: nil)
                j += 1;
                let mut codes = Vec::new();
                loop {
                    match s.get(j).map(|t| &t.0) {
                        Some(Tok::NatLit(n)) => {
                            codes.push(*n as u32);
                            j += 1;
                        }
                        Some(Tok::Ident(w)) if w == "nil" => {
                            j += 1;
                            break;
                        }
                        _ => fail(file, s, j, "expected a nat literal or nil in a cons chain"),
                    }
                    if matches!(s.get(j).map(|t| &t.0), Some(Tok::ColonColon)) {
                        j += 1;
                        continue;
                    }
                    break;
                }
                expect(file, s, j, Tok::RParen, "')' closing the cons chain");
                j += 1;
                raw.push(RawElem::Codes(codes));
            }
            Some(Tok::LBracket) => {
                // nested list literal: [40]
                let mut codes = Vec::new();
                j += 1;
                loop {
                    match s.get(j).map(|t| &t.0) {
                        Some(Tok::NatLit(n)) => {
                            codes.push(*n as u32);
                            j += 1;
                        }
                        Some(Tok::RBracket) => {
                            j += 1;
                            break;
                        }
                        _ => fail(file, s, j, "expected a nat literal or ']' in a nested list"),
                    }
                    if matches!(s.get(j).map(|t| &t.0), Some(Tok::Semi)) {
                        j += 1;
                    }
                }
                raw.push(RawElem::Codes(codes));
            }
            Some(Tok::Ident(w)) => {
                raw.push(RawElem::Name(w.clone()));
                j += 1;
            }
            _ => fail(file, s, j, "expected a list element"),
        }
        if matches!(s.get(j).map(|t| &t.0), Some(Tok::Semi)) {
            j += 1;
            continue;
        }
        if matches!(s.get(j).map(|t| &t.0), Some(Tok::RBracket)) {
            j += 1;
            break;
        }
        fail(file, s, j, "expected ';' or ']' in a list literal");
    }
    // decide the mapping
    let any_codes = raw.iter().any(|e| matches!(e, RawElem::Codes(_)));
    let any_names = raw.iter().any(|e| matches!(e, RawElem::Name(_)));
    let term = if any_names {
        let elems: Vec<ListElem> = raw
            .into_iter()
            .map(|e| match e {
                RawElem::Name(n) => ListElem::NameRef(n),
                _ => ListElem::Nat(0), // unreachable in the pinned forms
            })
            .collect();
        Term::NatList(elems)
    } else if any_codes {
        // a list of keys (delimiter_keys) -> array of str literals
        let elems: Vec<ListElem> = raw
            .into_iter()
            .map(|e| match e {
                RawElem::Codes(c) => ListElem::SubList(c),
                _ => ListElem::Nat(0), // unreachable in the pinned forms
            })
            .collect();
        Term::NatList(elems)
    } else {
        // ONE key: all bare nats -> the ASCII string mapping
        let elems: Vec<ListElem> = raw
            .into_iter()
            .map(|e| match e {
                RawElem::Nat(n) => ListElem::Nat(n),
                _ => ListElem::Nat(0),
            })
            .collect();
        Term::NatList(elems)
    };
    (term, j)
}

pub(crate) fn parse_atom(file: &str, s: &[(Tok, usize)], i: usize) -> (Term, usize) {
    match s.get(i).map(|t| &t.0) {
        Some(Tok::Ident(w)) if w == "true" => (Term::BoolLit(true), i + 1),
        Some(Tok::Ident(w)) if w == "false" => (Term::BoolLit(false), i + 1),
        Some(Tok::NatLit(n)) => (Term::NatLit(*n), i + 1),
        Some(Tok::Ident(w)) => (Term::Ident(w.clone()), i + 1),
        Some(Tok::LParen) => parse_term_at(file, s, i),
        Some(Tok::LBracket) => parse_list_literal(file, s, i),
        _ => {
            eprintln!("ERROR {}: expected an atom in application", file);
            std::process::exit(1);
        }
    }
}
