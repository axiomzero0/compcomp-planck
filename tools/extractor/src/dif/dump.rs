// CEP:FILE: tools/extractor/src/dif/dump.rs
// CEP:WHAT: Dump planning for the DIF run: DumpPlan, build_dump_plan (maps gt.v table dumps to crate harness calls), chunk_fn_name.
// CEP:WHY: The dump plan is the bridge between the kernel oracle tables and the extracted-crate harness inputs.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: dif PASS artifacts; planck-extractor dif.
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none


pub(crate) struct DumpPlan {
    pub(crate) name: String,
    pub(crate) crate_name: &'static str,
    pub(crate) size: usize,
}

/// Build the dump plan mechanically from the generated oracle text (the
/// Eval lines in order) — the same generator that emits the .v builds the
/// plan, so both sides share one pinned order.
pub(crate) fn build_dump_plan(gtv: &str) -> Vec<DumpPlan> {
    let mut plan = Vec::new();
    let line_no_ignored = 0usize;
    let _ = line_no_ignored;
    for line in gtv.lines() {
        let t = line.trim();
        if t.starts_with("Eval vm_compute in (map (fun r2 => row_index (") {
            plan.push(DumpPlan {
                name: chunk_fn_name(t),
                crate_name: "planck_effect",
                size: 256, // chunk; assembled per function below
            });
        } else if t.starts_with("Eval vm_compute in (map (fun r2 => b2n (") {
            plan.push(DumpPlan {
                name: chunk_fn_name(t),
                crate_name: "planck_effect",
                size: 256,
            });
        } else if t.starts_with("Eval vm_compute in (length all_rows)") {
            plan.push(DumpPlan {
                name: String::from("<length>"),
                crate_name: "planck_effect",
                size: 0,
            });
        } else if t.starts_with("Eval vm_compute in (") && t.ends_with("_byte_table).") {
            let name = t
                .trim_start_matches("Eval vm_compute in (")
                .trim_end_matches("_byte_table).")
                .to_string();
            plan.push(DumpPlan {
                name,
                crate_name: "planck_charclass",
                size: 256,
            });
        } else if t.starts_with("Eval vm_compute in (map opid_index all_opids)") {
            plan.push(DumpPlan {
                name: String::from("opid_index"),
                crate_name: "planck_operator",
                size: 44,
            });
        } else if t.starts_with("Eval vm_compute in (map precedence all_opids)") {
            plan.push(DumpPlan {
                name: String::from("precedence"),
                crate_name: "planck_operator",
                size: 44,
            });
        } else if t
            .starts_with("Eval vm_compute in (map (fun o => assoc_ord (associativity o)) all_opids)")
        {
            plan.push(DumpPlan {
                name: String::from("assoc"),
                crate_name: "planck_operator",
                size: 44,
            });
        } else if t.starts_with("Eval vm_compute in (map (fun o => arity_ord (arity_of o)) all_opids)")
        {
            plan.push(DumpPlan {
                name: String::from("arity"),
                crate_name: "planck_operator",
                size: 44,
            });
        } else if t
            .starts_with("Eval vm_compute in (map (fun o => arity_count (arity_of o)) all_opids)")
        {
            plan.push(DumpPlan {
                name: String::from("arity_count"),
                crate_name: "planck_operator",
                size: 44,
            });
        } else if t.starts_with("Eval vm_compute in (map (fun o => b2n (overloadable o)) all_opids)")
        {
            plan.push(DumpPlan {
                name: String::from("overloadable"),
                crate_name: "planck_operator",
                size: 44,
            });
        } else if t
            .starts_with("Eval vm_compute in (map (fun o => overflow_ord (overflow_of o)) all_opids)")
        {
            plan.push(DumpPlan {
                name: String::from("overflow"),
                crate_name: "planck_operator",
                size: 44,
            });
        } else if t.starts_with("Eval vm_compute in (map row_precedence operator_table_sorted)") {
            plan.push(DumpPlan {
                name: String::from("tbl_precedence"),
                crate_name: "planck_operator",
                size: 44,
            });
        } else if t
            .starts_with("Eval vm_compute in (map (fun r => assoc_ord (row_assoc r)) operator_table_sorted)")
        {
            plan.push(DumpPlan {
                name: String::from("tbl_assoc"),
                crate_name: "planck_operator",
                size: 44,
            });
        } else if t
            .starts_with("Eval vm_compute in (map (fun r => arity_ord (row_arity r)) operator_table_sorted)")
        {
            plan.push(DumpPlan {
                name: String::from("tbl_arity"),
                crate_name: "planck_operator",
                size: 44,
            });
        } else if t
            .starts_with("Eval vm_compute in (map (fun r => b2n (row_overloadable r)) operator_table_sorted)")
        {
            plan.push(DumpPlan {
                name: String::from("tbl_overloadable"),
                crate_name: "planck_operator",
                size: 44,
            });
        } else if t
            .starts_with("Eval vm_compute in (map (fun r => overflow_ord (row_overflow r)) operator_table_sorted)")
        {
            plan.push(DumpPlan {
                name: String::from("tbl_overflow"),
                crate_name: "planck_operator",
                size: 44,
            });
        } else if t.starts_with("Eval vm_compute in (key_eq_table)") {
            plan.push(DumpPlan {
                name: String::from("key_eq"),
                crate_name: "planck_operator",
                size: 1_936,
            });
        } else if t.starts_with("Eval vm_compute in (key_lt_table)") {
            plan.push(DumpPlan {
                name: String::from("key_lt"),
                crate_name: "planck_operator",
                size: 1_936,
            });
        } else if t.starts_with("Eval vm_compute in (precedence_compare_table)") {
            plan.push(DumpPlan {
                name: String::from("precedence_compare"),
                crate_name: "planck_operator",
                size: 1_936,
            });
        } else if t.starts_with("Eval vm_compute in (lookup_sweep_table)") {
            plan.push(DumpPlan {
                name: String::from("lookup_sweep"),
                crate_name: "planck_operator",
                size: 16_563,
            });
        }
    }
    plan
}

pub(crate) fn chunk_fn_name(t: &str) -> String {
    let marker = if t.contains("row_index (") {
        "row_index ("
    } else {
        "b2n ("
    };
    let rest = t.split(marker).nth(1).unwrap_or("");
    rest.split(|c: char| c == ' ' || c == '(')
        .next()
        .unwrap_or("")
        .to_string()
}
