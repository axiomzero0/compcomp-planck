// CEP:FILE: tools/extractor/src/dif/runio.rs
// CEP:WHAT: Process capture primitives for the DIF run: run_capture, parse_nat_len, parse_list_nat (stdout dump parsing).
// CEP:WHY: The DIF consumes kernel vm_compute stdout; parsing is isolated here.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: dif PASS artifacts (parsed dump lengths recorded).
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none

use std::process::Command;

// ------- the DIF run -------

pub(crate) fn run_capture(cmd: &mut Command) -> (String, String, bool) {
    let out = cmd.output().expect("spawn");
    (
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
        out.status.success(),
    )
}

/// Parse the `= <n> : nat` enumeration-length dump from coqc stdout.
pub(crate) fn parse_nat_len(stdout: &str) -> Result<usize, String> {
    let mut rest = stdout;
    loop {
        match rest.find("= ") {
            None => return Err(String::from("no '= <n> : nat' dump found")),
            Some(p) => {
                let after = &rest[p + 2..];
                match after.find(" : nat") {
                    None => {
                        rest = after;
                        continue;
                    }
                    Some(q) => {
                        let body = after[..q].trim();
                        let v: usize = body
                            .parse()
                            .map_err(|_| format!("bad length token '{}'", body))?;
                        return Ok(v);
                    }
                }
            }
        }
    }
}

/// Parse the nth `= <expr> : list nat` vm_compute dump from coqc stdout.
pub(crate) fn parse_list_nat(stdout: &str, nth: usize) -> Result<Vec<usize>, String> {
    let mut found = Vec::new();
    let mut rest = stdout;
    loop {
        match rest.find("= ") {
            None => break,
            Some(p) => {
                let after = &rest[p + 2..];
                match after.find(" : list nat") {
                    None => break,
                    Some(q) => {
                        found.push(&after[..q]);
                        rest = &after[q + " : list nat".len()..];
                    }
                }
            }
        }
    }
    if nth >= found.len() {
        return Err(format!(
            "expected at least {} list dumps, found {}",
            nth + 1,
            found.len()
        ));
    }
    let body = found[nth].trim().to_string();
    let mut vals = Vec::new();
    if body.starts_with('[') && body.ends_with(']') {
        let inner = &body[1..body.len() - 1];
        for tok in inner.split(';') {
            let t = tok.trim();
            if t.is_empty() {
                continue;
            }
            let v: usize = t
                .parse()
                .map_err(|_| format!("bad integer token '{}' in dump {}", t, nth))?;
            vals.push(v);
        }
        return Ok(vals);
    }
    for tok in body.split("::") {
        let t = tok.trim();
        if t.is_empty() || t == "nil" || t == "[]" {
            continue;
        }
        let v: usize = t
            .parse()
            .map_err(|_| format!("bad integer token '{}' in dump {}", t, nth))?;
        vals.push(v);
    }
    Ok(vals)
}
