# Qwen4-35B-A3B Stage-2 MHSP v2 Student v3 (`qwen4_stage2_mhsp_v2_student_v3`)

Fast 30-step (~25 min) abstention-calibration polish initialized directly from **`student_v2 / checkpoint-40`** (`0ebab665...`, `Wu = 55.80% [279/500]`, `non_abs = 56.81% [267/470]`, `_abs = 12/30`, `FA = 2.98%`, `L120 = 0.2918 / 0.3083`) to close the final `5–6` question gap above `Frozen Base + Text RAG` (`56.80%`, `FA = 30.00%`) while preserving `non_abs >= 56.5%` and recovering `GenCap >= 36/40`.

## 1. Root-Cause Diagnosis (`student_v2 / ckpt-40` vs `student_v1 / ckpt-50..60`)

- `student_v2 / ckpt-40` already achieves **`100%` of `v8/140`'s `non_abs` (`267/470 = 56.81%`, `+7` Qs over `Frozen Base + RAG`)** under full MHSP v2 quantization (`K4/V8, L35 Q8` + `int8_g32` rec) with `FA = 2.98% (14/470)`.
- Its sole gap to `>= 57.5%` is `_abs = 12/30` (`canon = 0/30`): `student_v2`'s `455` refusal-UL draws (`0.25 @ p=0.50`) still outweighed its `36` negative draws (`3.75%`) by `12.6x`. Of the `18/30` missed `_abs` items, `17/18` are `multi-session (7)`, `knowledge-update (5)`, and `temporal-reasoning (5)` near-miss hallucinations.

## 2. Surgical `student_v3` Polish Knobs (`30` steps = `480` draws, `save_steps = 10`)

- **Init & frozen unmerged teacher:** `qwen4_stage2_mhsp_v2_student_v2_ckpt40` (`0ebab665...`, `priv_kl = 0.35`, `HYP-031` `priv_kl_filter_refusals = true`, `cutoff = 0.15`) — locks `non_abs` at `~265–268/470` with zero re-adaptation overhead.
- **LR:** `3e-6`, `3`-step warmup, cosine decay to `0.1x` over `30` steps (`checkpoint-{10,20,30}`).
- **Diversified negative quota (`48 / 480 = 10.0%`, evenly spaced across 30 steps):** `24 w21_nearmiss_abs_twin` + `6 personal_missing` + `9 incomplete_w21_temporal_reasoning` + `9 incomplete_personal_aggregate` (zero ID/question overlap with positives; all canonical `"I cannot determine the answer from the provided memory."`).
- **Class-balanced abstention calibration:** `abstain_brier_weight = 0.65` + `abstain_token2_margin_weight = 0.45` (`4021` vs `635`) on negatives; `hard_pos_brier_weight = 0.03` on non-refusal-starting positives; light `anti_refusal_weight = 0.08 @ p = 0.25` across all 13 prefixes, keeping `bare_eos = 0.50` and `repeat_cite = 0.35` at `p = 1.0`.
- **GenCap recovery:** `plain_anchor_prob = 0.90`, `plain_anchor_weight = 0.75` (up from `0.85 / 0.60` in `v2`).

## 3. Launch Command

```bash
PYTHONPATH=$MINDFALL_TRAIN:$HYBRID_CODE:$RUN_DIR python3 $RUN_DIR/student.py \
  --model-path $MODEL_DIR \
  --data $DATA_DIR \
  --init-adapter $S2V2_CKPT40 \
  --skip-vram-ramp \
  --output-dir $RUN_DIR/train
```
