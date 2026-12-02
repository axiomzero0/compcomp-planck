// CEP:FILE: tools/extractor/src/parse/spans.rs
// CEP:WHAT: Span-bounded term parsing: parse_term_span over a token subrange (v3 list literals and pinned-skip mirror blocks), fold_span_items, span atoms, and the reserved-word guard.
// CEP:WHY: Span parsing is a distinct mechanism with its own bounds discipline (a, b) — separate from the whole-stream Pratt parser.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: tools/extractor fixture tests over v3 list-literal and mirror forms.
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none

use super::lex::Tok;
use super::ast::*;
use super::support::{expect, fail, fail_usize};
use super::terms::{parse_list_literal, op_of};

/// Reserved structural keywords: never consumed as application atoms.
pub(crate) fn is_reserved(w: &str) -> bool {
    matches!(w, "with" | "end" | "then" | "else" | "in" | "match" | "let" | "if")
}

pub(crate) fn parse_term_span(file: &str, s: &[(Tok, usize)], a: usize, b: usize) -> Term {
    // Parse tokens s[a..b] (no top-level commas — caller split them).
    let mut i = a;
    let mut items: Vec<(Option<Tok>, Term)> = Vec::new();
    while i < b {
        match s.get(i).map(|t| &t.0) {
            Some(Tok::Ident(w)) if w == "if" => {
                // if t then t else t within a span
                let (cond, ni) = parse_term_span_atom_or_if(file, s, i, b);
                items.push((None, cond));
                i = ni;
            }
            Some(Tok::Ident(w)) if w == "let" => {
                let x = match s.get(i + 1).map(|t| &t.0) {
                    Some(Tok::Ident(w)) => w.clone(),
                    _ => fail(file, s, i + 1, "expected a let binding name"),
                };
                expect(file, s, i + 2, Tok::ColonEq, "':=' in let");
                // find 'in' at this span level
                let mut j = i + 3;
                let mut in_pos = None;
                while j < b {
                    if let Some(Tok::Ident(w)) = s.get(j).map(|t| &t.0) {
                        if w == "in" {
                            in_pos = Some(j);
                            break;
                        }
                    }
                    j += 1;
                }
                let inp = in_pos.unwrap_or_else(|| fail_usize(file, s, i, "expected 'in' in let"));
                let val = parse_term_span(file, s, i + 3, inp);
                let body = parse_term_span(file, s, inp + 1, b);
                items.push((None, Term::Let(x, Box::new(val), Box::new(body))));
                i = b;
            }
            Some(Tok::Ident(w)) if w == "true" => {
                items.push((None, Term::BoolLit(true)));
                i += 1;
            }
            Some(Tok::Ident(w)) if w == "false" => {
                items.push((None, Term::BoolLit(false)));
                i += 1;
            }
            Some(Tok::NatLit(n)) => {
                items.push((None, Term::NatLit(*n)));
                i += 1;
            }
            Some(Tok::Ident(w)) => {
                // application within span
                let mut args = Vec::new();
                let mut k = i + 1;
                loop {
                    if k >= b {
                        break;
                    }
                    let is_ident_atom = matches!(s.get(k).map(|t| &t.0), Some(Tok::Ident(w)) if !is_reserved(w));
                    if is_ident_atom
                        || matches!(s.get(k).map(|t| &t.0), Some(Tok::LParen))
                        || matches!(s.get(k).map(|t| &t.0), Some(Tok::NatLit(_)))
                        || matches!(s.get(k).map(|t| &t.0), Some(Tok::LBracket))
                    {
                        let arg = parse_term_span_atom(file, s, k, b);
                        args.push(arg.0);
                        k = arg.1;
                    } else {
                        break;
                    }
                }
                if args.is_empty() {
                    items.push((None, Term::Ident(w.clone())));
                } else {
                    items.push((None, Term::App(Box::new(Term::Ident(w.clone())), args)));
                }
                i = k;
            }
            Some(Tok::LBracket) => {
                // list literal within a span: find the matching ']' within b
                let mut depth = 0usize;
                let mut j = i;
                let mut close = None;
                while j < b {
                    match s.get(j).map(|t| &t.0) {
                        Some(Tok::LBracket) => depth += 1,
                        Some(Tok::RBracket) => {
                            depth -= 1;
                            if depth == 0 {
                                close = Some(j);
                                break;
                            }
                        }
                        _ => {}
                    }
                    j += 1;
                }
                let c = close.unwrap_or_else(|| fail_usize(file, s, i, "unterminated list literal"));
                let (t, ni) = parse_list_literal(file, s, i);
                items.push((None, t));
                i = ni.max(c + 1);
            }
            Some(Tok::LParen) => {
                let (t, ni) = parse_term_at_span(file, s, i, b);
                items.push((None, t));
                i = ni;
            }
            other => match other.cloned() {
                Some(tok @ (Tok::Star | Tok::Plus | Tok::Minus | Tok::Slash)) => {
                    items.push((Some(tok), Term::Ident(String::from("<op>"))));
                }
                _ => {
                    eprintln!("ERROR {}: unexpected token in term span", file);
                    std::process::exit(1);
                }
            }
        }
    }
    if items.is_empty() {
        eprintln!("ERROR {}: empty term span", file);
        std::process::exit(1);
    }
    fold_span_items(file, items)
}

/// Fold a span's item sequence: juxtaposed items are applications; the v3.5
/// infix operator tokens fold left-associatively with Coq's precedence
/// (* / binds tighter than + -).
pub(crate) fn fold_span_items(file: &str, items: Vec<(Option<Tok>, Term)>) -> Term {
    let mut groups: Vec<Vec<Term>> = Vec::new();
    let mut ops: Vec<(&'static str, u8)> = Vec::new();
    let mut cur: Vec<Term> = Vec::new();
    for (op, t) in items {
        match op {
            Some(tok) => {
                if !cur.is_empty() {
                    groups.push(std::mem::take(&mut cur));
                }
                if let Some((name, prec)) = op_of(&tok) {
                    ops.push((name, prec));
                } else {
                    eprintln!("ERROR {}: unexpected operator token in term span", file);
                    std::process::exit(1);
                }
            }
            None => cur.push(t),
        }
    }
    if !cur.is_empty() {
        groups.push(cur);
    }
    let mut operands: Vec<Term> = groups
        .into_iter()
        .map(|mut g| {
            if g.is_empty() {
                eprintln!("ERROR {}: empty operand in term span", file);
                std::process::exit(1);
            }
            if g.len() == 1 {
                return g.pop().unwrap();
            }
            let head = g.remove(0);
            Term::App(Box::new(head), g)
        })
        .collect();
    for target_prec in [4u8, 3u8] {
        let mut i = 0usize;
        while i < ops.len() {
            if ops[i].1 == target_prec {
                let rhs = operands.remove(i + 1);
                let lhs = operands.remove(i);
                let name = ops[i].0;
                let merged = Term::App(Box::new(Term::Ident(String::from(name))), vec![lhs, rhs]);
                operands.insert(i, merged);
                ops.remove(i);
            } else {
                i += 1;
            }
        }
    }
    if operands.len() != 1 || !ops.is_empty() {
        eprintln!("ERROR {}: malformed infix term span", file);
        std::process::exit(1);
    }
    operands.pop().unwrap()
}

pub(crate) fn parse_term_span_atom_or_if(file: &str, s: &[(Tok, usize)], i: usize, b: usize) -> (Term, usize) {
    // Parse an if-then-else inside a span: cond up to 'then', branch up to
    // 'else', else-branch up to the span end (the caller guarantees the span
    // boundary is the arm/def boundary).
    let mut then_pos = None;
    let mut j = i + 1;
    while j < b {
        if let Some(Tok::Ident(w)) = s.get(j).map(|t| &t.0) {
            if w == "then" {
                then_pos = Some(j);
                break;
            }
        }
        j += 1;
    }
    let tp = then_pos.unwrap_or_else(|| fail_usize(file, s, i, "expected 'then'"));
    let cond = parse_term_span(file, s, i + 1, tp);
    let mut else_pos = None;
    j = tp + 1;
    while j < b {
        if let Some(Tok::Ident(w)) = s.get(j).map(|t| &t.0) {
            if w == "else" {
                else_pos = Some(j);
                break;
            }
        }
        j += 1;
    }
    let ep = else_pos.unwrap_or_else(|| fail_usize(file, s, i, "expected 'else'"));
    let thn = parse_term_span(file, s, tp + 1, ep);
    let els = parse_term_span(file, s, ep + 1, b);
    (Term::If(Box::new(cond), Box::new(thn), Box::new(els)), b)
}

pub(crate) fn parse_term_span_atom(file: &str, s: &[(Tok, usize)], i: usize, b: usize) -> (Term, usize) {
    match s.get(i).map(|t| &t.0) {
        Some(Tok::Ident(w)) if w == "true" => (Term::BoolLit(true), i + 1),
        Some(Tok::Ident(w)) if w == "false" => (Term::BoolLit(false), i + 1),
        Some(Tok::NatLit(n)) => (Term::NatLit(*n), i + 1),
        Some(Tok::Ident(w)) => (Term::Ident(w.clone()), i + 1),
        Some(Tok::LParen) => parse_term_at_span(file, s, i, b),
        Some(Tok::LBracket) => {
            let mut depth = 0usize;
            let mut j = i;
            let mut close = None;
            while j < b {
                match s.get(j).map(|t| &t.0) {
                    Some(Tok::LBracket) => depth += 1,
                    Some(Tok::RBracket) => {
                        depth -= 1;
                        if depth == 0 {
                            close = Some(j);
                            break;
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            let c = close.unwrap_or_else(|| fail_usize(file, s, i, "unterminated list literal"));
            let (t, ni) = parse_list_literal(file, s, i);
            (t, ni.max(c + 1))
        }
        _ => {
            eprintln!("ERROR {}: expected atom in span", file);
            std::process::exit(1);
        }
    }
}

pub(crate) fn parse_term_at_span(file: &str, s: &[(Tok, usize)], i: usize, b: usize) -> (Term, usize) {
    match s.get(i).map(|t| &t.0) {
        Some(Tok::LParen) => {
            let mut depth = 0usize;
            let mut j = i + 1;
            let mut commas_top = 0usize;
            loop {
                if j >= b {
                    eprintln!("ERROR {}: paren group exceeds span", file);
                    std::process::exit(1);
                }
                match s.get(j).map(|t| &t.0) {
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
                    if k >= b {
                        eprintln!("ERROR {}: pair exceeds span", file);
                        std::process::exit(1);
                    }
                    match s.get(k).map(|t| &t.0) {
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
                        "ERROR {}: flat tuple term is outside the pinned subset (kernel-check finding, first pinned build)",
                        file
                    );
                    std::process::exit(1);
                }
                (Term::Pair(comps), k + 1)
            }
        }
        _ => {
            eprintln!("ERROR {}: expected term token in span", file);
            std::process::exit(1);
        }
    }
}
