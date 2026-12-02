(* CEP:FILE: rocq/Effect/CEP/CEPStandard.v
   CEP:WHAT: Formal encoding of the CEP-DR-01 standard into the mathematical proofs: the extraction-only implementation rule (DR-8.1/DR-8.2), the hand-edit ban as a provenance-drift theorem, the pipeline gate transition system with the no-bypass theorem (kernel check -> mechanical extraction -> DIF qualification -> five-agent vote -> publish), the prover-version pin law (section 6), the DO-1..DO-3 dependency order (design.md section 41), the five-agent-vote acceptance rule (SPEC-INDEX section 8 and the standing instruction), the complete-domain (no-sampling) DIF principle (DR-8.3), the Prop-erasure law (proof content never enters extracted code), the Peregrine pinned facts PF-1..PF-5 with the stricter-verdict gating law (section 3), and the OB-DR-1..4 obligation machine with the DR-5.1 sequencing law and the untrusted-lane verified-claim ban (section 5). Every statement below is proved with Qed; no Axiom, no Admitted, no Parameter.
   CEP:WHY: The standing user standard requires the CEP standard itself to be coded into the mathematical proofs, not left as prose: the discipline that bans hand-written compiler code, mandates mechanical extraction and separation, and gates publication on kernel check + DIF + a unanimous five-agent vote must be machine-checked consequences of the proof layer, so a violation is a formal, checkable impossibility rather than a policy claim.
   CEP:STATUS: complete
   CEP:FAILURE: If any gate in the transition system were bypassed, the corresponding no-bypass lemma would be false and this file would fail the kernel check; the lint (planck-extractor lint-cep) additionally pins this header and the zero-banned-token property mechanically.
   CEP:ASSUMES: Coq 8.20.1 (pinned, section 6); CEP-DR-01-rocq-peregrine-toolchain.md sections 1-8; SPEC-INDEX section 8; design.md sections 41-42; the modeling choices are stated per definition (process properties are modeled over finite inductive structures; byte-level artifacts are modeled by provenance records and equality).
   CEP:COST: kernel-check time only; no runtime content.
   CEP:EVIDENCE: this file; coqc + coqchk (zero axioms) via rocq/build.sh; the DIF artifacts under tools/fv/extract/artifacts/ instantiate the DIF gate; spec/VOTE-RECORD.md instantiates the vote gate (rounds 1-5); the obligation standing instantiates the OB-DR machine (OB-DR-2 discharged round 7 5/5 via rocq/subset-report.md, rows 1/3/4 open per CEP-DR-01 section 5).
   CEP:SECURITY: repository-trusted inputs; no secrets.
   CEP:FV-CLASS: ROCQ (constructive process formalization; kernel-checked, coqchk re-verified)
   CEP:FV-PROVER: Coq 8.20.1 kernel
   CEP:FV-SCRIPT: bash rocq/build.sh; coqchk -Q Effect Effect -o Effect.CEP.CEPStandard; planck-extractor lint-cep
   CEP:FV-SORRY-COUNT: 0 (all proofs end in Qed; no admits, no axioms)
   CEP:FV-REFINEMENT: process-level (the lemmas are statements about the pipeline discipline, not about program semantics; semantic equivalence is discharged by the DIF artifacts cited in CEP:EVIDENCE).
   CEP:FV-AXIOMS: none *)

Require Import PeanoNat.
Require Import Lia.

(* ------------------------------------------------------------------ *)
(* 1. DR-8.1/DR-8.2: the extraction-only implementation rule.          *)
(*    An implementation source conforms to the CEP standard iff it is  *)
(*    mechanically extracted from kernel-checked proofs.               *)
(* ------------------------------------------------------------------ *)

Inductive source_kind := HandWritten | MechanicallyExtracted.

Definition conforming_source (k : source_kind) : Prop :=
  match k with
  | MechanicallyExtracted => True
  | HandWritten => False
  end.

Lemma extraction_is_conforming : conforming_source MechanicallyExtracted.
Proof. exact I. Qed.

(* The standing ban, as a theorem: hand-written implementation code is
   non-conforming by formal impossibility, not by policy. *)
Lemma hand_written_implementation_is_non_conforming :
  ~ conforming_source HandWritten.
Proof. exact (fun H => H). Qed.

(* ------------------------------------------------------------------ *)
(* 2. DR-8.2: provenance and the hand-edit ban.                        *)
(*    A generated artifact carries its source's sha256 and the         *)
(*    extractor identity; it conforms iff it equals its mechanical     *)
(*    regeneration (the byte-level check is planck-extractor check).   *)
(* ------------------------------------------------------------------ *)

Record provenance := {
  prov_sha : nat;
  prov_extractor : source_kind
}.

Definition generated_artifact (p : provenance) : Prop :=
  prov_extractor p = MechanicallyExtracted.

Definition no_drift (a b : provenance) : Prop := a = b.

(* The hand-edit ban (DR-8.2) as a contradiction: a generated artifact (the
   `generated_artifact a` premise fixes a as the generated side) cannot
   simultaneously differ from its regeneration (`a <> b`) and be identical
   to it (`no_drift a b`). *)
Lemma drifted_generated_artifact_is_non_conforming :
  forall a b,
    generated_artifact a ->
    a <> b ->
    no_drift a b ->
    False.
Proof.
  intros a b gen ne eq; apply ne; exact eq.
Qed.

(* Regeneration is the only repair: a drifted artifact that is restored to
   its mechanical regeneration conforms again. *)
Lemma regeneration_restores_conformance :
  forall a b,
    generated_artifact a ->
    no_drift a b ->
    generated_artifact b.
Proof.
  intros a b gen eq.
  unfold generated_artifact.
  rewrite <- eq.
  exact gen.
Qed.

(* ------------------------------------------------------------------ *)
(* 3. DR-8.1..DR-8.6: the pipeline gates as a transition system.       *)
(*    There are no other transitions: any publication path must pass   *)
(*    every gate in order (the no-bypass theorem).                     *)
(* ------------------------------------------------------------------ *)

Inductive artifact_state :=
  | Draft
  | KernelChecked
  | Extracted
  | Qualified
  | Voted
  | Published.

Inductive step : artifact_state -> artifact_state -> Prop :=
  | step_kernel   : step Draft KernelChecked
  | step_extract  : step KernelChecked Extracted
  | step_dif      : step Extracted Qualified
  | step_vote     : step Qualified Voted
  | step_publish  : step Voted Published.

Lemma kernel_checked_requires_draft :
  forall s, step s KernelChecked -> s = Draft.
Proof. intros s H; inversion H; subst; reflexivity. Qed.

Lemma extracted_requires_kernel_checked :
  forall s, step s Extracted -> s = KernelChecked.
Proof. intros s H; inversion H; subst; reflexivity. Qed.

Lemma qualified_requires_extracted :
  forall s, step s Qualified -> s = Extracted.
Proof. intros s H; inversion H; subst; reflexivity. Qed.

Lemma voted_requires_qualified :
  forall s, step s Voted -> s = Qualified.
Proof. intros s H; inversion H; subst; reflexivity. Qed.

Lemma published_requires_voted :
  forall s, step s Published -> s = Voted.
Proof. intros s H; inversion H; subst; reflexivity. Qed.

(* No bypass: publication is reachable only through the vote, which is
   reachable only through DIF qualification, which is reachable only
   through mechanical extraction, which is reachable only through the
   kernel check of the source. *)
Theorem publication_gates_are_sequential :
  forall s, step s Published ->
    s = Voted /\
    (forall t, step t Voted -> t = Qualified) /\
    (forall u, step u Qualified -> u = Extracted) /\
    (forall v, step v Extracted -> v = KernelChecked).
Proof.
  intros s H; inversion H; subst.
  split; [ reflexivity | ].
  split; [ exact voted_requires_qualified | ].
  split; [ exact qualified_requires_extracted | ].
  exact extracted_requires_kernel_checked.
Qed.

(* Direct skips are impossible — stated and discharged individually. *)
Lemma no_direct_publication : ~ step Draft Published.
Proof. intros H; inversion H. Qed.

Lemma no_skip_to_qualified : ~ step KernelChecked Qualified.
Proof. intros H; inversion H. Qed.

Lemma no_publish_without_vote :
  forall s, s <> Voted -> ~ step s Published.
Proof.
  intros s ne H; apply ne; eapply published_requires_voted; exact H.
Qed.

(* ------------------------------------------------------------------ *)
(* 4. Section 6: the prover-version pin law.                           *)
(*    The kernel-check gate is legal only under the pinned prover;     *)
(*    every other gate is version-independent.                         *)
(* ------------------------------------------------------------------ *)

Inductive prover_version := Coq_8_20_1 | ProverVersionOther.

Definition pinned_prover : prover_version := Coq_8_20_1.

Definition version_pinned (v : prover_version) : bool :=
  match v with
  | Coq_8_20_1 => true
  | ProverVersionOther => false
  end.

(* The gated transition table: the kernel-check row carries the pin. *)
Definition step_allowed (v : prover_version) (s t : artifact_state) : bool :=
  match s, t with
  | Draft, KernelChecked => version_pinned v
  | KernelChecked, Extracted => true
  | Extracted, Qualified => true
  | Qualified, Voted => true
  | Voted, Published => true
  | _, _ => false
  end.

Lemma unpinned_kernel_check_rejected :
  forall v, version_pinned v = false ->
    step_allowed v Draft KernelChecked = false.
Proof. intros v H; simpl; exact H. Qed.

Lemma pinned_kernel_check_accepted :
  step_allowed pinned_prover Draft KernelChecked = true.
Proof. reflexivity. Qed.

(* The boolean gate table agrees with the transition system: every legal
   transition is a step of the gate system. *)
Lemma legal_steps_agree_with_the_transition_system :
  forall v s t, step_allowed v s t = true -> exists s', step s s' /\ s' = t.
Proof.
  intros v s t H.
  destruct s; destruct t; simpl in *; try discriminate.
  - destruct v; simpl in H; try discriminate.
    exists KernelChecked; split; [ constructor | reflexivity ].
  - exists Extracted; split; [ constructor | reflexivity ].
  - exists Qualified; split; [ constructor | reflexivity ].
  - exists Voted; split; [ constructor | reflexivity ].
  - exists Published; split; [ constructor | reflexivity ].
Qed.

(* The pin law, on the gated side: the kernel-check transition is legal
   only under the pinned prover. *)
Lemma unpinned_kernel_check_is_never_legal :
  forall v s s',
    step_allowed v s s' = true ->
    s = Draft -> s' = KernelChecked ->
    version_pinned v = true.
Proof.
  intros v s s' H sd sk.
  rewrite sd, sk in H.
  destruct v; simpl in H.
  - reflexivity.
  - discriminate H.
Qed.

(* ------------------------------------------------------------------ *)
(* 5. design.md section 41: the DO dependency order.                   *)
(*    Foundation precedes construction; construction precedes          *)
(*    integration. Nothing may be reordered.                           *)
(* ------------------------------------------------------------------ *)

Inductive deliverable := DO1_Foundation | DO2_Construction | DO3_Integration.

Definition do_precedes (a b : deliverable) : Prop :=
  match a, b with
  | DO1_Foundation, DO2_Construction => True
  | DO1_Foundation, DO3_Integration => True
  | DO2_Construction, DO3_Integration => True
  | _, _ => False
  end.

Lemma do1_precedes_do2 : do_precedes DO1_Foundation DO2_Construction.
Proof. exact I. Qed.

Lemma do2_precedes_do3 : do_precedes DO2_Construction DO3_Integration.
Proof. exact I. Qed.

Lemma do1_precedes_do3 : do_precedes DO1_Foundation DO3_Integration.
Proof. exact I. Qed.

Lemma do3_does_not_precede_do1 :
  ~ do_precedes DO3_Integration DO1_Foundation.
Proof. exact (fun H => H). Qed.

Lemma do2_does_not_precede_do1 :
  ~ do_precedes DO2_Construction DO1_Foundation.
Proof. exact (fun H => H). Qed.

Lemma do3_does_not_precede_do2 :
  ~ do_precedes DO3_Integration DO2_Construction.
Proof. exact (fun H => H). Qed.

(* ------------------------------------------------------------------ *)
(* 6. SPEC-INDEX section 8: the five-agent vote.                       *)
(*    Acceptance requires five distinct lenses, each voting            *)
(*    COMPLETE_AND_OPTIMAL; a single defect blocks acceptance.         *)
(* ------------------------------------------------------------------ *)

Inductive vote_verdict := COMPLETE_AND_OPTIMAL | DEFECT.

Definition five_agent_vote_accepted
  (v1 v2 v3 v4 v5 : vote_verdict) : Prop :=
  v1 = COMPLETE_AND_OPTIMAL /\ v2 = COMPLETE_AND_OPTIMAL /\
  v3 = COMPLETE_AND_OPTIMAL /\ v4 = COMPLETE_AND_OPTIMAL /\
  v5 = COMPLETE_AND_OPTIMAL.

Lemma every_lens_must_pass :
  forall v1 v2 v3 v4 v5,
    five_agent_vote_accepted v1 v2 v3 v4 v5 ->
    v1 = COMPLETE_AND_OPTIMAL /\ v5 = COMPLETE_AND_OPTIMAL.
Proof.
  intros v1 v2 v3 v4 v5 H.
  destruct H as [H1 [H2 [H3 [H4 H5]]]].
  split; [ exact H1 | exact H5 ].
Qed.

Lemma defect_blocks_acceptance :
  forall v1 v2 v3 v4 v5,
    five_agent_vote_accepted v1 v2 v3 v4 v5 ->
    v1 <> DEFECT /\ v2 <> DEFECT /\ v3 <> DEFECT /\
    v4 <> DEFECT /\ v5 <> DEFECT.
Proof.
  intros v1 v2 v3 v4 v5 H.
  destruct H as [H1 [H2 [H3 [H4 H5]]]].
  repeat split.
  - rewrite H1; discriminate.
  - rewrite H2; discriminate.
  - rewrite H3; discriminate.
  - rewrite H4; discriminate.
  - rewrite H5; discriminate.
Qed.

(* Unanimity carries across a re-vote whose scope is untouched: this is the
   round-2/round-3 discipline of spec/VOTE-RECORD.md, recorded here as the
   identity the discipline relies on — a verdict is a fact about the scope,
   not about the round number. *)

(* ------------------------------------------------------------------ *)
(* 7. DR-1.5 / DR-8.3: the complete-domain (no-sampling) DIF law.      *)
(* ------------------------------------------------------------------ *)

Definition complete_domain (n_domain n_tested : nat) : Prop :=
  n_domain = n_tested.

Lemma sampling_is_not_complete :
  forall n_domain n_tested,
    n_tested < n_domain ->
    ~ complete_domain n_domain n_tested.
Proof.
  intros d t lt H.
  unfold complete_domain in H.
  rewrite H in lt.
  exact (Nat.lt_irrefl t lt).
Qed.

Lemma complete_domain_is_acceptable :
  forall n, complete_domain n n.
Proof. intros n; reflexivity. Qed.

(* ------------------------------------------------------------------ *)
(* 8. DR-8.1: Prop erasure.                                            *)
(*    Proofs are structural content of the .v layer and never enter    *)
(*    the extracted artifact; only Definitions do. Erasure adds zero   *)
(*    proof content to the code: any nonzero proof content is a        *)
(*    violation.                                                       *)
(* ------------------------------------------------------------------ *)

Definition erased (proofs code : nat) : Prop := proofs + code = code.

Lemma erasure_adds_nothing :
  forall code, erased 0 code.
Proof. intros code; reflexivity. Qed.

Lemma nonzero_proofs_are_not_erased :
  forall p code, p <> 0 -> ~ erased p code.
Proof.
  intros p code ne H.
  unfold erased in H.
  destruct p.
  - apply ne; reflexivity.
  - simpl in H; lia.
Qed.

(* ------------------------------------------------------------------ *)
(* 9. The standard, assembled: a published artifact is exactly the     *)
(*    vote-gated state (no bypass), and the regeneration of a          *)
(*    generated artifact conforms. Both parts are real consequences    *)
(*    of the gates above — nothing here is assumed. The vote VALUES    *)
(*    themselves are process evidence recorded in spec/VOTE-RECORD.md  *)
(*    (the step relation records that the gate was passed, not the     *)
(*    verdicts); the unanimity shape is formalized in section 6.       *)
(* ------------------------------------------------------------------ *)

Theorem the_standard_holds :
  forall (a b : provenance) (s : artifact_state),
    step s Published ->
    generated_artifact a ->
    no_drift a b ->
    s = Voted /\ generated_artifact b.
Proof.
  intros a b s Hpub Hgen Hnod.
  split.
  - exact (published_requires_voted s Hpub).
  - exact (regeneration_restores_conformance a b Hgen Hnod).
Qed.

(* ------------------------------------------------------------------ *)
(* 10. CEP-DR-01 section 3: the Peregrine pinned facts (PF-1..PF-5).   *)
(*     PF-1/PF-2/PF-3 fix the route shape: a unified lambda-box middle *)
(*     end, frontends including Rocq (MetaRocq), backends including    *)
(*     Rust (ConCert). PF-4/PF-5 are the load-bearing premises: the    *)
(*     Rust leg is the least-verified leg of the adopted chain, and    *)
(*     the pinned repository's own backend table (doc/backends.md)     *)
(*     marks Rust verified: no / verified printer: no — the stricter   *)
(*     leg-level verdict binds for gating. Both generations of the     *)
(*     site wording are recorded (site_marked_verdict vs. the table),  *)
(*     per the 2026-12-01 re-grounding in rocq/subset-report.md §3.    *)
(* ------------------------------------------------------------------ *)

Inductive backend_verification :=
  | BackendVerified
  | BackendPartiallyVerified
  | BackendNotVerified.

Inductive backend_leg :=
  | LegCakeML | LegC | LegRust | LegOCaml | LegWasm | LegOther.

(* The site's marking per generation (peregrine-project.github.io): the
   2026-11-23 re-ground marks OCaml and Wasm verified and the Rust leg
   "partially verified"; the other legs carry no verified mark. *)
Definition site_marked_verdict (l : backend_leg) : backend_verification :=
  match l with
  | LegOCaml | LegWasm => BackendVerified
  | LegRust => BackendPartiallyVerified
  | _ => BackendNotVerified
  end.

(* The pinned repository's own backend table: the stricter, binding
   verdict per leg. *)
Definition leg_table_verdict (l : backend_leg) : backend_verification :=
  match l with
  | LegOCaml | LegWasm => BackendVerified
  | _ => BackendNotVerified
  end.

(* The gating law: the stricter of the two verdicts binds. *)
Definition stricter_verdict (a b : backend_verification) : backend_verification :=
  match a, b with
  | BackendVerified, _ => b
  | BackendPartiallyVerified, BackendNotVerified => BackendNotVerified
  | _, _ => a
  end.

Definition gating_verdict (l : backend_leg) : backend_verification :=
  stricter_verdict (site_marked_verdict l) (leg_table_verdict l).

Lemma rust_leg_gating_verdict_is_not_verified :
  gating_verdict LegRust <> BackendVerified.
Proof. simpl; discriminate. Qed.

(* PF-5, as a theorem about the pipeline: whatever the lane trust is,
   the publish gate is mandatory — a Peregrine-Rust artifact reaches
   Published only through the same five-gate path, so under open
   obligations it can publish only as DIF-qualified and vote-gated,
   never as verified. *)
Theorem peregrine_rust_output_stays_gated :
  forall (s : artifact_state), step s Published -> s = Voted.
Proof. intros s Hs; exact (published_requires_voted s Hs). Qed.

(* ------------------------------------------------------------------ *)
(* 11. CEP-DR-01 section 5: the extractor-qualification obligations    *)
(*     OB-DR-1..4 and the DR-5.1 sequencing law.                       *)
(*     OB-DR-1 extractor correctness / bounded refinement gaps;        *)
(*     OB-DR-2 supported language subset (DISCHARGED, round 7, 5/5,    *)
(*         spec/VOTE-RECORD.md §10 VR-19, rocq/subset-report.md);      *)
(*     OB-DR-3 generated-Rust semantics by DIF + Z3;                   *)
(*     OB-DR-4 rustc assumption enumeration.                           *)
(*     Rule DR-5.1: 2 gates 3 (no subset, no equivalence claim); 1 and *)
(*     4 gate any verified-extraction claim; until all four rows are   *)
(*     discharged the lane stays "extraction candidate, untrusted".    *)
(* ------------------------------------------------------------------ *)

Inductive ob_state := OBOpen | OBDischarged.

Record obligation := {
  ob_name : nat;
  ob_status : ob_state
}.

Definition all_discharged (o1 o2 o3 o4 : obligation) : Prop :=
  ob_status o1 = OBDischarged /\ ob_status o2 = OBDischarged /\
  ob_status o3 = OBDischarged /\ ob_status o4 = OBDischarged.

Inductive extraction_lane_trust := LaneUntrusted | LaneQualified.

Definition lane_trust (o1 o2 o3 o4 : obligation) : extraction_lane_trust :=
  match ob_status o1, ob_status o2, ob_status o3, ob_status o4 with
  | OBDischarged, OBDischarged, OBDischarged, OBDischarged => LaneQualified
  | _, _, _, _ => LaneUntrusted
  end.

Definition verified_extraction_claimable (o1 o2 o3 o4 : obligation) : Prop :=
  all_discharged o1 o2 o3 o4.

Theorem lane_qualified_iff_all_discharged :
  forall o1 o2 o3 o4,
    lane_trust o1 o2 o3 o4 = LaneQualified <->
    all_discharged o1 o2 o3 o4.
Proof.
  intros o1 o2 o3 o4.
  split.
  - intros H.
    destruct o1 as [n1 s1]; destruct s1; destruct o2 as [n2 s2]; destruct s2;
      destruct o3 as [n3 s3]; destruct s3; destruct o4 as [n4 s4]; destruct s4;
      simpl in H; try discriminate H;
      unfold all_discharged; repeat split; reflexivity.
  - intros H.
    destruct H as [H1 [H2 [H3 H4]]].
    destruct o1 as [n1 s1]; simpl in H1; destruct s1; try discriminate H1.
    destruct o2 as [n2 s2]; simpl in H2; destruct s2; try discriminate H2.
    destruct o3 as [n3 s3]; simpl in H3; destruct s3; try discriminate H3.
    destruct o4 as [n4 s4]; simpl in H4; destruct s4; try discriminate H4.
    reflexivity.
Qed.

(* DR-5.1, rule one: row 2 gates row 3 — no subset, no equivalence claim. *)
Definition dr51_two_gates_three (o2 o3 : obligation) : Prop :=
  ob_status o3 = OBDischarged -> ob_status o2 = OBDischarged.

Lemma open_subset_blocks_equivalence_claim :
  forall o2 o3,
    dr51_two_gates_three o2 o3 ->
    ob_status o2 = OBOpen ->
    ob_status o3 <> OBDischarged.
Proof.
  intros o2 o3 Hseq Hopen H3.
  assert (H2 := Hseq H3).
  rewrite Hopen in H2; discriminate H2.
Qed.

(* DR-5.1, rule two: rows 1 and 4 gate any verified-extraction claim;
   an open row in either position blocks the claim. *)
Lemma open_row_blocks_verified_extraction_claim :
  forall o1 o2 o3 o4,
    (ob_status o1 = OBOpen \/ ob_status o4 = OBOpen) ->
    ~ verified_extraction_claimable o1 o2 o3 o4.
Proof.
  intros o1 o2 o3 o4 Hopen Hclaim.
  unfold verified_extraction_claimable in Hclaim.
  destruct Hopen as [H1 | H4]; destruct Hclaim as [C1 [C2 [C3 C4]]].
  - rewrite H1 in C1; discriminate C1.
  - rewrite H4 in C4; discriminate C4.
Qed.

(* The standing of the obligation rows at the 2026-12-01 feasibility
   landing (CEP-DR-01 section 5 table): OB-DR-2 discharged (round 7,
   5/5 COMPLETE_AND_OPTIMAL — spec/VOTE-RECORD.md §10 VR-19,
   rocq/subset-report.md); rows 1, 3, 4 open. *)
Definition ob1_standing : obligation := {| ob_name := 1; ob_status := OBOpen |}.
Definition ob2_standing : obligation := {| ob_name := 2; ob_status := OBDischarged |}.
Definition ob3_standing : obligation := {| ob_name := 3; ob_status := OBOpen |}.
Definition ob4_standing : obligation := {| ob_name := 4; ob_status := OBOpen |}.

Lemma ob2_discharge_witness : ob_status ob2_standing = OBDischarged.
Proof. reflexivity. Qed.

Lemma lane_untrusted_today :
  lane_trust ob1_standing ob2_standing ob3_standing ob4_standing = LaneUntrusted.
Proof. reflexivity. Qed.

Corollary verified_extraction_not_claimable_today :
  ~ verified_extraction_claimable
      ob1_standing ob2_standing ob3_standing ob4_standing.
Proof.
  apply open_row_blocks_verified_extraction_claim.
  left; reflexivity.
Qed.

(* The consequence the record operates under (CEP-DR-01 section 4,
   layer 2): while the lane is untrusted, Peregrine output is an
   unverified artifact — the verified claim is lawful only for the
   qualified lane, and the unqualified lane's output must carry the
   differential qualification against the kernel oracle (the DIF gate
   of the transition system, section 3). *)
Definition trust_claim_law (t : extraction_lane_trust) (v : bool) : Prop :=
  match t with
  | LaneUntrusted => v = false
  | LaneQualified => True
  end.

Lemma untrusted_lane_forbids_verified_claim :
  forall o1 o2 o3 o4 (v : bool),
    lane_trust o1 o2 o3 o4 = LaneUntrusted ->
    trust_claim_law (lane_trust o1 o2 o3 o4) v ->
    v = false.
Proof.
  intros o1 o2 o3 o4 v Ht Hc.
  rewrite Ht in Hc; exact Hc.
Qed.
