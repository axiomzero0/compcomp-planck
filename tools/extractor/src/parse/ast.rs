// CEP:FILE: tools/extractor/src/parse/ast.rs
// CEP:WHAT: The pinned-subset AST: Ty (right-nested tuples, list-nat aliases), Term (application, infix arithmetic, if/let/match, pairs, list literals, atoms), Pattern, MatchArm, ListElem, EnumDecl, Definition, UnitKind, ParseUnit, their Display forms, and the Ty invariants (ty_leaf_count, ty_is_bool_leaf_set, type_alias_width).
// CEP:WHY: One data structure and its direct invariants per file (CEP&CC 62.1.1); every downstream module speaks this AST.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: Parsed ASTs are exercised by every fixture test and by the extracted foundation units.
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none

use std::fmt;

// ------- Pinned subset AST -------

#[derive(Debug, Clone, PartialEq)]
pub enum Ty {
    Bool,
    Nat,             // v2.1
    Named(String),
    List(Box<Ty>),   // v2.6: pinned `list nat` / `list key` shapes
    Tuple(Vec<Ty>), // right-nested `(T1 * (T2 * ...))` flattened by the parser into components
}

#[derive(Debug, Clone, PartialEq)]
pub enum Term {
    Ident(String),
    NatLit(u128),                  // v2.1/v3: u128 range (token lane)
    BoolLit(bool),
    App(Box<Term>, Vec<Term>),     // head, args (args non-empty)
    Pair(Vec<Term>),               // right-nested `(t1, (t2, ...))` flattened
    NatList(Vec<ListElem>),        // v2.6: `[..; ..]` literal
    If(Box<Term>, Box<Term>, Box<Term>), // v2.3
    Let(String, Box<Term>, Box<Term>),   // v2.13 (let x := t1 in t2)
    Match(Box<Term>, Vec<MatchArm>),     // v2.5/v2.7
}

#[derive(Debug, Clone, PartialEq)]
pub enum ListElem {
    Nat(u32),          // ASCII code point
    Ctor(String),      // enum constructor reference
    NameRef(String),   // definition name reference (row_00 etc.)
    SubList(Vec<u32>), // nested list literal of nats (delimiter keys)
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchArm {
    pub patterns: Vec<Pattern>, // multi-pattern arms: | A | B => body
    pub body: Term,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Pattern {
    Ctor(String),          // bare constructor
    CtorWild(String),      // constructor with a `_` binding (Ok _)
    Zero,                  // nat literal 0 (fuel)
    Succ(String),          // S <binder> (fuel)
    // v3.3 (DR-8.9): list patterns — [] / [x] / x :: rest / b0 :: b1 :: rest
    Nil,                            // []
    ConsBinds(Vec<String>, String), // head binders ++ final tail binder
    Wild,                           // the catch-all `_` (LIST matches only)
}

#[derive(Debug, Clone)]
pub struct EnumDecl {
    pub name: String,
    pub variants: Vec<String>, // bare-variant enums
    // v3.2 (DR-8.9): argument-carrying constructors generalized — each data
    // constructor carries an ordered argument-type list (the v2.14 Ok/Err
    // pair is the one-argument special case)
    pub data_kind: Option<Vec<(String, Vec<String>)>>,
}

#[derive(Debug, Clone)]
pub struct Definition {
    pub name: String,
    pub binders: Vec<(String, Ty)>, // (param, type)
    pub ret: Ty,
    pub body: Term,
    pub ty_alias: Option<Ty>, // set iff ret == Named("Type")
    pub fuel_fixpoint: Option<String>, // set for fuel Fixpoints: the fuel binder name
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnitKind {
    Row,      // effect row domain (v1)
    Byte,     // byte-domain foundation kernel (charclass)
    Operator, // operator-table foundation domain
    Token,    // v3 token-domain kernel (DR-8.9)
}

#[derive(Debug, Clone)]
pub struct ParseUnit {
    pub file: String,
    pub definitions: Vec<Definition>,
    pub row_type: Option<(String, usize)>, // (type name, width) — the 2^n tuple-of-bool type
    pub enums: Vec<EnumDecl>,              // v2.4 closed enums in declaration order
    pub kind: UnitKind,
}

impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Ty::Bool => write!(f, "bool"),
            Ty::Nat => write!(f, "nat"),
            Ty::Named(n) => write!(f, "{}", n),
            Ty::List(t) => write!(f, "(list {})", t),
            Ty::Tuple(ts) => {
                // print right-nested with explicit parens (the pinned form)
                write!(f, "(")?;
                for (i, t) in ts.iter().enumerate() {
                    if i > 0 {
                        write!(f, " * ")?;
                    }
                    write!(f, "{}", t)?;
                }
                write!(f, ")")
            }
        }
    }
}


/// type in ty_alias; the width is the tuple arity (pinned: all components bool).
/// Type alias recovery: a Definition with ret Named("Type") carries its tuple
pub(crate) fn type_alias_width(d: &Definition) -> Option<usize> {
    let ty = d.ty_alias.as_ref()?;
    match ty {
        Ty::Tuple(_) => {
            if ty_is_bool_leaf_set(ty) {
                Some(ty_leaf_count(ty))
            } else {
                None // non-row aliases (key, oprow, byte) are fine; not row types
            }
        }
        _ => None,
    }
}

/// Recursively flatten a tuple type; every leaf must be `bool`.
pub(crate) fn ty_is_bool_leaf_set(ty: &Ty) -> bool {
    match ty {
        Ty::Bool => true,
        Ty::Tuple(comps) => comps.iter().all(ty_is_bool_leaf_set),
        _ => false,
    }
}

pub(crate) fn ty_leaf_count(ty: &Ty) -> usize {
    match ty {
        Ty::Bool => 1,
        Ty::Tuple(comps) => comps.iter().map(ty_leaf_count).sum(),
        _ => 0,
    }
}
