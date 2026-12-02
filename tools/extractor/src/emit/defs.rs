// CEP:FILE: tools/extractor/src/emit/defs.rs
// CEP:WHAT: Definition-level Rust emission: def_to_rust, fuel Fixpoint -> recursive fn (fixpoint_to_rust), and closed Inductive -> #[derive(..)] enum (enums_to_rust).
// CEP:WHY: Definition-level shapes (aliases, fuel recursion, enums) carry their own pinned mappings and the v3 alias mappings (value->u128, scalar->u32, index->usize).
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: extract/planck_* generated lib.rs; DIF PASS.
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none

use super::*;
use crate::parse::{Definition, EnumDecl, Pattern, Term, Ty};

pub fn def_to_rust(d: &Definition, enums: &[EnumDecl]) -> String {
    if let Some(ty) = &d.ty_alias {
        // v3.1 (DR-8.9): the pinned token aliases map to their target widths
        let rust_ty = match (d.name.as_str(), ty) {
            ("value", Ty::Nat) => String::from("u128"),
            ("scalar", Ty::Nat) => String::from("u32"),
            ("index", Ty::Nat) => String::from("usize"),
            ("byte", Ty::Nat) => String::from("u8"),
            _ => ty_to_rust(ty),
        };
        return format!(
            "#[allow(non_camel_case_types)]\npub type {} = {};",
            d.name,
            rust_ty
        );
    }
    // closed enums are emitted by emit_enums, not here
    if d.binders.is_empty() {
        // consts: nat/bool literals, list literals, tuples
        let mut body = term_to_rust(&d.body, enums);
        if matches!(&d.ret, Ty::List(el) if !matches!(&**el, Ty::Nat)) && body.starts_with('[') {
            body = format!("&{}", body);
        }
        return format!(
            "#[allow(non_upper_case_globals)]\npub const {}: {} = {};",
            d.name,
            ty_to_rust(&d.ret),
            body
        );
    }
    let params: Vec<String> = d
        .binders
        .iter()
        .map(|(n, t)| format!("{}: {}", n, ty_to_rust(t)))
        .collect();
    format!(
        "#[inline]\npub fn {}({}) -> {} {{\n    {}\n}}",
        d.name,
        params.join(", "),
        ty_to_rust(&d.ret),
        term_to_rust(&d.body, enums)
    )
}

/// Fuel Fixpoints emit as recursive fns: the 0 arm is the base case; the S arm
/// binds `f = fuel - 1` (fuel >= 1 there, so the u8 subtraction is safe).
pub fn fixpoint_to_rust(d: &Definition, enums: &[EnumDecl]) -> String {
    let fuel = d.fuel_fixpoint.clone().unwrap_or_default();
    let params: Vec<String> = d
        .binders
        .iter()
        .map(|(n, t)| format!("{}: {}", n, ty_to_rust(t)))
        .collect();
    let body = match &d.body {
        Term::Match(_, arms) => {
            let default_arm = &arms[0];
            let rec_arm = &arms[1];
            format!(
                "match {} {{\n        0 => {},\n        _ => {{ let {} = {} - 1; {} }},\n    }}",
                fuel,
                term_to_rust(&default_arm.body, enums),
                rec_arm
                    .patterns
                    .first()
                    .map(|p| match p {
                        Pattern::Succ(f) => f.clone(),
                        _ => String::from("_f"),
                    })
                    .unwrap_or_else(|| String::from("_f")),
                fuel,
                term_to_rust(&rec_arm.body, enums)
            )
        }
        other => term_to_rust(other, enums),
    };
    format!(
        "pub fn {}({}) -> {} {{\n    {}\n}}",
        d.name,
        params.join(", "),
        ty_to_rust(&d.ret),
        body
    )
}

pub fn enums_to_rust(enums: &[EnumDecl]) -> String {
    let mut out = String::new();
    for e in enums {
        match &e.data_kind {
            None => {
                out.push_str("#[allow(non_camel_case_types)]\n#[derive(Clone, Copy, PartialEq, Eq, Debug)]\n");
                out.push_str(&format!("pub enum {} {{\n", e.name));
                for v in &e.variants {
                    out.push_str(&format!("    {},\n", v));
                }
                out.push_str("}\n\n");
            }
            Some(pairs) => {
                // v2.14: the pinned Ok/Err pair (exactly two single-argument
                // constructors, no bare variants) maps to core Result.
                // v3.2 (DR-8.9): any other shape is a plain enum with tuple
                // variants in declaration order (bare + data constructors mix).
                let is_result_pair = e.variants.is_empty()
                    && pairs.len() == 2
                    && pairs[0].0 == "Ok"
                    && pairs[1].0 == "Err"
                    && pairs[0].1.len() == 1
                    && pairs[1].1.len() == 1;
                if is_result_pair {
                    out.push_str("#[allow(non_camel_case_types)]\n");
                    out.push_str(&format!(
                        "pub type {} = Result<{}, {}>;\n\n",
                        e.name,
                        ty_to_rust(&Ty::Named(pairs[0].1[0].clone())),
                        ty_to_rust(&Ty::Named(pairs[1].1[0].clone()))
                    ));
                } else {
                    out.push_str("#[allow(non_camel_case_types)]\n#[derive(Clone, Copy, PartialEq, Eq, Debug)]\n");
                    out.push_str(&format!("pub enum {} {{\n", e.name));
                    for v in &e.variants {
                        out.push_str(&format!("    {},\n", v));
                    }
                    for (c, args) in pairs {
                        let tys: Vec<String> = args.iter().map(|a| ty_to_rust(&Ty::Named(a.clone()))).collect();
                        out.push_str(&format!("    {}({}),\n", c, tys.join(", ")));
                    }
                    out.push_str("}\n\n");
                }
            }
        }
    }
    out
}
