# Qwen4-35B-A3B Stage-2 MHSP v2 Student v4 (`qwen4_stage2_mhsp_v2_student_v4`)

Paired evidence-discrimination polish (30 steps, ~25 min) initialized from **`student_v2 / checkpoint-40`** (`0ebab665...`, `Wu = 55.80% [279/500]`, `non_abs = 56.81% [267/470]`, `_abs = 12/30`, `FA = 2.98%`, `L120 = 0.2918 / 0.3083`, `v8/140` lineage) to repair BOTH root defects identified in the Qwen4 forensic audit: (1) near-miss entity/attribute sufficiency discrimination (`_abs`) and (2) chronological knowledge-update conflict resolution (`knowledge-update`).

## 1. Exact Paired Evidence-Discrimination Spec (`480` draws = `30` steps × `16` draws/step)

- **Init & frozen unmerged teacher:** `qwen4_stage2_mhsp_v2_student_v2_ckpt40` (`0ebab665...`, QSA 10-layer `r=64`, MHSP v2 `K4/V8 L35 Q8 + int8_g32 rec`, `11` state + `5` text slots/step).
- **Schedule:** `30` steps, `lr = 2e-6`, `3`-step warmup, cosine decay to `0.1x`, `save_steps = 10` (`checkpoint-{10,20,30}`).
- **Data mix (`100% commercial_clean`, zero `#2249` datasets, zero LongMemEval data/session IDs, `0` pair-split overlap):**
  - **`336` ordinary commercial-clean replay draws** (retain clean-support privileged KL `0.35` with `HYP-031` refusal filter `cutoff = 0.15`, light `anti_refusal = 0.08 @ p = 0.25`, and `v3` plain/empty anchors `plain_anchor_prob = 0.90, weight = 0.75`, `empty_anchor_prob = 0.35, weight = 0.25` for `GC >= 36/40`).
  - **`72` matched discrimination pairs (`144` paired draws, all placed on quantized `state = True` slots):**
    1. **`36` Sufficiency pairs (`72` draws = `36` pos + `36` neg = `7.5%` negative fraction):** matched `(w21_nearmiss_pos_twin, w21_nearmiss_abs_twin)` pairs with identical question and distractors; negative preserves the explicit insufficient-evidence explanation (`"I cannot determine that from the provided memories — [mem:...] mentions ..., but does not state ..."`) alongside class-balanced `abstain_brier = 0.50` and `tok2m = 0.35`.
    2. **`36` Chronological Update pairs (`72` draws = `36` fwd + `36` rev):** derived from `w21_knowledge_update`, keeping conflicting dated facts, reversing which value is newest by chronology across the pair, randomizing physical block order independently of chronology, and **bypassing `w21_conclusion()`** so every paired update target explicitly cites both previous and current values with dates and `[mem:id]` citations.
- **Critical loss gating on all `144` paired draws:**
  - **Anti-refusal UL DISABLED** (`anti_refusal_masked = 144`).
  - **Clean-support privileged KL DISABLED** (`priv_kl_masked = 144`; privileged KL runs only on the `336` ordinary replay draws).

## 2. Launch Command

```bash
PYTHONPATH=$MINDFALL_TRAIN:$HYBRID_CODE:$RUN_DIR python3 $RUN_DIR/student.py \
  --model-path $MODEL_DIR \
  --data $DATA_DIR \
  --init-adapter $S2V2_CKPT40 \
  --skip-vram-ramp \
  --output-dir $RUN_DIR/train
```
