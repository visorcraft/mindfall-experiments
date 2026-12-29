# Qwen4-35B-A3B Stage-2 MHSP v2 Student v4 From Base (`qwen4_stage2_mhsp_v2_student_v4_from_base`)

Orthogonal direct-from-Frozen-Base Stage-2 MHSP v2 paired evidence-discrimination run (`40` steps, `640` draws, fresh QSA-10L `r=64` LoRA, zero `v8` init, zero `v8` `priv_kl`) designed to preserve Frozen Base Qwen4's strong `knowledge-update` (`74.36%`) and `_abs` (`80.0%`) while cutting Frozen Base's `30.0%` false abstentions under full MHSP v2 quantization (`K4/V8 L35 Q8 + int8_g32 rec`).

## 1. Exact Spec (`640` draws = `40` steps × `16` draws/step)

- **Init:** Fresh QSA-10L `r=64` LoRA (`alpha=128`, `dropout=0`, `q/k/v/o_proj` on layers `[3,7,11,15,19,23,27,31,35,39]`, `13,762,560` FP32 trainable params) directly on stock Frozen Base `Qwen/Qwen4-35B-A3B` (`priv_kl = 0.0`, no `v8` teacher).
- **Schedule:** `40` steps (`save_steps = 10` -> `10/20/30/40`), **`lr = 1e-5`**, `4`-step warmup, cosine decay to `0.1x`, `11` quantized MHSP v2 state + `5` text slots per step (`440` state + `200` text).
- **Data mix (`100% commercial_clean`, zero `#2249` datasets, zero LongMemEval data/session IDs, `0` pair-split overlap):**
  - **`448` ordinary commercial-clean replay draws** (light-to-moderate `anti_refusal = 0.25 @ p = 0.50` to cut Frozen Base's `30.0%` FA, plus stock-base `plain_anchor = 0.90/0.75` and `empty_anchor = 0.35/0.25` for `GC >= 36/40`).
  - **`96` matched discrimination pairs (`192` paired draws, all on quantized `state = True` slots):**
    1. **`48` Sufficiency pairs (`96` draws = `48` pos + `48` neg = `7.5%` negs):** matched `(w21_nearmiss_pos_twin, w21_nearmiss_abs_twin)` preserving explicit insufficient-evidence explanations + `abstain_brier = 0.50`, `tok2m = 0.35`.
    2. **`48` Chronological Update pairs (`96` draws = `48` fwd + `48` rev):** derived from `w21_knowledge_update`, reversing chronology across the pair, randomizing physical block order independently, and **bypassing `w21_conclusion()`** on `96/96` draws.
- **Hard loss gating:** `anti_refusal_masked = 192`, `priv_kl = 0.0` (disabled globally and on all `192` paired draws), `w21_conclusion_bypassed = 96`.

## 2. Launch Command

```bash
PYTHONPATH=$MINDFALL_TRAIN:$HYBRID_CODE:$RUN_DIR python3 $RUN_DIR/student.py \
  --model-path $MODEL_DIR \
  --data $DATA_DIR \
  --skip-vram-ramp \
  --output-dir $RUN_DIR/train
```
