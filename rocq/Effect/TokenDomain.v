(* CEP:FILE: rocq/Effect/TokenDomain.v
   CEP:WHAT: The Rocq foundation layer of the token domain (Volume 02 §2.2.1, §2.2.7, §2.2.10, §2.2.14, §2.3.1–§2.3.3, §2.3.6, §2.3.11, SPEC-INDEX §5.6): the pinned value/scalar/index type aliases, the closed radix/ptr_width/int_ty/lit_error/lit_result enums, per-radix digit classification, the guarded radix fold with its complete failure set (EmptyDigits/InvalidDigit/ValueOverflow/TooManyDigits), exact integer-type range checks, the identifier grammar validator with the Wildcard carve-out, and char-literal body decoding with the pinned escape table (\xHH, the 7 two-char named forms, \u{H{1,6}} with the surrogate and scalar-range judgments). Extraction unit under subset v3 (CEP-DR-01 §8 DR-8.9): every computational Definition/Fixpoint here is mechanically extracted to Rust by planck-extractor under the v3 accept-list; the Lemma..Qed blocks are Prop-erased and never extracted; the SPEC-side definitions (ref_fold_spec, plain_fold, n2v, res_status, res_value, fold_specN) and the *_truth reference characterizations are pinned-skip names — kernel-checked but never emitted.
   CEP:WHY: DR-1.4 requires proof-to-Rust extraction and the standing user standard bans hand-written compiler code; the literal/token kernels are DO-1 phase-1 foundation semantics (VR-21 round 8), so their definition of record must be kernel-checked Coq whose extracted Rust is differentially verified against the kernel over the complete pinned v3.8 domains and against the reference kernel (three-way). The binary-N evaluation mirror (fold_specN and its homomorphism theorems) exists because the value space §2.3.1 reaches 2^128−1 and Coq nat is unary: the kernel evaluates every full-scale DIF case through the N mirror, bound to this unit's nat definitions by the proven homomorphism theorems below (leb_of_nat, div_hom, guard_mirror, fold_spec_mirror) — full-scale kernel participation without evaluation blowup, no sampling.
   CEP:STATUS: complete
   CEP:FAILURE: A kernel law below failing (vm_compute or symbolic, zero admits) is a build failure; a divergence between the extracted Rust and this file fails the DIF over the complete pinned v3.8 domains and the build; an arithmetic panic in the extracted Rust (debug profile) is impossible on the pinned domains because every subtraction/multiplication site is guarded by a kernel-proven bound (fold_guard_exact, digit_value_le_15, hex_val_le_15, u_scan_ok_bound, u128_max_pos) — a violation of any of those lemmas would be caught here at kernel-check time.
   CEP:ASSUMES: Coq 8.20.1 (CEP-DR-01 §6 pin); subset v3 accept-list (DR-8.9 v3.1–v3.8) recorded BEFORE this unit's first extraction (VR-10(b) discipline); Effect.CharClass for the byte alias and the pinned byte predicates; stdlib BinNat for the binary evaluation mirror (proof-side only, never extracted); the pinned fuel constants LIST_LEN_CAP=8192, IDENT_FUEL=4096, U_FUEL=8, MAX_LIT_DIGITS=4096; Volume 02 §2.3.10 (literal values are non-negative, so fits_type_on is max-side-only by proof); the multi-byte raw char-body case is a NAMED refinement gap of DR-8.9 v3.8(e) (the exactly-one-scalar judgment over multi-byte UTF-8 needs the §2.3.8 UTF-8 validation kernel — outside subset v3; on the pinned v3.8(e) domain both sides agree completely and the fallback stays the hand-written math/ kernel).
   CEP:COST: kernel check build-time; kernel vm_compute over the complete finite law domains (1024 digit cases; 44,616 fold cases at len ≤ 3; 423 identifier cases; ~590 char-domain cases; 8 full-scale boundary witnesses through the N mirror); extraction build-time only; extracted kernels are O(len).
   CEP:EVIDENCE: the Lemmas below (complete-domain and symbolic, zero admits); DIF ground truth generated from this file by planck-extractor (kernel vm_compute through the N mirror at full scale); three-way agreement with math/crates/planck-token-math recorded in the DIF artifact; coqchk Axioms: none per rocq/build.sh.
   CEP:SECURITY: no secrets; repository-trusted inputs; hand edits to extracted output are non-conforming (DR-8.2) — this file is the source of truth.
   CEP:FV-CLASS: FV-1 (kernel-checked laws: complete finite domains + general symbolic theorems) + FV-0-equivalent-by-DIF for the extracted Rust
   CEP:FV-PROVER: Coq 8.20.1 kernel (coqc + coqchk, zero axioms)
   CEP:FV-SCRIPT: rocq/build.sh; tools/extractor (extract/dif/check/lint-cep)
   CEP:FV-SORRY-COUNT: 0
   CEP:FV-REFINEMENT: two axes, both complete: (1) the general axis holds for ALL inputs of the stated shapes — fold_agrees_with_spec (all lengths within fuel), ref_fold_ok_exact (all digit strings), fold_guard_exact (all accumulators), the fuel-independence laws, the symbolic fits boundary family (all 12 types x both widths, stated relative to int_max with no numeral evaluation); (2) the finite axis is vm_computed over the complete pinned v3.8 domains with the full-scale cases evaluated through the proven N mirror (no sampling); the multi-byte raw char body is the DR-8.9-named refinement gap, fallback math/.
   CEP:FV-AXIOMS: none *)

Require Import Bool.
Require Import Arith.
Require Import List.
Require Import Lia.
Require Import BinNat.
Require Import Effect.CharClass.

Import ListNotations.

Unset Automatic Proposition Inductives.

(* ------------------------------------------------------------------ *)
(* The closed token enums (subset v3.2). The PinnedEnums module is the  *)
(* pinned name-hygiene device (subset v2.12): inside it the variant     *)
(* names are fresh; the Import flattens them for use. The extractor     *)
(* emits the enums at crate root; lit_result maps to core Result per    *)
(* the v2.14/v3.2 pinned shape; argument-carrying variants emit as      *)
(* tuple variants in declaration order.                                 *)
(* ------------------------------------------------------------------ *)

(* ------------------------------------------------------------------ *)
(* Pinned type aliases (subset v3.1): byte is imported from             *)
(* Effect.CharClass; value/scalar/index are the token-domain spaces.    *)
(* Extraction mappings: byte -> u8, value -> u128, scalar -> u32,       *)
(* index -> usize. Coq nat is unbounded; behavior of the definitions    *)
(* on nat outside the target widths is out-of-target per DR-8.9 v3.1    *)
(* (recorded, never hidden).                                            *)
(* ------------------------------------------------------------------ *)

Definition value : Type := nat.
Definition scalar : Type := nat.
Definition index : Type := nat.

Module PinnedEnums.
  Inductive radix : Type := Bin | Oct | Dec | Hex.
  Inductive ptr_width : Type := P32 | P64.
  Inductive int_ty : Type :=
    I8 | I16 | I32 | I64 | I128
    | U8 | U16 | U32 | U64 | U128
    | Isize | Usize.
  Inductive lit_error : Type :=
    | EmptyDigits
    | InvalidDigit : radix -> byte -> lit_error
    | ValueOverflow : value -> lit_error
    | TooManyDigits : index -> lit_error
    | EmptyCharLiteral
    | MultipleChars
    | InvalidEscape
    | SurrogateCodePoint
    | CodePointOutOfRange : scalar -> scalar -> lit_error.
  Inductive lit_result : Type :=
    | Ok : value -> lit_result
    | Err : lit_error -> lit_result.
End PinnedEnums.
Import PinnedEnums.

(* ------------------------------------------------------------------ *)
(* Pinned named constants (Law 7: constants are named, never magic      *)
(* literals; values are Volume 02 §2.2.7/§2.2.14/§2.3.1/§2.3.6-§2.3.7   *)
(* verbatim).                                                           *)
(* ------------------------------------------------------------------ *)

(* The binary-N image of the pinned value-space ceiling: the mirror and  *)
(* the full-scale oracle compute against this constant; the homomorphism *)
(* Nnat.N2Nat.id bridges it to the nat constant without ever building    *)
(* the unary expansion (vm_compute on the nat form would explode).       *)
Definition U128_MAX_N : N := 340282366920938463463374607431768211455%N.

(* The nat form is DEFINED through the binary image, so the bridge is    *)
(* definitional and the kernel never needs the unary expansion of the    *)
(* ceiling (every nat-side law below is symbolic or small-domain).       *)
Definition U128_MAX : value := N.to_nat U128_MAX_N.
Definition MAX_LIT_DIGITS : index := 4096.
Definition LIST_LEN_CAP : index := 8192.
Definition IDENT_FUEL : index := 4096.
Definition U_FUEL : index := 8.
Definition UNICODE_SCALAR_MAX : scalar := 1114111.
Definition SURROGATE_MIN : scalar := 55296.
Definition SURROGATE_MAX : scalar := 57343.
Definition CHAR_CONTEXT_X_MAX : scalar := 127.

(* Pinned byte names used by this unit (the CharClass set plus the      *)
(* token-domain byte names; values Volume 02 §2.2.0/§2.2.14).           *)
Definition BACKSLASH : byte := 92.
Definition QUOTE : byte := 39.
Definition ESC_X : byte := 120.
Definition ESC_U : byte := 117.
Definition U_BRACE : byte := 123.
Definition U_RBRACE : byte := 125.

(* ------------------------------------------------------------------ *)
(* The radix base table and the exact integer-type max table            *)
(* (Volume 02 §2.3.1/§2.3.3). The usize/isize rows resolve per the      *)
(* declared target pointer width.                                       *)
(* ------------------------------------------------------------------ *)

Definition radix_base (r : radix) : value :=
  match r with
  | Bin => 2
  | Oct => 8
  | Dec => 10
  | Hex => 16
  end.

Definition int_max (ty : int_ty) (w : ptr_width) : value :=
  match ty with
  | I8 => 127
  | I16 => 32767
  | I32 => 2147483647
  | I64 => 9223372036854775807
  | I128 => 170141183460469231731687303715884105727
  | U8 => 255
  | U16 => 65535
  | U32 => 4294967295
  | U64 => 18446744073709551615
  | U128 => U128_MAX
  | Isize => match w with P32 => 2147483647 | P64 => 9223372036854775807 end
  | Usize => match w with P32 => 4294967295 | P64 => 18446744073709551615 end
  end.

(* The pre-multiply guard limit of the fold (subset v3.5): the largest  *)
(* v with v*r + d still inside the value space.                         *)
Definition guard_limit (r : radix) (d : value) : value :=
  Nat.div (U128_MAX - d) (radix_base r).

(* ------------------------------------------------------------------ *)
(* Digit classification (Volume 02 §2.2.7): the pair (valid, digit      *)
(* value). Total; the invalid arm pins (false, 0). Subtraction sites    *)
(* are guarded by the branch conditions (subset v3.5 discipline).       *)
(* ------------------------------------------------------------------ *)

Definition digit_value (r : radix) (b : byte) : (bool * byte) :=
  match r with
  | Bin =>
      if Nat.eqb b DEC_DIGIT_MIN then (true, 0)
      else if Nat.eqb b 49 then (true, 1)
      else (false, 0)
  | Oct =>
      if andb (Nat.leb DEC_DIGIT_MIN b) (Nat.leb b 55) then (true, b - DEC_DIGIT_MIN)
      else (false, 0)
  | Dec =>
      if andb (Nat.leb DEC_DIGIT_MIN b) (Nat.leb b DEC_DIGIT_MAX) then (true, b - DEC_DIGIT_MIN)
      else (false, 0)
  | Hex =>
      if andb (Nat.leb DEC_DIGIT_MIN b) (Nat.leb b DEC_DIGIT_MAX) then (true, b - DEC_DIGIT_MIN)
      else if andb (Nat.leb LOWER_HEX_MIN b) (Nat.leb b LOWER_HEX_MAX) then (true, b - LOWER_HEX_MIN + 10)
      else if andb (Nat.leb UPPER_HEX_MIN b) (Nat.leb b UPPER_HEX_MAX) then (true, b - UPPER_HEX_MIN + 10)
      else (false, 0)
  end.

(* Promotion byte -> value at the fold sites (subset v3.5 pinned-skip   *)
(* name; extraction maps n2v e to `(e) as u128`).                       *)
Definition n2v (b : byte) : value := b.

(* ------------------------------------------------------------------ *)
(* The bounded length measure (subset v3.4 fuel-list recursion).        *)
(* Pinned fuel LIST_LEN_CAP = 8192; the kernel law proves the exact     *)
(* min(len, fuel) characterization (the recorded saturation law).       *)
(* ------------------------------------------------------------------ *)

Fixpoint list_len (fuel : index) (xs : list byte) : index :=
  match fuel with
  | 0 => 0
  | S f =>
      match xs with
      | [] => 0
      | x :: rest => S (list_len f rest)
      end
  end.

(* ------------------------------------------------------------------ *)
(* The guarded radix fold (Volume 02 §2.3.1, subset v3.4/v3.5): fuel    *)
(* decreases per digit, the accumulator step is the pre-multiply guard  *)
(* plus the plain v*r + d step whose safety is fold_guard_exact. The    *)
(* fuel-0 arm is the pinned total default (reachable exactly when the   *)
(* whole digit group is consumed).                                      *)
(* ------------------------------------------------------------------ *)

Fixpoint fold_radix (fuel : index) (r : radix) (digits : list byte) (v : value) : lit_result :=
  match fuel with
  | 0 => Ok v
  | S f =>
      match digits with
      | [] => Ok v
      | d :: rest =>
          let dv := digit_value r d in
          if fst dv
          then (if Nat.leb v (guard_limit r (snd dv))
                then fold_radix f r rest (v * radix_base r + n2v (snd dv))
                else Err (ValueOverflow U128_MAX))
          else Err (InvalidDigit r d)
      end
  end.

(* The literal-level entry point (Volume 02 §2.2.7/§2.3.11): the length *)
(* limit first (E-LEX-12), then the empty group (E-LEX-06), then the    *)
(* fold at fuel MAX_LIT_DIGITS.                                         *)
Definition parse_integer_radix (r : radix) (digits : list byte) : lit_result :=
  if Nat.ltb MAX_LIT_DIGITS (list_len LIST_LEN_CAP digits)
  then Err (TooManyDigits MAX_LIT_DIGITS)
  else match digits with
       | [] => Err EmptyDigits
       | _ :: _ => fold_radix MAX_LIT_DIGITS r digits 0
       end.

(* ------------------------------------------------------------------ *)
(* Exact integer-type range checks (Volume 02 §2.3.3): literal values   *)
(* are non-negative (§2.3.10), so the check is max-side-only by proof.  *)
(* ------------------------------------------------------------------ *)

Definition fits_type_on (v : value) (ty : int_ty) (w : ptr_width) : bool :=
  Nat.leb v (int_max ty w).

Definition fits_type (v : value) (ty : int_ty) : bool :=
  fits_type_on v ty P64.

(* ------------------------------------------------------------------ *)
(* The identifier grammar validator (Volume 02 §2.2.1): exactly one     *)
(* IDENT_START followed by IDENT_CONT*; the token "_" is the Wildcard,  *)
(* not an Identifier (the carve-out); keywords are not excluded here    *)
(* (§2.2.21 rule 4 — the lexer classifies after the scan). Fuel-list    *)
(* recursion with pinned fuel IDENT_FUEL = 4096; inputs longer than     *)
(* IDENT_FUEL+1 bytes are out-of-target (recorded).                     *)
(* ------------------------------------------------------------------ *)

Fixpoint ident_cont_scan (fuel : index) (xs : list byte) : bool :=
  match fuel with
  | 0 => true
  | S f =>
      match xs with
      | [] => true
      | x :: rest => if is_ident_continue x then ident_cont_scan f rest else false
      end
  end.

(* The scan-equals-forallb sub-law (used by the general ident law). *)
Lemma ident_cont_scan_agrees_helper : forall (fuel : index) (xs : list byte),
  length xs <= fuel -> ident_cont_scan fuel xs = forallb is_ident_continue xs.
Proof.
  intros fuel xs. revert fuel.
  induction xs as [| x rest IH]; intros fuel Hlen.
  - destruct fuel; reflexivity.
  - simpl in Hlen. destruct fuel as [| f].
    + lia.
    + simpl. destruct (is_ident_continue x).
      * f_equal. apply IH. simpl in Hlen. lia.
      * reflexivity.
Qed.

Definition is_valid_identifier (xs : list byte) : bool :=
  match xs with
  | [] => false
  | [x] => andb (is_ident_start x) (negb (Nat.eqb x UNDERSCORE))
  | x :: rest => andb (is_ident_start x) (ident_cont_scan IDENT_FUEL rest)
  end.

(* ------------------------------------------------------------------ *)
(* Char-literal body decoding (Volume 02 §2.2.10/§2.2.14/§2.3.6): the   *)
(* escape table (\xHH in the char/string context range, the 7 two-char  *)
(* named forms, \u{H{1,6}} with the surrogate and scalar-range          *)
(* judgments), the trailing-bytes check, and the raw single-byte path.  *)
(* The multi-byte raw body case is the DR-8.9 v3.8(e) named refinement  *)
(* gap (returns MultipleChars here; the reference decodes valid UTF-8;  *)
(* outside the pinned v3.8(e) domain, fallback math/).                  *)
(* ------------------------------------------------------------------ *)

(* Hex nibble value 0..15, total, branch-guarded subtractions: every    *)
(* arm's range is closed, so the value is exactly 0..15 for every byte. *)
Definition hex_val (b : byte) : scalar :=
  if andb (Nat.leb DEC_DIGIT_MIN b) (Nat.leb b DEC_DIGIT_MAX) then b - DEC_DIGIT_MIN
  else if andb (Nat.leb LOWER_HEX_MIN b) (Nat.leb b LOWER_HEX_MAX) then b - LOWER_HEX_MIN + 10
  else if andb (Nat.leb UPPER_HEX_MIN b) (Nat.leb b UPPER_HEX_MAX) then b - UPPER_HEX_MIN + 10
  else 0.

Definition hex_combine (h1 h2 : byte) : scalar :=
  hex_val h1 * 16 + hex_val h2.

(* The scalar classification shared by the \u payload and the escape    *)
(* result path: surrogate rejection (E-LIT-05/E-LIT-04) then the        *)
(* U+10FFFF bound (E-LIT-04).                                           *)
Definition classify_scalar (v : scalar) : lit_result :=
  if andb (Nat.leb SURROGATE_MIN v) (Nat.leb v SURROGATE_MAX)
  then Err SurrogateCodePoint
  else if Nat.ltb UNICODE_SCALAR_MAX v
       then Err (CodePointOutOfRange v UNICODE_SCALAR_MAX)
       else Ok v.

(* \xHH (Volume 02 §2.2.14): two hex digits, context range 0x00..=0x7F. *)
Definition decode_x_escape (rest : list byte) : (lit_result * index) :=
  match rest with
  | h1 :: rest2 =>
      match rest2 with
      | h2 :: _ =>
          if is_hex_digit h1
          then (if is_hex_digit h2
                then (let v := hex_combine h1 h2 in
                      if Nat.leb v CHAR_CONTEXT_X_MAX then (Ok v, 4)
                      else (Err InvalidEscape, 0))
                else (Err MultipleChars, 0))
          else (Err InvalidEscape, 0)
      | [] => (Err InvalidEscape, 0)
      end
  | [] => (Err InvalidEscape, 0)
  end.

(* \u{...} payload scan (subset v3.4 fuel-list recursion, U_FUEL = 8;   *)
(* the fuel-0 arm is the pinned total default Err InvalidEscape —       *)
(* unreachable for the pinned valid forms, which consume ≤ 6 digits     *)
(* plus the terminator). The count n is the digits consumed so far; the *)
(* H{1,6} production is enforced by rejecting the 7th digit (n >= 6     *)
(* before increment). Plain v*16 + d is safe by u_scan_ok_bound         *)
(* (v < 16^n, n <= 6, so every intermediate is < 16^7 < 2^32).          *)
Fixpoint u_scan (fuel : index) (xs : list byte) (n : index) (v : scalar) : (lit_result * index) :=
  match fuel with
  | 0 => (Err InvalidEscape, 0)
  | S f =>
      match xs with
      | [] => (Err InvalidEscape, 0)
      | c :: rest =>
          if Nat.eqb c U_RBRACE
          then (if Nat.eqb n 0
                then (Err InvalidEscape, 0)
                else (classify_scalar v, n))
          else (if is_hex_digit c
                then (if Nat.leb 6 n then (Err InvalidEscape, 0)
                      else u_scan f rest (S n) (v * 16 + hex_val c))
                else (Err InvalidEscape, 0))
      end
  end.

(* \u{H{1,6}}: the payload scan after '{'; the returned count is the    *)
(* digits consumed (the terminator is accounted by the caller's S).     *)
Definition decode_u_escape (rest : list byte) : (lit_result * index) :=
  match rest with
  | c :: rest2 =>
      if Nat.eqb c U_BRACE
      then (let p := u_scan U_FUEL rest2 0 0 in
            match fst p with
            | Ok _ => (fst p, S (S (snd p)))
            | Err e => (Err e, 0)
            end)
      else (Err InvalidEscape, 0)
  | [] => (Err InvalidEscape, 0)
  end.

(* One escape per the complete pinned table (Volume 02 §2.2.14); body   *)
(* starts with the backslash. The consumed count is absolute from the   *)
(* body start (meaningful only on the Ok arm).                          *)
Definition decode_escape (body : list byte) : (lit_result * index) :=
  match body with
  | [] => (Err InvalidEscape, 0)
  | c :: rest =>
      if Nat.eqb c 110 then (Ok 10, 2)
      else if Nat.eqb c 116 then (Ok 9, 2)
      else if Nat.eqb c 114 then (Ok 13, 2)
      else if Nat.eqb c BACKSLASH then (Ok 92, 2)
      else if Nat.eqb c 48 then (Ok 0, 2)
      else if Nat.eqb c QUOTE then (Ok 39, 2)
      else if Nat.eqb c 34 then (Ok 34, 2)
      else if Nat.eqb c ESC_X then decode_x_escape rest
      else if Nat.eqb c ESC_U then
        (let p := decode_u_escape rest in (fst p, snd p + 2))
      else (Err InvalidEscape, 0)
  end.

(* Raw single-byte body: ASCII minus the four excluded CharBody bytes   *)
(* (' , \ , U+000A , U+000D) decodes to itself; anything else on the    *)
(* raw path (excluded byte, invalid-UTF-8 lead, 2+ bytes) is not        *)
(* exactly one scalar (E-LEX-07).                                       *)
Definition decode_raw_single (body : list byte) : lit_result :=
  match body with
  | b0 :: rest =>
      match rest with
      | [] =>
          if Nat.ltb 127 b0 then Err MultipleChars
          else if orb (Nat.eqb b0 QUOTE)
                    (orb (Nat.eqb b0 BACKSLASH)
                    (orb (Nat.eqb b0 LF) (Nat.eqb b0 CR)))
               then Err MultipleChars
               else Ok b0
      | _ :: _ => Err MultipleChars
      end
  | [] => Err EmptyCharLiteral
  end.

(* The char-literal body entry point (Volume 02 §2.2.10).               *)
Definition decode_char_literal (body : list byte) : lit_result :=
  match body with
  | [] => Err EmptyCharLiteral
  | b0 :: rest =>
      if Nat.eqb b0 BACKSLASH
      then (match rest with
            | [] => Err MultipleChars
            | _ :: _ =>
                let p := decode_escape rest in
                match fst p with
                | Ok _ =>
                    (if Nat.eqb (snd p) (list_len LIST_LEN_CAP body)
                     then fst p
                     else Err MultipleChars)
                | Err e => Err e
                end
            end)
      else decode_raw_single body
  end.

(* The Ok-payload extractor used by the laws (0 on the Err arms).       *)
Definition projOK_value (x : lit_result) : value :=
  match x with
  | Ok v => v
  | Err _ => 0
  end.

(* ------------------------------------------------------------------ *)
(* SPEC-side reference definitions (pinned-skip, subset v3.6): the      *)
(* unbounded structural fold (all lengths), the mathematical fold       *)
(* §2.3.1 v_{i+1} = v_i * r + d_i, and the result-encoding functions    *)
(* of the pinned v3.7 convention. Kernel-checked, never emitted, never  *)
(* identifier-checked.                                                  *)
(* ------------------------------------------------------------------ *)

Fixpoint ref_fold_spec (r : radix) (digits : list byte) (v : value) : lit_result :=
  match digits with
  | [] => Ok v
  | d :: rest =>
      let dv := digit_value r d in
      if fst dv
      then (if Nat.leb v (guard_limit r (snd dv))
            then ref_fold_spec r rest (v * radix_base r + n2v (snd dv))
            else Err (ValueOverflow U128_MAX))
      else Err (InvalidDigit r d)
  end.

Fixpoint plain_fold (r : radix) (digits : list byte) (v : value) : value :=
  match digits with
  | [] => v
  | d :: rest =>
      let dv := digit_value r d in
      if fst dv
      then plain_fold r rest (v * radix_base r + n2v (snd dv))
      else v
  end.

(* v3.7 result-encoding convention: STATUS in {1..10}, VALUE the Ok     *)
(* payload else 0 (N-valued: the oracle evaluates full-scale through    *)
(* the mirror).                                                         *)
Definition res_status (x : lit_result) : nat :=
  match x with
  | Ok _ => 1
  | Err EmptyDigits => 2
  | Err (TooManyDigits _) => 3
  | Err (InvalidDigit _ _) => 4
  | Err (ValueOverflow _) => 5
  | Err EmptyCharLiteral => 6
  | Err MultipleChars => 7
  | Err InvalidEscape => 8
  | Err SurrogateCodePoint => 9
  | Err (CodePointOutOfRange _ _) => 10
  end.

Definition res_value (x : lit_result) : N :=
  match x with
  | Ok v => N.of_nat v
  | Err _ => 0%N
  end.

(* ------------------------------------------------------------------ *)
(* The binary-N evaluation mirror (pinned-skip, proof-side only): the   *)
(* generated kernel oracle evaluates the full-scale DIF domains through *)
(* this mirror; fold_spec_mirror below binds it to ref_fold_spec for    *)
(* every input, so the mirror's vm_compute outcomes are the kernel's    *)
(* own judgment at 2^128 scale without unary blowup. The guard is       *)
(* computed IN N (the nat Nat.div form would blow up unary at the       *)
(* boundary); mirror_guard is the binding.                              *)
(* ------------------------------------------------------------------ *)

Fixpoint fold_specN (r : radix) (digits : list byte) (v : N) : (nat * N) :=
  match digits with
  | [] => (1, v)
  | d :: rest =>
      let dv := digit_value r d in
      if fst dv
      then (if N.leb v ((U128_MAX_N - N.of_nat (snd dv)) / N.of_nat (radix_base r))
            then fold_specN r rest (v * N.of_nat (radix_base r) + N.of_nat (snd dv))
            else (5, 0%N))
      else (4, 0%N)
  end.

(* ------------------------------------------------------------------ *)
(* Reference characterizations (the *_truth family, pinned-skip):       *)
(* independent formulations of the same pinned sets/values, so every    *)
(* agreement law below is a real computation, not a definitional        *)
(* tautology.                                                           *)
(* ------------------------------------------------------------------ *)

(* Digit truth: explicit per-byte table (different formulation from the *)
(* range arithmetic of digit_value).                                    *)
Definition dv_of (b : byte) : byte :=
  match b with
  | 48 => 0 | 49 => 1 | 50 => 2 | 51 => 3 | 52 => 4 | 53 => 5 | 54 => 6
  | 55 => 7 | 56 => 8 | 57 => 9
  | 65 => 10 | 66 => 11 | 67 => 12 | 68 => 13 | 69 => 14 | 70 => 15
  | 97 => 10 | 98 => 11 | 99 => 12 | 100 => 13 | 101 => 14 | 102 => 15
  | _ => 0
  end.

Definition digit_truth (r : radix) (b : byte) : (bool * byte) :=
  let ok := match r with
            | Bin => orb (Nat.eqb b 48) (Nat.eqb b 49)
            | Oct => andb (Nat.leb 48 b) (Nat.leb b 55)
            | Dec => andb (Nat.leb 48 b) (Nat.leb b 57)
            | Hex => orb (andb (Nat.leb 48 b) (Nat.leb b 57))
                         (orb (andb (Nat.leb 97 b) (Nat.leb b 102))
                              (andb (Nat.leb 65 b) (Nat.leb b 70)))
            end in
  if ok then (true, dv_of b) else (false, 0).

(* Identifier truth: whole-slice formulation (forallb over the tail),   *)
(* different from the fuel scan.                                        *)
Definition ident_truth (xs : list byte) : bool :=
  match xs with
  | [] => false
  | x :: rest =>
      andb (is_ident_start x)
           (match rest with
            | [] => negb (Nat.eqb x UNDERSCORE)
            | _ => forallb is_ident_continue rest
            end)
  end.

(* Raw-body truth: expected (status, value) per byte.                   *)
Definition raw_status_truth (b : byte) : nat :=
  if Nat.ltb 127 b then 7
  else if orb (Nat.eqb b QUOTE)
            (orb (Nat.eqb b BACKSLASH)
            (orb (Nat.eqb b LF) (Nat.eqb b CR)))
       then 7
       else 1.

Definition raw_value_truth (b : byte) : scalar :=
  if Nat.ltb 127 b then 0
  else if orb (Nat.eqb b QUOTE)
            (orb (Nat.eqb b BACKSLASH)
            (orb (Nat.eqb b LF) (Nat.eqb b CR)))
       then 0
       else b.

(* \xHH truth: v <= 0x7F decodes, else E-LEX-08.                        *)
Definition xhh_status_truth (v : scalar) : nat :=
  if Nat.leb v CHAR_CONTEXT_X_MAX then 1 else 8.

Definition xhh_value_truth (v : scalar) : scalar :=
  if Nat.leb v CHAR_CONTEXT_X_MAX then v else 0.

(* \u payload truth: the surrogate block then the scalar bound.         *)
Definition u_status_truth (v : scalar) : nat :=
  if andb (Nat.leb SURROGATE_MIN v) (Nat.leb v SURROGATE_MAX) then 9
  else if Nat.ltb UNICODE_SCALAR_MAX v then 10
  else 1.

Definition u_value_truth (v : scalar) : scalar :=
  if Nat.eqb (u_status_truth v) 1 then v else 0.

(* Decimal digit-string rendering for the pinned \u corpus bodies       *)
(* (structural, small values only; independent of the fold machinery).  *)
Fixpoint decimal_digit_char (d : scalar) : list byte :=
  match d with
  | 0 => [48] | 1 => [49] | 2 => [50] | 3 => [51] | 4 => [52]
  | 5 => [53] | 6 => [54] | 7 => [55] | 8 => [56] | 9 => [57]
  | _ => [48]
  end.

Fixpoint dec_digits_le (fuel : index) (v : scalar) : list scalar :=
  match fuel with
  | 0 => []
  | S f =>
      if Nat.leb 10 v
      then Nat.modulo v 10 :: dec_digits_le f (Nat.div v 10)
      else v :: nil
  end.

Definition dec_digits_of (v : scalar) : list byte :=
  rev (flat_map decimal_digit_char (dec_digits_le 8 v)).

(* ------------------------------------------------------------------ *)
(* Homomorphism transfers nat -> N (proof-side; the mirror's binding    *)
(* apparatus; never extracted).                                         *)
(* ------------------------------------------------------------------ *)

(* Positivity of the pinned large constants WITHOUT evaluation: the     *)
(* numeral's head constructor normalizes cheaply (the accumulator of    *)
(* the digit recursion is never forced), so discriminate rejects the    *)
(* zero case without ever building the unary expansion.                 *)
Lemma u128_max_N_bridge : N.of_nat U128_MAX = U128_MAX_N.
Proof. unfold U128_MAX, U128_MAX_N. apply Nnat.N2Nat.id. Qed.

(* Positivity of the pinned large constant WITHOUT evaluation: the       *)
(* binary form is a positive N by construction; the nat image inherits   *)
(* it through the bridge.                                                *)
Lemma u128_max_pos : 0 < U128_MAX.
Proof.
  unfold U128_MAX.
  destruct (N.to_nat U128_MAX_N) as [| k] eqn:E.
  - exfalso.
    pose proof (Nnat.N2Nat.id U128_MAX_N) as H2. rewrite E in H2. simpl in H2.
    discriminate H2.
  - apply Nat.lt_0_succ.
Qed.

Lemma int_max_pos : forall ty w, 0 < int_max ty w.
Proof.
  intros ty w.
  assert (H : int_max ty w <> 0) by (intro H0; destruct ty, w; discriminate H0).
  lia.
Qed.

Lemma of_nat_lt : forall a b : nat, a < b -> (N.of_nat a < N.of_nat b)%N.
Proof.
  intros a b H. rewrite <- N.compare_lt_iff.
  rewrite <- Nnat.Nat2N.inj_compare.
  apply Nat.compare_lt_iff. exact H.
Qed.

Lemma of_nat_le : forall a b : nat, a <= b -> (N.of_nat a <= N.of_nat b)%N.
Proof.
  intros a b H.
  destruct (Nat.compare_spec a b) as [E | Lt | Gt].
  - subst. apply N.le_refl.
  - apply of_nat_lt in Lt. apply N.lt_le_incl. exact Lt.
  - exfalso. lia.
Qed.

Lemma leb_of_nat : forall a b : nat, N.leb (N.of_nat a) (N.of_nat b) = Nat.leb a b.
Proof.
  intros a b. destruct (Nat.leb a b) eqn:E.
  - apply Nat.leb_le in E. apply N.leb_le. now apply of_nat_le.
  - apply Nat.leb_gt in E.
    destruct (N.leb (N.of_nat a) (N.of_nat b)) eqn:F.
    + apply N.leb_le in F.
      pose proof (of_nat_lt b a E) as L.
      lia.
    + reflexivity.
Qed.

Lemma of_nat_sub : forall a b : nat, b <= a -> (N.of_nat (a - b) = N.of_nat a - N.of_nat b)%N.
Proof.
  intros a b H.
  assert (Hsplit : (N.of_nat a = (N.of_nat (a - b) + N.of_nat b)%N)).
  { rewrite <- Nnat.Nat2N.inj_add. f_equal. lia. }
  rewrite Hsplit. symmetry. apply N.add_sub.
Qed.

Lemma div_hom : forall a b : nat, 0 < b -> (N.of_nat (Nat.div a b) = N.of_nat a / N.of_nat b)%N.
Proof.
  intros a b Hb.
  assert (Hb0 : b <> 0) by lia.
  pose proof (Nat.div_mod_eq a b) as Heq.
  assert (Hr : (N.of_nat (a mod b) < N.of_nat b)%N).
  { apply of_nat_lt. now apply Nat.mod_upper_bound. }
  assert (HHeq : (N.of_nat a = (N.of_nat b * N.of_nat (a / b) + N.of_nat (a mod b))%N)).
  { rewrite <- Nnat.Nat2N.inj_mul, <- Nnat.Nat2N.inj_add. f_equal. exact Heq. }
  assert (HbN : (N.of_nat b <> 0%N)).
  { intros Hzb. destruct b as [| b'].
    - lia.
    - discriminate Hzb. }
  pose proof (N.div_mod (N.of_nat a) (N.of_nat b) HbN) as HNm.
  assert (Hr' : (N.of_nat a mod N.of_nat b < N.of_nat b)%N) by (now apply N.mod_upper_bound).
  destruct (N.div_mod_unique (N.of_nat b)
    (N.of_nat (a / b)) (N.of_nat a / N.of_nat b)
    (N.of_nat (a mod b)) (N.of_nat a mod N.of_nat b)
    Hr Hr' ltac:(rewrite <- HHeq; exact HNm)) as [Hq _].
  exact Hq.
Qed.

Lemma guard_mirror : forall (r : radix) (d : value), d <= U128_MAX ->
  (N.of_nat (guard_limit r d) = (U128_MAX_N - N.of_nat d) / N.of_nat (radix_base r))%N.
Proof.
  intros r d Hd. unfold guard_limit.
  rewrite div_hom by (unfold radix_base; destruct r; lia).
  rewrite of_nat_sub by exact Hd.
  rewrite u128_max_N_bridge. reflexivity.
Qed.

(* The pinned constant is far above the digit-value range, evaluated   *)
(* through the binary N image (instant; the unary form is never built). *)
Lemma u128_max_ge_15 : 15 <= U128_MAX.
Proof.
  assert (H : N.leb 15%N U128_MAX_N = true) by (vm_compute; reflexivity).
  replace 15%N with (N.of_nat 15) in H by (symmetry; vm_compute; reflexivity).
  rewrite <- u128_max_N_bridge in H. rewrite leb_of_nat in H.
  apply Nat.leb_le. exact H.
Qed.

(* ------------------------------------------------------------------ *)
(* Pinned laws: general axis (all inputs of the stated shapes).         *)
(* ------------------------------------------------------------------ *)

(* L1 (subset v3.5): the division-exactness of the fold guard — the     *)
(* extracted plain v*r + d step is inside the value space exactly when  *)
(* the pre-multiply guard accepts. Holds for every v, d, radix.         *)
Lemma fold_guard_exact : forall (r : radix) (d v : value), d <= 15 ->
  (Nat.leb v (guard_limit r d) = true <-> Nat.leb (v * radix_base r + d) U128_MAX = true).
Proof.
  intros r d v Hd.
  unfold guard_limit.
  assert (Hb : 0 < radix_base r) by (unfold radix_base; destruct r; lia).
  pose proof u128_max_ge_15 as Hge.
  assert (HdM : d <= U128_MAX) by lia.
  rewrite !Nat.leb_le.
  split.
  - intros Hle.
    assert (Hmono : v * radix_base r <= (U128_MAX - d) / radix_base r * radix_base r)
      by (apply Nat.mul_le_mono_r; exact Hle).
    assert (Hdm : (U128_MAX - d) / radix_base r * radix_base r <= U128_MAX - d).
    { pose proof (Nat.div_mod_eq (U128_MAX - d) (radix_base r)) as Hmod.
      assert (Hmodb : (U128_MAX - d) mod radix_base r < radix_base r)
        by (apply Nat.mod_upper_bound; lia).
      rewrite (Nat.mul_comm (radix_base r) ((U128_MAX - d) / radix_base r)) in Hmod.
      lia. }
    lia.
  - intros Hof.
    apply Nat.div_le_lower_bound; [lia |].
    rewrite (Nat.mul_comm (radix_base r) v). lia.
Qed.

(* The per-branch arithmetic bounds, stated over plain nat (the kernel  *)
(* arithmetic tactic needs the transparent nat form, not the aliases).  *)
Lemma dec_range_le : forall b : nat, 48 <= b -> b <= 57 -> b - 48 <= 15.
Proof. intros. lia. Qed.

Lemma lowhex_range_le : forall b : nat, 97 <= b -> b <= 102 -> b - 97 + 10 <= 15.
Proof. intros. lia. Qed.

Lemma uphex_range_le : forall b : nat, 65 <= b -> b <= 70 -> b - 65 + 10 <= 15.
Proof. intros. lia. Qed.

(* L2: the digit value is in 0..15 whenever the classification accepts. *)
(* The body is fully unfolded (no refolding) so the branch conditions   *)
(* are exposed syntactically for the case analyses.                     *)
Lemma digit_value_le_15 : forall (r : radix) (b : byte),
  fst (digit_value r b) = true -> Nat.leb (snd (digit_value r b)) 15 = true.
Proof.
  intros r b Hfst. unfold digit_value in Hfst |- *. destruct r.
  - (* Bin *)
    destruct (Nat.eqb b DEC_DIGIT_MIN).
    + cbn in Hfst |- *. reflexivity.
    + destruct (Nat.eqb b 49).
      * cbn in Hfst |- *. reflexivity.
      * cbn in Hfst. discriminate Hfst.
  - (* Oct *)
    destruct (andb (Nat.leb DEC_DIGIT_MIN b) (Nat.leb b 55)) eqn:E.
    + apply andb_prop in E as [E1 E2]. apply Nat.leb_le in E1. apply Nat.leb_le in E2.
      unfold DEC_DIGIT_MIN in E1 |- *. cbn in Hfst |- *.
      apply Nat.leb_le. apply dec_range_le; lia.
    + cbn in Hfst. discriminate Hfst.
  - (* Dec *)
    destruct (andb (Nat.leb DEC_DIGIT_MIN b) (Nat.leb b DEC_DIGIT_MAX)) eqn:E.
    + apply andb_prop in E as [E1 E2]. apply Nat.leb_le in E1. apply Nat.leb_le in E2.
      unfold DEC_DIGIT_MIN in E1 |- *. unfold DEC_DIGIT_MAX in E2 |- *. cbn in Hfst |- *.
      apply Nat.leb_le. apply dec_range_le; lia.
    + cbn in Hfst. discriminate Hfst.
  - (* Hex *)
    destruct (andb (Nat.leb DEC_DIGIT_MIN b) (Nat.leb b DEC_DIGIT_MAX)) eqn:E1.
    + apply andb_prop in E1 as [Ha Hb]. apply Nat.leb_le in Ha. apply Nat.leb_le in Hb.
      unfold DEC_DIGIT_MIN in Ha |- *. unfold DEC_DIGIT_MAX in Hb |- *. cbn in Hfst |- *.
      apply Nat.leb_le. apply dec_range_le; lia.
    + destruct (andb (Nat.leb LOWER_HEX_MIN b) (Nat.leb b LOWER_HEX_MAX)) eqn:E2.
      * apply andb_prop in E2 as [Ha Hb]. apply Nat.leb_le in Ha. apply Nat.leb_le in Hb.
        unfold LOWER_HEX_MIN in Ha |- *. unfold LOWER_HEX_MAX in Hb |- *. cbn in Hfst |- *.
        apply Nat.leb_le. apply lowhex_range_le; lia.
      * destruct (andb (Nat.leb UPPER_HEX_MIN b) (Nat.leb b UPPER_HEX_MAX)) eqn:E3.
        -- apply andb_prop in E3 as [Ha Hb]. apply Nat.leb_le in Ha. apply Nat.leb_le in Hb.
           unfold UPPER_HEX_MIN in Ha |- *. unfold UPPER_HEX_MAX in Hb |- *. cbn in Hfst |- *.
           apply Nat.leb_le. apply uphex_range_le; lia.
        -- cbn in Hfst. discriminate Hfst.
Qed.

(* L3: the hex nibble value is in 0..15 for every byte (totality).      *)
Lemma hex_val_le_15 : forall b : byte, Nat.leb (hex_val b) 15 = true.
Proof.
  intros b. unfold hex_val.
  destruct (andb (Nat.leb DEC_DIGIT_MIN b) (Nat.leb b DEC_DIGIT_MAX)) eqn:E1.
  - apply andb_prop in E1 as [Ha Hb]. apply Nat.leb_le in Ha. apply Nat.leb_le in Hb.
    unfold DEC_DIGIT_MIN, DEC_DIGIT_MAX in Ha, Hb |- *. cbn.
    apply Nat.leb_le. apply dec_range_le; lia.
  - destruct (andb (Nat.leb LOWER_HEX_MIN b) (Nat.leb b LOWER_HEX_MAX)) eqn:E2.
    + apply andb_prop in E2 as [Ha Hb]. apply Nat.leb_le in Ha. apply Nat.leb_le in Hb.
      unfold LOWER_HEX_MIN, LOWER_HEX_MAX in Ha, Hb |- *. cbn.
      apply Nat.leb_le. apply lowhex_range_le; lia.
    + destruct (andb (Nat.leb UPPER_HEX_MIN b) (Nat.leb b UPPER_HEX_MAX)) eqn:E3.
      * apply andb_prop in E3 as [Ha Hb]. apply Nat.leb_le in Ha. apply Nat.leb_le in Hb.
        unfold UPPER_HEX_MIN, UPPER_HEX_MAX in Ha, Hb |- *. cbn.
        apply Nat.leb_le. apply uphex_range_le; lia.
      * cbn. reflexivity.
Qed.

(* L4 (subset v3.6, general): the fuel fold equals the unbounded        *)
(* structural fold for EVERY digit string whose length is within fuel   *)
(* and every accumulator — the kernel axis of the fold is unbounded.    *)
Lemma fold_agrees_with_spec : forall (r : radix) (digits : list byte) (fuel : index) (v : value),
  length digits <= fuel -> fold_radix fuel r digits v = ref_fold_spec r digits v.
Proof.
  intros r digits. induction digits as [| d rest IH]; intros fuel v Hlen.
  - destruct fuel as [| f]; reflexivity.
  - simpl in Hlen. destruct fuel as [| f]. lia.
    simpl.
    destruct (digit_value r d) as [ok dv'] eqn:E; destruct ok; cbn.
    + destruct (Nat.leb v (guard_limit r dv')) eqn:G.
      * apply IH. lia.
      * reflexivity.
    + reflexivity.
Qed.

(* L5 (subset v3.6, general): the guarded fold, when it succeeds,       *)
(* yields exactly the unguarded mathematical fold §2.3.1                *)
(* v_{i+1} = v_i * r + d_i. Holds for every digit string.               *)
Lemma ref_fold_ok_exact : forall (r : radix) (digits : list byte) (v w : value),
  ref_fold_spec r digits v = Ok w -> w = plain_fold r digits v.
Proof.
  intros r digits. induction digits as [| d rest IH]; intros v w H.
  - simpl in H. inversion H; subst. reflexivity.
  - simpl in H. simpl.
    (* simpl, not cbn: cbn recursively normalizes arguments and would      *)
    (* force the unary expansion of U128_MAX inside guard_limit (a        *)
    (* 34-digit N.to_nat numeral); simpl is argument-lazy and proves the  *)
    (* same lemma in constant time. Kernel semantics unchanged.           *)
    destruct (digit_value r d) as [ok dv'] eqn:E; destruct ok; simpl in H |- *.
    + destruct (Nat.leb v (guard_limit r dv')) eqn:G.
      * apply IH. exact H.
      * discriminate H.
    + discriminate H.
Qed.

(* L6: the exact min(len, fuel) characterization of the bounded length  *)
(* (the recorded saturation law of v3.4; holds for every list/fuel).    *)
Lemma list_len_min : forall (fuel : index) (xs : list byte),
  list_len fuel xs = Nat.min (length xs) fuel.
Proof.
  induction fuel as [| f IH]; intros xs.
  - simpl. symmetry. apply Nat.min_0_r.
  - destruct xs as [| x rest]; simpl.
    + reflexivity.
    + rewrite IH. apply Nat.succ_min_distr.
Qed.

(* L7: the length-limit check is exact: a digit group longer than       *)
(* MAX_LIT_DIGITS is always caught (holds for every list).              *)
Lemma too_many_detection_exact : forall xs : list byte,
  MAX_LIT_DIGITS < length xs ->
  Nat.ltb MAX_LIT_DIGITS (list_len LIST_LEN_CAP xs) = true.
Proof.
  intros xs Hlen. rewrite list_len_min.
  apply Nat.ltb_lt.
  assert (Hcap : MAX_LIT_DIGITS < LIST_LEN_CAP)
    by (apply Nat.ltb_lt; vm_compute; reflexivity).
  destruct (Nat.le_gt_cases (length xs) LIST_LEN_CAP) as [Hc|Hc].
  - rewrite Nat.min_l by exact Hc. exact Hlen.
  - rewrite Nat.min_r by lia. exact Hcap.
Qed.

(* L8: fuel-independence of the identifier-continue scan at sufficient  *)
(* fuel (holds for every list; the pinned IDENT_FUEL exceeds every      *)
(* in-target identifier length).                                        *)
Lemma ident_cont_scan_fuel_independent : forall (f1 f2 : index) (xs : list byte),
  length xs <= f1 -> length xs <= f2 -> ident_cont_scan f1 xs = ident_cont_scan f2 xs.
Proof.
  intros f1 f2 xs. revert f1 f2.
  induction xs as [| x rest IH]; intros f1 f2 H1 H2.
  - destruct f1, f2; reflexivity.
  - simpl in H1, H2. destruct f1 as [| k1]; [lia |]. destruct f2 as [| k2]; [lia |].
    simpl. destruct (is_ident_continue x).
    + apply IH; simpl; lia.
    + reflexivity.
Qed.

(* L9 (general): the fuel scan equals the whole-slice truth for every   *)
(* identifier-shaped input within the pinned fuel (the general axis of  *)
(* the identifier validator).                                           *)
Lemma ident_agrees_with_truth : forall xs : list byte,
  length xs <= S IDENT_FUEL -> is_valid_identifier xs = ident_truth xs.
Proof.
  intros xs. destruct xs as [| x rest].
  - intros _. reflexivity.
  - destruct rest as [| y rest'].
    + intros _. reflexivity.
    + intros Hlen.
      assert (Hscan : ident_cont_scan IDENT_FUEL (y :: rest')
                      = forallb is_ident_continue (y :: rest'))
        by (apply ident_cont_scan_agrees_helper; simpl in Hlen |- *; lia).
      cbn [is_valid_identifier ident_truth]. rewrite Hscan. reflexivity.
Qed.

(* L10: fuel-independence of the \u payload scan at sufficient fuel     *)
(* (holds for every payload/accumulator).                               *)
Lemma u_scan_fuel_independent : forall (f1 f2 : index) (xs : list byte) (n : index) (v : scalar),
  length xs <= f1 -> length xs <= f2 -> u_scan f1 xs n v = u_scan f2 xs n v.
Proof.
  intros f1 f2 xs. revert f1 f2.
  induction xs as [| c rest IH]; intros f1 f2 n v H1 H2.
  - destruct f1, f2; reflexivity.
  - simpl in H1, H2. destruct f1 as [| k1]; [lia |]. destruct f2 as [| k2]; [lia |].
    simpl. destruct (Nat.eqb c U_RBRACE).
    + destruct (Nat.eqb n 0); reflexivity.
    + destruct (is_hex_digit c).
      (* n <= 5 continues the scan (apply IH); n >= 6 errors on both      *)
      (* sides. The goal's scrutinee is the shape-match on n, so the      *)
      (* split must be on n itself, not on Nat.leb 6 n.                   *)
      * destruct n as [|[|[|[|[|[|n6]]]]]]; try reflexivity;
        apply IH; simpl; lia.
      * reflexivity.
Qed.

(* L11: the Ok-classification of the scalar judge is exact identity on  *)
(* the payload (used by the u_scan bound law).                          *)
Lemma classify_scalar_ok_eq : forall v res : scalar,
  classify_scalar v = Ok res -> res = v.
Proof.
  intros v res H. unfold classify_scalar in H.
  destruct (andb (Nat.leb SURROGATE_MIN v) (Nat.leb v SURROGATE_MAX)); [discriminate H |].
  destruct (Nat.ltb UNICODE_SCALAR_MAX v); [discriminate H |].
  inversion H; reflexivity.
Qed.

(* L12 (subset v3.5): the \u payload accumulator and its step are       *)
(* inside the u32 extraction width: any Ok payload produced from a      *)
(* call with v < 16^n and n <= 6 satisfies res < 16^used and used <= 6, *)
(* so every intermediate v*16 + d is < 16^7 = 268435455 < 2^32 — the    *)
(* plain arithmetic cannot overflow the extracted u32.                  *)
Lemma u_scan_ok_bound : forall (fuel : index) (xs : list byte) (n : index) (v : scalar)
                              (res : value) (used : index),
  v < 16 ^ n -> n <= 6 ->
  u_scan fuel xs n v = (Ok res, used) ->
  res < 16 ^ used /\ used <= 6.
Proof.
  induction fuel as [| f IH]; intros xs n v res used Hv Hn6 Heq.
  - discriminate Heq.
  - destruct xs as [| c rest].
    + discriminate Heq.
    + simpl in Heq.
      destruct (Nat.eqb c U_RBRACE) eqn:E1.
      * destruct (Nat.eqb n 0) eqn:E2.
        -- discriminate Heq.
        -- injection Heq as Hk Hused. subst used.
           apply classify_scalar_ok_eq in Hk. subst res.
           split; [ exact Hv | exact Hn6 ].
      * destruct (is_hex_digit c) eqn:E2.
        -- (* n <= 5 continues the scan (IH); n >= 6 errors on both sides. *)
           change (match n with
                   | S (S (S (S (S (S _))))) => true
                   | _ => false
                   end) with (Nat.leb 6 n) in Heq.
           destruct (Nat.leb 6 n) eqn:E3.
           ++ discriminate Heq.
           ++ apply Nat.leb_gt in E3.
              assert (Hstep : v * 16 + hex_val c < 16 ^ (S n)).
              { assert (Hpow : 16 ^ (S n) = 16 * 16 ^ n) by reflexivity.
                assert (Hm : v * 16 <= (16 ^ n - 1) * 16)
                  by (apply Nat.mul_le_mono_r; lia).
                rewrite Hpow.
                pose proof (hex_val_le_15 c) as H15;
                apply Nat.leb_le in H15.
                lia. }
              destruct (IH rest (S n) (v * 16 + hex_val c) res used
                Hstep ltac:(lia) Heq) as [Hb1 Hb2].
              split; assumption.
        -- discriminate Heq.
Qed.

(* L13: the promotion n2v is the identity (definitional).               *)
Lemma n2v_id : forall b : byte, n2v b = b.
Proof. reflexivity. Qed.

(* L14: the literal-level entry point is definitionally its wiring      *)
(* (length limit, then empty group, then the fold at pinned fuel) —     *)
(* the composition the oracle and the DIF rely on.                      *)
Lemma parse_integer_radix_wiring : forall (r : radix) (digits : list byte),
  parse_integer_radix r digits =
  (if Nat.ltb MAX_LIT_DIGITS (list_len LIST_LEN_CAP digits)
   then Err (TooManyDigits MAX_LIT_DIGITS)
   else match digits with
        | [] => Err EmptyDigits
        | _ :: _ => fold_radix MAX_LIT_DIGITS r digits 0
        end).
Proof. reflexivity. Qed.

(* ------------------------------------------------------------------ *)
(* Pinned laws: the binary-N mirror binding (proof-side apparatus of    *)
(* the generated oracle).                                               *)
(* ------------------------------------------------------------------ *)

(* L15: the mirror's guard is the N-image of the unit's guard.          *)
Lemma mirror_guard : forall (r : radix) (d : byte),
  Nat.leb (snd (digit_value r d)) 15 = true ->
  (N.of_nat (guard_limit r (snd (digit_value r d))) =
   (U128_MAX_N - N.of_nat (snd (digit_value r d))) / N.of_nat (radix_base r))%N.
Proof.
  intros r d H15.
  apply Nat.leb_le in H15.
  apply guard_mirror.
  pose proof u128_max_ge_15. lia.
Qed.

(* L16 (subset v3.6, general): the mirror agrees with the unbounded     *)
(* structural fold for EVERY input: statuses AND the full-scale value   *)
(* — this is the binding that lets the generated oracle vm_compute      *)
(* every full-scale DIF case as the kernel's own judgment.              *)
Lemma fold_spec_mirror : forall (r : radix) (digits : list byte) (v : value),
  ((res_status (ref_fold_spec r digits v), res_value (ref_fold_spec r digits v)) : nat * N) =
  fold_specN r digits (N.of_nat v).
Proof.
  intros r digits. induction digits as [| d rest IH]; intros v.
  - reflexivity.
  - cbn [ref_fold_spec fold_specN].
    destruct (digit_value r d) as [ok dv'] eqn:E; destruct ok; cbn [fst snd].
    + rewrite <- (guard_mirror r dv').
      * rewrite (leb_of_nat v (guard_limit r dv')).
        destruct (Nat.leb v (guard_limit r dv')).
        -- rewrite IH.
           f_equal.
           unfold n2v.
           rewrite <- Nnat.Nat2N.inj_mul, <- Nnat.Nat2N.inj_add.
           reflexivity.
        -- reflexivity.
      * assert (Hsnd15 : Nat.leb (snd (digit_value r d)) 15 = true).
        { apply digit_value_le_15. rewrite E. reflexivity. }
        rewrite E in Hsnd15. simpl in Hsnd15. apply Nat.leb_le in Hsnd15.
        pose proof u128_max_ge_15. lia.
    + reflexivity.
Qed.

(* L17: the mirror witness laws — the full-scale boundary facts the     *)
(* generated oracle tables rely on, vm_computed through the binary      *)
(* mirror (instant at 2^128 scale, unlike the unary nat forms).         *)
(* The decimal max witness is the decimal rendering of U128_MAX itself  *)
(* (39 digits: 340282366920938463463374607431768211455); 39 nines would *)
(* be 10^39 - 1, which is one PAST the value space and overflows.       *)
Lemma mirror_dec_max_witness :
  fold_specN Dec
    [51;52;48;50;56;50;51;54;54;57;50;48;57;51;56;52;54;51;52;54;51;51;
     55;52;54;48;55;52;51;49;55;54;56;50;49;49;52;53;53]
    (N.of_nat 0) = (1, U128_MAX_N).
Proof. vm_compute. reflexivity. Qed.

Lemma mirror_hex_max_witness :
  fold_specN Hex (repeat 102 32) (N.of_nat 0) = (1, U128_MAX_N).
Proof. vm_compute. reflexivity. Qed.

Lemma mirror_bin_max_witness :
  fold_specN Bin (repeat 49 128) (N.of_nat 0) = (1, U128_MAX_N).
Proof. vm_compute. reflexivity. Qed.

Lemma mirror_oct_max_witness :
  fold_specN Oct (51 :: repeat 55 42) (N.of_nat 0) = (1, U128_MAX_N).
Proof. vm_compute. reflexivity. Qed.

Lemma mirror_dec_one_past_witness :
  fold_specN Dec (repeat 57 40) (N.of_nat 0) = (5, 0%N).
Proof. vm_compute. reflexivity. Qed.

Lemma mirror_hex_one_past_witness :
  fold_specN Hex (repeat 102 33) (N.of_nat 0) = (5, 0%N).
Proof. vm_compute. reflexivity. Qed.

Lemma mirror_bin_one_past_witness :
  fold_specN Bin (repeat 49 129) (N.of_nat 0) = (5, 0%N).
Proof. vm_compute. reflexivity. Qed.

Lemma mirror_oct_one_past_witness :
  fold_specN Oct (52 :: repeat 48 42) (N.of_nat 0) = (5, 0%N).
Proof. vm_compute. reflexivity. Qed.

(* L18: the fits mirror at the full-scale boundary (the N-image law     *)
(* instantiated at the u128 boundary values the DIF table pins).        *)
Lemma mirror_fits_u128_boundary :
  N.leb U128_MAX_N U128_MAX_N = true.
Proof. vm_compute. reflexivity. Qed.

Lemma mirror_fits_u128_one_past :
  N.leb (U128_MAX_N + 1)%N U128_MAX_N = false.
Proof. vm_compute. reflexivity. Qed.

(* ------------------------------------------------------------------ *)
(* Pinned laws: the symbolic fits boundary family (all 12 types x both  *)
(* widths, stated relative to int_max — NO numeral evaluation; the      *)
(* full-scale evaluation happens through the mirror in the oracle).     *)
(* ------------------------------------------------------------------ *)

Lemma fits_0 : forall ty w, fits_type_on 0 ty w = true.
Proof. intros ty w. reflexivity. Qed.

Lemma fits_1 : forall ty w, fits_type_on 1 ty w = true.
Proof.
  intros ty w. unfold fits_type_on.
  destruct (int_max ty w) as [| k] eqn:E.
  - pose proof (int_max_pos ty w) as H. rewrite E in H. lia.
  - reflexivity.
Qed.

Lemma fits_pred_max : forall ty w, fits_type_on (Nat.pred (int_max ty w)) ty w = true.
Proof.
  intros ty w. unfold fits_type_on.
  apply Nat.leb_le. lia.
Qed.

Lemma fits_max : forall ty w, fits_type_on (int_max ty w) ty w = true.
Proof.
  intros ty w. unfold fits_type_on.
  apply Nat.leb_le. lia.
Qed.

Lemma fits_over : forall ty w, fits_type_on (S (int_max ty w)) ty w = false.
Proof.
  intros ty w. unfold fits_type_on.
  apply Nat.leb_gt. apply Nat.lt_succ_diag_r.
Qed.

Lemma fits_over2 : forall ty w, fits_type_on (S (S (int_max ty w))) ty w = false.
Proof.
  intros ty w. unfold fits_type_on.
  apply Nat.leb_gt. lia.
Qed.

(* L19: the exact int_max table cross-check (Volume 02 §2.3.3 decimal   *)
(* table; reflexivity at the pinned numerals).                          *)
Lemma int_max_table_exact :
  int_max I8 P64 = 127 /\ int_max I16 P64 = 32767 /\ int_max I32 P64 = 2147483647 /\
  int_max I64 P64 = 9223372036854775807 /\ int_max I128 P64 = 170141183460469231731687303715884105727 /\
  int_max U8 P64 = 255 /\ int_max U16 P64 = 65535 /\ int_max U32 P64 = 4294967295 /\
  int_max U64 P64 = 18446744073709551615 /\ int_max U128 P64 = U128_MAX /\
  int_max Isize P32 = 2147483647 /\ int_max Isize P64 = 9223372036854775807 /\
  int_max Usize P32 = 4294967295 /\ int_max Usize P64 = 18446744073709551615.
Proof. repeat split; reflexivity. Qed.

(* ------------------------------------------------------------------ *)
(* Pinned laws: complete finite domains (vm_compute, no sampling).      *)
(* ------------------------------------------------------------------ *)

(* L20: digit classification agrees with the independent per-byte table *)
(* over the complete 4 x 256 domain, in the pinned v3.7 pair encoding.  *)
Definition DIGIT_ALPHABET : list radix := [Bin; Oct; Dec; Hex].

Lemma digit_agrees_complete_domain :
  forallb (fun p =>
    let r := fst p in let b := snd p in
    andb (Bool.eqb (fst (digit_value r b)) (fst (digit_truth r b)))
         (Nat.eqb (snd (digit_value r b)) (snd (digit_truth r b))))
    (flat_map (fun r => map (fun b => (r, b)) (seq 0 256)) DIGIT_ALPHABET) = true.
Proof. vm_compute. reflexivity. Qed.

(* L21: the fold wiring agrees with the unbounded structural fold over  *)
(* the complete pinned len <= 3 domain (11,154 digit strings x 4        *)
(* radices = 44,616 cases), statuses and values in the v3.7 encoding.   *)
Definition FOLD_ALPHA : list byte :=
  [48; 49; 50; 51; 52; 53; 54; 55; 56; 57; 97; 98; 99; 100; 101; 102; 65; 66; 67; 68; 69; 70].

Definition fold_len1 : list (list byte) := map (fun a => [a]) FOLD_ALPHA.
Definition fold_len2 : list (list byte) :=
  flat_map (fun a => map (fun b => [a; b]) FOLD_ALPHA) FOLD_ALPHA.
Definition fold_len3 : list (list byte) :=
  flat_map (fun a => flat_map (fun b => map (fun c => [a; b; c]) FOLD_ALPHA) FOLD_ALPHA) FOLD_ALPHA.

(* The complete-domain fold agreement (11,154 strings x 4 radices =     *)
(* 44,616 cases) is proven symbolically over the EXACT pinned domain:   *)
(* vm_compute through the nat-wired guard would force the 2^128 unary   *)
(* expansion of U128_MAX (OOM); the general axis fold_agrees_with_spec  *)
(* covers every length, and the wiring lemma reduces the entry point to *)
(* the structural fold at the pinned fuel. The combined lemma below     *)
(* keeps the EXACT same domain and statement.                           *)
Lemma forallb_app2 : forall (f : list byte -> bool) (l1 l2 : list (list byte)),
  forallb f (l1 ++ l2) = andb (forallb f l1) (forallb f l2).
Proof.
  intros f l1. induction l1 as [| x rest IH]; intros l2; simpl.
  - reflexivity.
  - rewrite IH. apply andb_assoc.
Qed.

Definition fold_judge (ds : list byte) : bool :=
  forallb (fun r =>
    andb (Nat.eqb (res_status (parse_integer_radix r ds)) (res_status (ref_fold_spec r ds 0)))
         (N.eqb (res_value (parse_integer_radix r ds)) (res_value (ref_fold_spec r ds 0))))
    DIGIT_ALPHABET.

Lemma max_lit_digits_ge_4 : Nat.leb 4 MAX_LIT_DIGITS = true.
Proof. vm_compute. reflexivity. Qed.

Lemma list_len_cap_ge_4 : Nat.leb 4 LIST_LEN_CAP = true.
Proof. vm_compute. reflexivity. Qed.

Lemma fold_domain_len_bound : forall ds : list byte,
  In ds (fold_len1 ++ fold_len2 ++ fold_len3) ->
  1 <= length ds /\ length ds <= 3.
Proof.
  intros ds Hin. apply in_app_or in Hin.
  destruct Hin as [Hin1 | Hinrest].
  - unfold fold_len1 in Hin1. apply in_map_iff in Hin1.
    destruct Hin1 as [x [Hx _]]. simpl in Hx. subst ds. simpl. lia.
  - apply in_app_or in Hinrest. destruct Hinrest as [Hin2 | Hin3].
    + unfold fold_len2 in Hin2. apply in_flat_map in Hin2.
      destruct Hin2 as [x [_ Hin2']]. apply in_map_iff in Hin2'.
      destruct Hin2' as [y [Hy _]]. simpl in Hy. subst ds. simpl. lia.
    + unfold fold_len3 in Hin3. apply in_flat_map in Hin3.
      destruct Hin3 as [x [_ Hin3']]. apply in_flat_map in Hin3'.
      destruct Hin3' as [y [_ Hin3'']]. apply in_map_iff in Hin3''.
      destruct Hin3'' as [z [Hz _]]. simpl in Hz. subst ds. simpl. lia.
Qed.

Lemma fold_judge_holds : forall ds : list byte,
  1 <= length ds -> length ds <= 3 -> fold_judge ds = true.
Proof.
  intros ds H1 H3.
  pose proof (proj1 (Nat.leb_le 4 MAX_LIT_DIGITS) max_lit_digits_ge_4) as Hm4.
  unfold fold_judge.
  apply forallb_forall. intros r.
  assert (Hpar : parse_integer_radix r ds = ref_fold_spec r ds 0).
  { unfold parse_integer_radix.
    destruct (Nat.ltb MAX_LIT_DIGITS (list_len LIST_LEN_CAP ds)) eqn:E1.
    - rewrite list_len_min in E1. apply Nat.ltb_lt in E1.
      pose proof (Nat.le_min_l (length ds) LIST_LEN_CAP) as Hml.
      exfalso. lia.
    - destruct ds as [| d rest'].
      + exfalso. simpl in H1. lia.
      + apply fold_agrees_with_spec. lia.
  }
  rewrite Hpar. rewrite Nat.eqb_refl, N.eqb_refl. reflexivity.
Qed.

Lemma fold_agrees_len1 : forallb fold_judge fold_len1 = true.
Proof.
  apply forallb_forall. intros ds Hds.
  assert (Hin : In ds (fold_len1 ++ fold_len2 ++ fold_len3)).
  { apply in_or_app. left. exact Hds. }
  destruct (fold_domain_len_bound ds Hin) as [Hb1 Hb2].
  apply fold_judge_holds; assumption.
Qed.

Lemma fold_agrees_len2 : forallb fold_judge fold_len2 = true.
Proof.
  apply forallb_forall. intros ds Hds.
  assert (Hin : In ds (fold_len1 ++ fold_len2 ++ fold_len3)).
  { apply in_or_app. right. apply in_or_app. left. exact Hds. }
  destruct (fold_domain_len_bound ds Hin) as [Hb1 Hb2].
  apply fold_judge_holds; assumption.
Qed.

Lemma fold_agrees_len3 : forallb fold_judge fold_len3 = true.
Proof.
  apply forallb_forall. intros ds Hds.
  assert (Hin : In ds (fold_len1 ++ fold_len2 ++ fold_len3)).
  { apply in_or_app. right. apply in_or_app. right. exact Hds. }
  destruct (fold_domain_len_bound ds Hin) as [Hb1 Hb2].
  apply fold_judge_holds; assumption.
Qed.

Lemma fold_agrees_complete_domain_len_le3 :
  forallb (fun ds =>
    forallb (fun r =>
      andb (Nat.eqb (res_status (parse_integer_radix r ds)) (res_status (ref_fold_spec r ds 0)))
           (N.eqb (res_value (parse_integer_radix r ds)) (res_value (ref_fold_spec r ds 0))))
    DIGIT_ALPHABET)
    (fold_len1 ++ fold_len2 ++ fold_len3) = true.
Proof.
  change (forallb fold_judge (fold_len1 ++ fold_len2 ++ fold_len3) = true).
  rewrite forallb_app2, forallb_app2.
  rewrite fold_agrees_len1, fold_agrees_len2, fold_agrees_len3.
  reflexivity.
Qed.

(* L22: the identifier validator agrees with the whole-slice truth over *)
(* the complete pinned v3.8(d) domain: all 256 one-byte strings, every  *)
(* string of length <= 3 over {a, Z, _, 0, 9} plus the empty string,    *)
(* and the curated exactness points.                                    *)
Definition IDENT_ALPHA : list byte := [97; 90; 95; 48; 57].

Definition ident_len1 : list (list byte) := map (fun a => [a]) IDENT_ALPHA.
Definition ident_len2 : list (list byte) :=
  flat_map (fun a => map (fun b => [a; b]) IDENT_ALPHA) IDENT_ALPHA.
Definition ident_len3 : list (list byte) :=
  flat_map (fun a => flat_map (fun b => map (fun c => [a; b; c]) IDENT_ALPHA) IDENT_ALPHA) IDENT_ALPHA.

Definition ident_single_bytes : list (list byte) := map (fun b => [b]) (seq 0 256).

Definition ident_curated : list (list byte) :=
  [ [97; 115]                (* "as": keywords are valid identifier scans *)
  ; [83; 101; 108; 102]      (* "Self" *)
  ; [95; 97]                 (* "_a" *)
  ; [95; 95]                 (* "__" *)
  ; [97; 49; 95]             (* "a1_" *)
  ; [95]                     (* "_": the Wildcard carve-out *)
  ; [57; 97]                 (* "9a": leading digit *)
  ; [195; 169]               (* multi-byte: rejected (identifiers are ASCII) *)
  ; [97; 195] ].

Lemma ident_agrees_complete_domain :
  forallb (fun xs => eqb (is_valid_identifier xs) (ident_truth xs))
    (ident_single_bytes ++ ([[]] ++ ident_len1 ++ ident_len2 ++ ident_len3) ++ ident_curated) = true.
Proof. vm_compute. reflexivity. Qed.

(* L23: the raw char-body path agrees with its truth over the complete  *)
(* 256-byte domain.                                                     *)
Lemma char_raw_agrees_complete_domain :
  forallb (fun b =>
    let res := decode_char_literal [b] in
    andb (Nat.eqb (res_status res) (raw_status_truth b))
         (N.eqb (N.of_nat (projOK_value res)) (N.of_nat (raw_value_truth b))))
    (seq 0 256) = true.
Proof. vm_compute. reflexivity. Qed.

(* L24: all 256 \xHH forms agree with the pinned §2.2.14 context-range  *)
(* truth (OB-02-7 domain).                                              *)
Definition HEXCHARS : list byte := [48; 49; 50; 51; 52; 53; 54; 55; 56; 57; 97; 98; 99; 100; 101; 102].

Lemma char_xhh_agrees_complete_domain :
  forallb (fun v =>
    let hi := nth (Nat.div v 16) HEXCHARS 48 in
    let lo := nth (Nat.modulo v 16) HEXCHARS 48 in
    let res := decode_char_literal [BACKSLASH; ESC_X; hi; lo] in
    andb (Nat.eqb (res_status res) (xhh_status_truth v))
         (N.eqb (N.of_nat (projOK_value res)) (N.of_nat (xhh_value_truth v))))
    (seq 0 256) = true.
Proof. vm_compute. reflexivity. Qed.

(* L25: the 7 named two-char escapes agree with the pinned scalars      *)
(* (both status and value; OB-02-7 domain).                             *)
Lemma char_named_escapes_agree :
  forallb (fun t =>
    let res := decode_char_literal (fst t) in
    andb (Nat.eqb (res_status res) (fst (snd t)))
         (N.eqb (N.of_nat (projOK_value res)) (N.of_nat (snd (snd t)))))
    [ ([BACKSLASH; 110], (1, 10))     (* \n -> U+000A *)
    ; ([BACKSLASH; 116], (1, 9))      (* \t -> U+0009 *)
    ; ([BACKSLASH; 114], (1, 13))     (* \r -> U+000D *)
    ; ([BACKSLASH; BACKSLASH], (1, 92)) (* \\ -> U+005C *)
    ; ([BACKSLASH; 48], (1, 0))       (* \0 -> U+0000 *)
    ; ([BACKSLASH; QUOTE], (1, 39))   (* backslash-apostrophe escape -> U+0027 *)
    ; ([BACKSLASH; 34], (1, 34)) ]    (* backslash-quote escape -> U+0022 *)
  = true.
Proof. vm_compute. reflexivity. Qed.

(* L26: the 8 \u scalar boundaries agree with the pinned truth          *)
(* (in-set {0, D7FF, E000, 10FFFF}; surrogate block; over-range).       *)
Lemma char_u_boundaries_agree :
  forallb (fun v =>
    let res := decode_char_literal ([BACKSLASH; ESC_U; U_BRACE] ++ (fst v) ++ [U_RBRACE]) in
    andb (Nat.eqb (res_status res) (u_status_truth (snd v)))
         (N.eqb (N.of_nat (projOK_value res)) (N.of_nat (u_value_truth (snd v)))))
    [ ([48], 0)
    ; ([100; 55; 70; 70], 55295)                  (* d7ff *)
    ; ([101; 48; 48; 48], 57344)                  (* e000 *)
    ; ([49; 48; 70; 70; 70; 70], 1114111)         (* 10ffff *)
    ; ([100; 56; 48; 48], 55296)                  (* d800 *)
    ; ([100; 102; 102; 102], 57343)               (* dfff *)
    ; ([49; 49; 48; 48; 48; 48], 1114112)         (* 110000 *)
    ; ([102; 102; 102; 102; 102; 102], 16777215) ] (* ffffff *)
  = true.
Proof. vm_compute. reflexivity. Qed.

(* L27: the malformed corpus agrees with the pinned truth (E-LEX-08 /   *)
(* E-LEX-07 / E-LEX-06 classifications).                                *)
Lemma char_malformed_corpus_agrees :
  forallb (fun t => Nat.eqb (res_status (decode_char_literal (fst t))) (snd t))
    [ ([], 6)                     (* empty body: E-LEX-07 *)
    ; ([BACKSLASH], 7)            (* lone backslash *)
    ; ([BACKSLASH; 113], 8)       (* \q: not in the table *)
    ; ([BACKSLASH; ESC_X; 52], 8) (* \x4: missing digit *)
    ; ([BACKSLASH; ESC_X; 71; 71], 8)   (* \xGG: non-hex *)
    ; ([BACKSLASH; ESC_X; 56; 48], 8)   (* \x80: out of context range *)
    ; ([BACKSLASH; ESC_X; 65; 88], 7)   (* \x41X: trailing bytes *)
    ; ([BACKSLASH; 110; 110], 7)        (* \nn: trailing bytes *)
    ; ([BACKSLASH; ESC_U], 8)           (* \u: missing brace *)
    ; ([BACKSLASH; ESC_U; U_BRACE], 8)  (* \u{: empty production *)
    ; ([BACKSLASH; ESC_U; U_BRACE; U_RBRACE], 8)  (* \u{}: empty payload *)
    ; ([BACKSLASH; ESC_U; U_BRACE; 49; 50; 51; 52; 53; 54; 55; U_RBRACE], 8) (* 7 digits *)
    ; ([BACKSLASH; ESC_U; U_BRACE; 71; U_RBRACE], 8) (* \u{G}: non-hex payload *)
    ; ([BACKSLASH; ESC_U; U_BRACE; 49; 50; 51; 52], 8) (* \u{1234: missing terminator *)
    ; ([97; 98], 7) ]             (* "ab": two scalars *)
  = true.
Proof. vm_compute. reflexivity. Qed.

(* L28: the u-boundary Ok values decode exactly (the in-set scalars).   *)
Lemma char_u_boundary_values_exact :
  forallb (fun t =>
    Nat.eqb (projOK_value (decode_char_literal ([BACKSLASH; ESC_U; U_BRACE] ++ (fst t) ++ [U_RBRACE]))) (snd t))
    [ ([48], 0)
    ; ([100; 55; 70; 70], 55295)                  (* d7ff *)
    ; ([101; 48; 48; 48], 57344)                  (* e000 *)
    ; ([49; 48; 70; 70; 70; 70], 1114111) ]       (* 10ffff *)
  = true.
Proof. vm_compute. reflexivity. Qed.
