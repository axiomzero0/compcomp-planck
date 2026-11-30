# Planck subset report — the OB-DR-2 artifact (rocq/subset-report.md)

CEP:FILE: rocq/subset-report.md
CEP:WHAT: The subset report demanded verbatim by OB-DR-2 (CEP-DR-01 §5): the enumeration of the Planck 0.1 surface constructs that the MetaRocq/ConCert Peregrine frontend accepts, one row per Volume 02 production, with every construct outside that subset named as a refinement gap carrying the defined fallback (the hand-written `math/` kernel, TRUST-BOUNDARY layer III); it also records the pinned Peregrine revisions and the dated 2026-12-01 re-grounding of PF-1..PF-5.
CEP:WHY: CEP-DR-01 §6 gates the Peregrine pin on this report ("revision pinned when the feasibility study lands (`rocq/subset-report.md` prerequisite)") and DR-5.1 sequences OB-DR-2 ahead of OB-DR-3 ("2 gates 3 — no subset, no equivalence claim"); without the report the toolchain table's Peregrine row has no evidence basis and the refinement-gap inventory required by section 54.2.2 of standards.md cannot exist.
CEP:STATUS: complete — the enumeration and the pin are complete as of 2026-12-01; this report makes NO verified-extraction claim: DR-5.1 keeps the Peregrine row at "extraction candidate, untrusted" until OB-DR-1..4 are discharged, and the qualified extraction lane remains planck-extractor per DR-8.
CEP:FAILURE: A Planck construct claimed here as frontend-accepted without a grounded source (the pinned site/repo facts of §3–§5) is a defect; a construct outside the accepted subset without a named refinement gap and fallback is a defect; any statement in this report that relaxes an OB-DR gate or claims Peregrine-Rust output is verified is non-conforming (CEP-DR-01 CEP:FAILURE, by the letter).
CEP:ASSUMES: CEP-DR-01 §1–§8 (DR-5.1 sequencing, §6 pin policy, §8 extraction discipline); Volume 02 (edition P1 productions, byte-for-byte); SPEC-INDEX §4 (methods) and §9; TRUST-BOUNDARY.md; the Peregrine site https://peregrine-project.github.io/ as fetched 2026-12-01 ("Last updated: November 23, 2026") and the three pinned repositories of §2, cloned and hash-recorded on 2026-12-01.
CEP:COST: document; the study cost is the site/repo grounding of §2–§5 plus the 46-row enumeration of §6; downstream cost is the open OB-DR-1/3/4 set.
CEP:EVIDENCE: the pinned revisions of §2 (commit hashes recorded from the clones); the site quotes of §3 (fetched 2026-12-01); the repo-grounded quotes of §4–§5 (doc/backends.md, README.md, theories/backends/RustBackend.v at the pinned revision); the 46-row table of §6 keyed to Volume 02 section numbers; CEP-DR-01 §5 (the OB rows) and §6 (the pin row amended by this report).
CEP:SECURITY: repository-trusted inputs and public third-party sources; no secrets.

---

## 1. The letter of OB-DR-2

OB-DR-2 (CEP-DR-01 §5, verbatim): "Verify the supported language subset: enumerate the Planck 0.1 surface constructs that the MetaRocq/ConCert frontend accepts; every Planck construct outside that subset is a named refinement gap with the defined fallback (hand-written `math/` kernel). Produce `rocq/subset-report.md` with one row per Volume 02 production."

Reading, by the letter:

1. The frontend of record is the Peregrine Rocq frontend: MetaRocq's verified erasure of Gallina terms to λ□ (README.md of the pinned peregrine-tool: "Its frontends erase Rocq, Agda and Lean programs to λ□ (LambdaBox), the untyped lambda calculus of MetaRocq's verified erasure"), with the ConCert route named alongside it in the site's frontend table ("Based on: MetaRocq, ConCert").
2. "Planck 0.1 surface constructs" = the productions of Volume 02 (edition P1). The enumeration is keyed one-to-one to Volume 02's own section numbering (§6 below), so "one row per production" is checkable mechanically against the volume's table of contents.
3. "Accepted" means: there is a Gallina term shape that carries the construct's semantics through the verified erasure into λ□/λ□ᵀ. A construct whose semantics have no such term shape (mutation, layout, effects, async, unsafe, asm, macros, traits/coherence) is NOT accepted, and is a named refinement gap with the defined fallback.
4. The defined fallback is exactly the one TRUST-BOUNDARY.md already declares: the hand-written `math/` kernel, verification scaffolding that is never shipped as compiler implementation, superseded per-domain by extraction as DO-1..DO-3 progress.
5. This report produces the enumeration; it does NOT discharge OB-DR-1 (extractor correctness for the pinned revision), OB-DR-3 (generated-Rust semantics), or OB-DR-4 (rustc assumptions). Per DR-5.1 those stay open, and no extraction output of the Peregrine lane may be trusted or shipped on this report's basis.

## 2. The pinned revisions (the feasibility study's pin, CEP-DR-01 §6 prerequisite)

Pinned 2026-12-01 by anonymous clone and `git rev-parse HEAD`; the clones live outside the repository (`/home/z/my-project/peregrine-tool`, `/home/z/my-project/rocq-typed-extraction`, `/home/z/my-project/ConCert`), mirroring the MATP pin pattern; the pin record is the revision hashes below.

| Component | Revision | Commit date | Role in the Rust route |
| --------- | -------- | ----------- | ---------------------- |
| peregrine-tool | `386251fedf5f6f2361a903fc2fde58e3afaedbf2` | 2026-11-23 | frontends' host, the λ□ middle end, all backends (site: "All backends are part of peregrine-tool"); MIT license |
| rocq-typed-extraction | `407ab69c239b780715143b98c4d1ec28969250a1` | 2026-11-11 | the typed Rust/Elm backend (doc/backends.md §Rust: "The backend is located in `peregrine-project/rocq-typed-extraction`"); `theories/backends/RustBackend.v` of peregrine-tool imports its `TypedExtraction` library |
| ConCert | `35309e54f825e73440d1b167233fae8768021b5c` | 2026-08-13 | the frontend's second basis and the original Rust-emitting line (site frontend table: Rocq "Based on: MetaRocq, ConCert") |

Build prerequisites of the pinned tool (README.md): OCaml 4.14 + opam (`rocq-peregrine.opam`, dune). Generated Rust depends on `bumpalo` v3 or later (doc/backends.md §Rust). These prerequisites are recorded, not yet exercised: building and running the pinned tool against Planck kernels is OB-DR-1/OB-DR-3 work, not feasibility-study work.

## 3. Re-grounding of PF-1..PF-5 (2026-12-01; site drift recorded, never silently rewritten)

The PF facts of CEP-DR-01 §3 were grounded 2026-11-19. The site changed since ("Last updated: November 23, 2026"). The 2026-12-01 re-grounding, with both generations on record:

- PF-1 (2026-12-01, unchanged in substance): "The Peregrine Project provides a unified middle-end for code generation from proof assistants … based on an intermediate language called lambda box"; "The middle end is verified in the Rocq proof assistant, and some of the frontends and backends are"; the middle end "includes verified optimization passes, such as inlining, constant lifting, and unboxing."
- PF-2 (amended): the frontend table now marks the Rocq frontend **verified** (based on MetaRocq, ConCert); Agda unverified; Lean partially verified. The pinned repo's README names the mechanism precisely: "verified erasure (MetaRocq)", typed λ□ᵀ output. The 2026-11-19 record ("Frontend support: Agda, Lean, Rocq (via MetaRocq and ConCert)") named no verification marks; the strengthened Rocq-frontend mark strengthens, never relaxes, the gates.
- PF-3 (amended): the backend inventory is now C, WebAssembly, LLVM, OCaml, CakeML, Rust, Elm, Lean, F#, Koka (site prose and backend table). The 2026-11-19 record listed CakeML; C via CertiCoq; Rust via ConCert; OCaml; Wasm.
- PF-4 (amended, and tightened by the repo): the site marks Wasm, LLVM, OCaml, CakeML **verified**; C, Elm, Rust **partially verified**. The repo's own backend table (doc/backends.md, pinned) is more specific for Rust and is the binding grounding: Rust — Source: "typed (untyped: experimental)", Verified: **✗**, Verified printer: **✗**. The two ✗ are the honest leg-level verdict: no end-to-end correctness theorem covers the emitted Rust.
- PF-5 (conclusion, unchanged in force): the Rust output route remains the least-verified leg of the adopted chain — the site's "partially verified" for Rust reflects the verified middle end and the number-coherence results (RustMixedCoherence.v, RustHybridCoherence.v "prove … that they agree with the Rocq definitions; it says nothing about the emitted Rust", and "The remapped operations are hand-written Rust strings; nothing about them is verified"), while the backend table's Verified ✗ stands. OB-DR-1..4 gate exactly this gap. The untyped-input path additionally rests on Hindley-Milner annotations that are "unverified" (doc/backends.md; postponed work tracked in peregrine-tool issue #79).

Drift note: where the 2026-11-19 record said the Rust backend is "NOT marked verified" and the 2026-12-01 site says "partially verified", both wordings are preserved here; the binding verdict for gating purposes is the repo-level Verified ✗, which is stricter. No gate is relaxed by the drift.

## 4. The frontend basis (what the MetaRocq/ConCert route accepts)

Grounded statements used by the §6 verdicts:

- F-1: the frontend input is Gallina source, compiled by `rocq` with the Peregrine plugin (README frontends table), erased by MetaRocq's verified erasure to λ□, with typed λ□ᵀ available to typed backends.
- F-2: accepted term shapes are the Gallina computational core: total definitions and (guard-checked) structural fixpoints, closed inductive data (including records as one-constructor inductives), constructor application, `match` over inductives, `let`, `if` over bool, higher-order `fun` abstractions, and the standard/library data the tool itself uses (RustBackend.v imports MetaRocq's `bytestring`).
- F-3: NOT expressible as Gallina terms, hence not accepted: in-place mutation and mutable references; memory layout/ABI; effects as an execution concept (the Planck effect ROW is finite boolean data and IS expressible — it is already extracted); async/concurrency scheduling; unsafe operations; inline assembly; macros as syntax; traits, impls, and coherence; lifetime annotations; custom enum discriminants.
- F-4: name handling on the route is verified where the route touches it: the middle end carries NameSanitize.v with NameSanitizeCorrect.v (pinned tree) — grounding for identifier hygiene claims only.
- F-5: the planck-extractor lane (DR-8) is a DIFFERENT instrument from this frontend and stays the only qualified extraction lane (DR-8.6); the §6 "lane" column refers to it.

## 5. The Rust-leg basis (repo-grounded verification status at the pin)

Grounded statements used by the §6 verdicts:

- R-1: the Rust backend emits surface Rust from typed λ□ᵀ; untyped input is accepted experimentally via Hindley-Milner annotation whose "annotations themselves are unverified" (doc/backends.md; issue #79).
- R-2: the backend table marks Rust Verified ✗ and Verified printer ✗; readable source-level output; "Bump allocator, no GC" (generated Rust depends on bumpalo v3+).
- R-3: numeric representations: `peano` (default, no remaps), `gmp`, `i64` ("native i64 arithmetic, overflow not checked … panics in a debug build and wraps around in a release build"), `mixed`, `mixed-narrow`, `hybrid`; the remapped operations "are hand-written Rust strings; nothing about them is verified"; the coherence theorems "say nothing about the emitted Rust".
- R-4: HM inference on untyped input rejects, with a named message: dependent elimination, type-level computation, one inductive at two incompatible field types, use before declaration, "unsupported term forms such as primitives"; let-bound fixpoints are not generalized; axioms get type `forall a. a`.
- R-5: Planck 0.1's execution semantics (Volume 07) are not Gallina terms; the route accepts only the pure functional core. This is the structural reason most §6 rows are refinement gaps rather than frontend rejections of detail.
- R-6: the typed printer rejects Rocq primitive types outright (`printer_fail "Cannot handle Rocq primitive types yet"` in rocq-typed-extraction's RustExtract.v at the pinned revision) — the strongest grounding for the float/primitive N verdicts.

## 6. One row per Volume 02 production (the OB-DR-2 enumeration)

Verdict vocabulary. Frontend: **A** = accepted (a Gallina term shape carries the construct's semantics, F-1/F-2); **P** = partially accepted (a named sub-form is accepted, the rest is a gap — the gap names follow); **N** = not accepted (F-3). Lane: **NOW** = the semantic kernel is extractable today under the pinned subset (v1 per DR-8.1 for the effect lane, v2 per DR-8.8 for the byte/integer foundation domains); **EXT** = representable, requires a DR-8.8 subset-extension record BEFORE any extraction (never hand-written); **GAP** = refinement gap, defined fallback = the hand-written `math/` kernel per TRUST-BOUNDARY layer III (never shipped), pending OB-DR discharge or the DO-phase compiler-stage work that owns the construct. Where Volume 02 defines no EBNF production (rules, inventories), the row says so — the volume's every section is accounted for.

### 6.1 Lexical layer (Volume 02 §2.1–§2.2)

| Volume 02 § | Production / content | Frontend | Rust leg | Planck disposition |
| ----------- | -------------------- | -------- | -------- | ------------------ |
| §2.1.1–§2.1.9 | source-file rules (encoding, BOM, line endings, locations, tabs, inclusion) — rules, no EBNF | N (compiler input framing, F-5) | n/a | GAP (compiler-stage: frontend pipeline owns decoding; kernels: token domain, round-8 candidate for the pure byte rules) |
| §2.2.0 | pinned character-class predicates (13 byte→bool tables) | A (boolean tables are Gallina data, F-2) | trivial | **NOW — already extracted and DIF-qualified (round 6: `planck_charclass`, 256-byte three-way DIF)** |
| §2.2.1 | `Identifier = IDENT_START IDENT_CONT*` | A (as byte-level functions) | trivial | EXT (token domain; scheduled round 8) |
| §2.2.2–§2.2.3 | Unicode-identifier policy; byte-equality normalization — rules, no EBNF | A (byte equality is Gallina equality) | trivial | EXT (token domain, round 8) |
| §2.2.4–§2.2.6 | keyword sets (41 + 13), no context sensitivity — inventories, no EBNF | A (string lists, F-2) | trivial | EXT (token domain, round 8) |
| §2.2.7 | `IntegerLiteral` (+ radix prefixes, suffix table) | A (nat literals; see R-3 number configs) | i64 overflow unchecked (R-3) | EXT (token domain; value space §2.3.1–§2.3.3 = EXT; round 8) |
| §2.2.8–§2.2.9 | `FloatLiteral`, suffix constraints | N (no Gallina float in the erasure path; no float remap exists, R-3; the typed printer rejects Rocq primitive types outright, R-6) | none | GAP (float semantics = Volume 02 §2.3.4–§2.3.5; fallback `math/`; the eventual compiler float machinery is backend-stage) |
| §2.2.10 | `CharLiteral`, `ByteCharLiteral` | P (ASCII/byte chars as nat/byte data; full Unicode scalars as nat up to 0x10FFFF) | bytestring-based (F-2) | EXT (byte chars NOW-adjacent under v2's byte domain; full scalars need an EXT record) |
| §2.2.11–§2.2.13 | `StringLiteral`, `ByteString`, `RawString`, `RawByteString` | P (contents as byte lists/bytestring; scanning rules are byte functions) | bytestring-based | EXT (scanning kernels = token domain, round 8; UTF-8 validation §2.3.8 = EXT over byte arrays) |
| §2.2.14 | the escape table (9 forms) | A (a pure table over bytes) | trivial | EXT (EXH-able small domain, round 8) |
| §2.2.15–§2.2.16 | `LineComment`, `BlockComment` (nesting), doc-comment equivalence | A (scanning = byte functions) | trivial | EXT (token domain, round 8) |
| §2.2.17 | `OuterAttr`, `InnerAttr`, `AttrItem`, `AttrPath`, `AttrInput` | N (attributes are compiler metadata, no term, F-3) | n/a | GAP (Volume 10 owns semantics; fallback `math/`; compiler-stage) |
| §2.2.18 | punctuation inventory — inventory, no EBNF | A (as data) | trivial | EXT (token domain, round 8) |
| §2.2.19 | operator inventory = the 44-row table of §2.4.1 | A (pure tabular data) | trivial | **NOW — already extracted and DIF-qualified (round 6: `planck_operator`, 44 rows, 1936 pairs, 16,563-key sweep)** |
| §2.2.20–§2.2.21 | delimiters, tokenization precedence (9 rules) — rules, no EBNF | A (byte functions + tables) | trivial | EXT (token domain, round 8; G14 determinism is EXH-able) |

### 6.2 Literal semantics and operator specification (Volume 02 §2.3–§2.4)

| Volume 02 § | Content | Frontend | Rust leg | Planck disposition |
| ----------- | ------- | -------- | -------- | ------------------ |
| §2.3.1–§2.3.3 | integer interpretation, arbitrary precision, range checking | A (nat arithmetic; R-3 configs) | i64 path unchecked (R-3) | EXT (round 8; saturating mappings already pinned in v2.8) |
| §2.3.4–§2.3.5 | float rounding, NaN/inf | N (no float route; primitives rejected outright, R-6) | none | GAP (fallback `math/`) |
| §2.3.6–§2.3.9 | char validity, scalar values, UTF-8 validation, byte ranges | P (byte/nat encodable) | bytestring-based | EXT (round 8+) |
| §2.3.10–§2.3.11 | compile-time literal evaluation, diagnostics | A (total functions over the above) | trivial | EXT (round 8+) |
| §2.4.1 | the 44-row operator table (pinned columns) | A | trivial | **NOW (round 6)** |
| §2.4.2–§2.4.3 | operand/result types, evaluation order | P (typing is compiler-stage; order = data) | n/a | GAP for the typing rules (Volume 04 owns; fallback `math/`); order table EXT |
| §2.4.4 | overflow semantics and panic behavior | N (Gallina is total; panic is a runtime concept) | i64 path: panic/wrap (R-3) | GAP (the PANIC ATOM is pinned row data — already extracted; the runtime bridge is compiler-stage; fallback `math/`) |
| §2.4.5 | effects and constant evaluation | P (effect ROWS are 8-bit boolean data — extracted; const-eval is a total function — EXT) | n/a | **NOW for the row algebra (rounds 4–5); EXT for const-eval** |
| §2.4.6–§2.4.7 | IR lowering, cast semantics (`as`) | P (lowering is compiler-stage; casts are total functions) | n/a | GAP for lowering (Volume 13); EXT for the cast table (round 8+) |

### 6.3 Grammar (Volume 02 §2.5)

| Volume 02 § | Production(s) | Frontend | Rust leg | Planck disposition |
| ----------- | ------------- | -------- | -------- | ------------------ |
| §2.5.1 | `CompilationUnit` | N (the route compiles one proof file's definitions; a crate unit is compiler framing) | n/a | GAP (compiler-stage, DO-2/DO-3) |
| §2.5.2 | `ModItem` | N (Planck module-file loading, Volume 03 §4.1, has no Gallina counterpart) | n/a | GAP (module resolution kernel = `math/`, graph-math adjacent) |
| §2.5.3 | `Item`, `Vis`, `UseItem`/`UseTree`, `ConstItem`, `StaticItem`, `TypeAliasItem`, `ExternBlockItem`, `ExternItem` | P (`ConstItem` ≈ Gallina Definition — accepted; `static`/`extern`/visibility/uses are storage and name-resolution constructs, F-3) | extern/ABI n/a | EXT for const-value kernels; GAP for static/extern/use (Volume 03; fallback `math/`) |
| §2.5.4 | `GenericParams`, `GenericParam`, `WhereClause` | P (type parameters accepted — R-4/Rust doc "Only type parameters become type parameters of the output"; lifetime params and bounds have no term) | lifetimes dropped | GAP for lifetime params (Volume 04); EXT for parametric value kernels |
| §2.5.5 | `Type` and its 11 alternatives | P: PrimType bool accepted (bool remap, R-3); integers via number configs; tuples accepted; arrays/slices as lists (representation semantics differ — the contiguity/layout claim is a gap); fn-ptrs as first-class functions (accepted by erasure); refs/ptrs `N` (F-3); NeverType as False-elimination (accepted in principle); PathType/UnitType accepted | per R-1/R-2 | EXT for the data kernels; GAP for refs/ptrs/layout (Volume 05; fallback `math/`) |
| §2.5.6 | `FnItem`, `FnParams`, `Param` (receivers) | P (plain total fns and structural/fuel fixpoints are the route's core case, F-2; `self`/receiver sugar and trait bounds are compiler-stage) | verified-erasure core | **NOW for pure-function kernels (v1/v2 lanes, rounds 4–6); GAP for receivers/bounds** |
| §2.5.7 | `StructItem`, `StructFields`, `TupleFields` | P (records = one-constructor inductives, HM reconstructs signatures, R-4; LAYOUT/repr has no term) | bumpalo allocation (R-2) | EXT for record/constructor kernels; GAP for layout (Volume 05, fallback `math/`) |
| §2.5.8 | `EnumItem`, `EnumVariant` | P (closed parameterless enums accepted — exactly the v2.4 shape; custom discriminant `= Expr` has no Gallina counterpart; HM rejects one inductive at two incompatible field types, R-4) | enums emit (v2.8 mapping precedent) | **NOW for closed enums (round 6); GAP for discriminants (Volume 03 §3.3.9, fallback `math/`)** |
| §2.5.9 | `UnionItem` | N (no Gallina counterpart, F-3) | n/a | GAP (Volume 03 §3.3.10; fallback `math/`) |
| §2.5.10 | `TraitItem`, `TraitAssocItem` | N (no typeclass notion in erasure, F-3) | n/a | GAP (Volume 04 type system = compiler-stage; the checker's own kernels are DO-phase work) |
| §2.5.11 | `ImplItem`, `ImplAssocItem` | N (coherence/dispatch, F-3) | n/a | GAP (Volume 03 §3.3.12/§3.3.20) |
| §2.5.12 | attribute feature template (no new EBNF; §2.2.17 productions) | N | n/a | GAP (Volume 10; same as §2.2.17 row) |
| §2.5.13 | `Statement`, `LetStatement`, `ExpressionStatement`, `ExprWithBlock` | P (`let` and sequencing accepted — v2.13 precedent; assignment statements are mutation, F-3) | n/a | **NOW for let/sequencing; GAP for assignment (Volume 06 ownership machinery; fallback `math/`)** |
| §2.5.14 | the expression hierarchy (`Expression` … `ExprAtom`, ~20 productions) | P: arithmetic/comparison/logic over pinned domains accepted (v2.2/v2.8); `if`/`match`/blocks accepted (v2.3/v2.5); calls/field/tuple-index accepted; `?` on Result accepted in principle (Result IS the v2.14 pinned shape); while/loop/for express only as structural recursion (labeled break/continue and divergence semantics are compiler-stage); index OOB-panic semantics, `ExprAssign` mutation, `*`/`&`, ranges (data — EXT), casts (EXT) split as named gaps | per R-1–R-4 | **NOW for the pinned domains; EXT for range/cast tables; GAP for mutation/address/control-divergence semantics (Volumes 05–07, fallback `math/`)** |
| §2.5.15 | the pattern hierarchy (`Pattern` … `SlicePattern`) | P (closed exhaustive matches accepted — v2.5; or-patterns, literal/range patterns, slice patterns compile through a pattern-compilation kernel — EXT; ref patterns `N`; wildcard arms on closed domains are BANNED in the lane by v2.5 — a deliberate lane restriction stricter than the frontend) | v2.8 mapping | **NOW for closed matches; EXT for the pattern-compiler kernel; GAP for ref patterns (Volume 06)** |
| §2.5.16 | `ClosureExpr` | A (first-class `fun` erases, F-2) | higher-order values under bumpalo; rendering part of the open OB-DR-3 class — no verification claim | EXT (higher-order kernels; a DR-8.8 EXT record first) |
| §2.5.17 | `AsyncBlockExpr` (+ `async fn`) | N (scheduling/await is no Gallina term, F-3) | n/a | GAP (Volume 08; the `async` effect ATOM is pinned and already extracted; the runtime is compiler-stage; fallback `math/`) |
| §2.5.18 | `UnsafeBlockExpr` | N (F-3) | n/a | GAP (Volume 01 §1.3.10; `unsafe` atom extracted as row data; operations backend-stage) |
| §2.5.19 | `AsmExpr` | N (F-3) | n/a | GAP (Volume 15 §22.4; machine backend; never kernel-extractable) |
| §2.5.20 | `MacroInvocation`, `MacroDefItem`, matcher/transcriber productions | N (macros are syntax-level, F-3) | n/a | GAP (Volume 09 §14.5; expansion machinery = compiler-stage verified-pass work; fallback `math/`) |
| §2.5.21 | error recovery (no new EBNF; sync sets) | N (parser behavior) | n/a | EXT (recovery is a total function into diagnostics + `recovered` parse — token/parse domain, round 8+; §2.5.21 guarantees no accepted syntax is produced) |
| §2.6.1–§2.6.12 | parsing behavior rules (ambiguity ties (a)–(j), generic-argument splitting, type/expression disambiguation, precedence parsing, trailing commas, semicolons, block expressions, recovery, malformed input, synchronization, incremental parsing, parser invariants) — behavior rules, no new EBNF | N (parser behavior) | n/a | EXT (each rule is a deterministic total function over token streams — the parser kernel's domain, round 8+; G14 determinism and the §2.6.12 invariants are EXH-able) |

Row count: 15 (§6.1) + 9 (§6.2) + 22 (§6.3) = 46 rows; every Volume 02 §2.2.x, §2.3.x, §2.4.x, §2.5.x, and §2.6.x section is accounted for exactly once (§2.1 included for completeness, marked rule-only).

## 7. The two-lane rule and what this report does NOT claim

1. The qualified extraction lane remains planck-extractor (DR-8.1, subsets v1/v2). This report changes nothing about that lane's gates; the Peregrine lane has produced NO code in this repository and none may be admitted before OB-DR-1..4 discharge (DR-5.1, DR-8.6).
2. The report makes no equivalence claim over any generated Rust (OB-DR-3 untouched) and no rustc-assumption record exists yet (OB-DR-4 untouched; `rocq/rustc-assumptions.md` remains a prerequisite artifact).
3. The EXT dispositions above are a work forecast, not permissions: each requires its own DR-8.8 subset-extension record BEFORE the first extraction of that domain (the VR-10(b) discipline), with fixtures and the DIF over the complete stated domain.
4. The GAP dispositions carry the OB-DR-2-defined fallback: the hand-written `math/` kernel of the owning volume, verification scaffolding that is never linked into a shipped compiler artifact (TRUST-BOUNDARY layer III), until superseded per-domain by qualified extraction.

## 8. OB-DR status after this report (honest bookkeeping)

| ID | Status at 2026-12-01 |
| -- | -------------------- |
| OB-DR-1 | open — the pinned revisions are recorded (§2); the middle end is verified per-pass (PF-1), the Rust backend is Verified ✗ (R-2), the remaps are unverified handwritten strings (R-3); no transformation-level correctness/bounding work for the Rust route has begun |
| OB-DR-2 | **DISCHARGED (round 7, 5/5 COMPLETE_AND_OPTIMAL — spec/VOTE-RECORD.md §10; VR-19)**: the report is produced (this artifact, 2026-12-01, 46 rows) and the five-vote acceptance bar is met; the discharge relaxes no gate (DR-5.1 unchanged) |
| OB-DR-3 | open — no Peregrine-lane output exists to DIF; the DIF method is operative only in the qualified lane (rounds 4–6 artifacts) |
| OB-DR-4 | open — `rocq/rustc-assumptions.md` does not exist; the deployment-layer rustc pin (1.100.0) is recorded in the extract/ trees |
| OB-DR-5 | open — unchanged; G18 independence stays dual-engine (Rocq kernel + MATP/Z3/EXH) |

CEP-DR-01 §6's Peregrine row condition ("revision pinned when the feasibility study lands (`rocq/subset-report.md` prerequisite)") is met by §2 of this report; the row amendment is recorded in CEP-DR-01 §6 in the same pass.

## 9. Next construction pass (recorded, per the DO order — nothing dropped)

1. DO-1 phase-1 continuation (round 8): bring the token domain (Volume 02 §2.2/§2.6 kernels: `math/crates/planck-token-math`) and then the ownership domain (Volume 06: `math/crates/planck-ownership-math`) under the round-6 discipline — proofs first under a DR-8.8 extension record written BEFORE the first extraction, extract/ crates, complete-domain DIF with the reference axis, MATP obligations with honest outcomes.
2. Then, per DR-5.1 sequencing, the OB-DR-1/OB-DR-3 work on the pinned Peregrine revisions (build the tool, run the pinned Rust backend on a bounded Planck-kernel sample, DIF against the qualified lane) — only after round 8 lands the remaining foundation domains.
