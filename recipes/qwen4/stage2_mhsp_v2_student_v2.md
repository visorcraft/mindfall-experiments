# Qwen4-35B-A3B Stage-2 MHSP v2 Student v2 (`qwen4_stage2_mhsp_v2_student_v2`)

Contingency Stage-2 MHSP v2 QAT student initialized from clean Stage-1 **`v8 / checkpoint-140`** (`d81c5259...`, `non_abs Wu = 56.81% [267/470]`, `FA = 1.06% [5/470]`, `par = 0`, `GC = 37/40`, `Locked-120 = 0.2791 / 0.3104`) with calibrated abstention supervision to lift `_abs` (`5/30 -> ~18–22/30`) while preserving `v8/140`'s `56.81%` `non_abs` under full MHSP v2 quantization (`K4/V8, L35 K8/V8` QSA KV + `int8_g32` GDN recurrent states).

## 1. Motivation & Trace-Backed Diff vs `student_v1`

- **`student_v1` (off `v7/140`):** `ckpt-10` (`54.60%`, `non_abs 54.68%`, `_abs 16/30`, `FA 8.30%`, `par=104`) and `ckpt-30` (`54.20%`, `non_abs 54.68%`, `_abs 14/30`, `FA 7.02%`, `par=95`) preserved `100%` of `v7/140`'s `non_abs` (`257/470`), capping total Wu below `Frozen Base + RAG` (`56.80%`, `non_abs 55.32%`, `_abs 24/30`, `FA 30.00%`).
- **`v8/140` advantage:** `+10` answerable questions over `v7/140` and `student_v1` (`267/470` vs `257/470`: `multi-session +8`, `single-session-preference +3`, `temporal-reasoning +2`) and `+7` over `Frozen Base + RAG` (`260/470`), with `0` hedged/partial refusals (`vs 50` on `student_v1 ckpt-10`) and `FA = 1.06%`. Its sole gap is `_abs = 5/30` (`0/30` canonical `"I cannot determine..."`; `24/30` near-miss entity hallucinations) caused by `anti_refusal_weight = 0.80` at `p = 1.0` with `~2%` negatives and zero abstention Brier/margin calibration.
- **Surgical `student_v2` recipe changes (everything else identical to GPU-proven `student_v1`):**
  1. **Parent & teacher:** `qwen4_stage1_text_teacher_v44bal7_v8_ckpt140` (`d81c5259...`, unmerged `teacher` adapter, `priv_kl = 0.35`, `HYP-031` `priv_kl_filter_refusals = true`, `cutoff = 0.15`).
  2. **Diversified negative quota (`36 / 960 = 3.75%`, evenly spaced across 60 steps):** `20 w21_nearmiss_abs_twin` + `4 personal_missing` + `6 incomplete_w21_temporal_reasoning` + `6 incomplete_personal_aggregate` (synthesized deterministically by dropping one required support chunk from disjoint multi-support rows, zero ID/question overlap with positives; all normalized to canonical `"I cannot determine the answer from the provided memory."`).
  3. **Class-balanced abstention Brier + token-2 margin (avoiding `brier_class_imbalance`):** `abstain_brier_weight = 0.50` and `abstain_token2_margin_weight = 0.35` (`cannot` `4021` vs `do` `635`) on negatives; `hard_pos_brier_weight = 0.04` on non-refusal-starting positives (`924 * 0.04 = 37.0` vs `36 * 0.50 = 18.0`).
  4. **Dialed-back anti-refusal UL:** `anti_refusal_weight = 0.25` at `anti_refusal_prob = 0.50` across all 13 prefixes (including `"I can only..."`), retaining `bare_eos_weight = 0.50` and `repeat_cite_weight = 0.35` at `p = 1.0`.

## 2. Architecture & Training Contract

- **LoRA scope:** `qsa_10L_r64` (`r=64`, `alpha=128`, `dropout=0`, `q_proj, k_proj, v_proj, o_proj` on QSA layers `[3, 7, 11, 15, 19, 23, 27, 31, 35, 39]`, `13,762,560` trainable params across `80` tensors; `layers.1.ple.ple_embedding` frozen on CPU; 40-layer cache-safe MLP checkpointing).
- **Schedule:** `60` optimizer steps (`960` draws = `660` quantized MHSP v2 state + `300` text RAG; `11` state + `5` text per step; `96` CF428 positive draws = `48` pairs; `36` diversified negatives), `lr = 4e-6`, `4`-step warmup, cosine decay to `0.1x`, `save_steps = 10` (`checkpoint-{10..60}`).
- **Data hygiene:** `100% commercial_clean`, zero held-out eval leakage (`0/120` Locked-120 and `0/500` LME-500 8-gram overlap on block prompts; `0` held-out CF bank rows).

## 3. Verification & Launch Commands

All CPU/VJP proofs (`13/13` analytical gradients `max_err < 5e-9`, bit-exact `int8_g32` codec, 4L mini Qwen4 Two-Pass VJP + MHSP v2 STE parity `max_err < 1e-9`, PEFT teacher freeze, `suite.py` arm/isolation probe, deterministic 60-step stream + step-30 resume) and `trial-db check --model qwen4_35b` pass before GPU commit.

```bash
# 1. Train (non-preemptible 96GB RTX PRO 6000 Blackwell)
PYTHONPATH=$MINDFALL_TRAIN:$HYBRID_CODE:$RUN_DIR python3 $RUN_DIR/student.py \
  --model-path $MODEL_DIR \
  --data $DATA_DIR \
  --init-adapter $V8_CKPT140 \
  --output-dir $RUN_DIR/train

# 2. Screen checkpoints (10..60): GenCap -> Locked-120 -> LME-500 -> HF Qwen2.5-14B Judge
PYTHONPATH=$MINDFALL_TRAIN:$HYBRID_CODE:$RUN_DIR python3 $RUN_DIR/suite.py \
  --family qwen4 --benchmark gencap --model-path $MODEL_DIR --adapter-path $CKPT \
  --arms prompt_text_rag --max-new-tokens 192 --output-dir $EVAL/gencap

PYTHONPATH=$MINDFALL_TRAIN:$HYBRID_CODE:$RUN_DIR python3 $RUN_DIR/suite.py \
  --family qwen4 --benchmark locked120 --model-path $MODEL_DIR --adapter-path $CKPT \
  --arms mhsp_v2_k4v8_l35q8_rec8 --locked-eval $LOCKED --retrieval-manifest $TIERED \
  --top-k 8 --max-doc-tokens 2048 --max-new-tokens 256 --output-dir $EVAL/locked120

PYTHONPATH=$MINDFALL_TRAIN:$HYBRID_CODE:$RUN_DIR python3 $RUN_DIR/suite.py \
  --family qwen4 --benchmark longmemeval --model-path $MODEL_DIR --adapter-path $CKPT \
  --arms mhsp_v2_k4v8_l35q8_rec8 --retriever-dir $RETRIEVER \
  --top-k 8 --max-doc-tokens 2048 --max-new-tokens 128 --max-examples 500 --output-dir $EVAL/longmemeval

# 3. Champion HotpotQA-500 (once > 56.80% Wu is cleared)
PYTHONPATH=$MINDFALL_TRAIN:$HYBRID_CODE:$RUN_DIR python3 $RUN_DIR/suite.py \
  --family qwen4 --benchmark hotpotqa --model-path $MODEL_DIR --adapter-path $CHAMPION_CKPT \
  --arms prompt_text_rag,mhsp_v2_k4v8_l35q8_rec8 --manifest $HOTPOT_MANIFEST \
  --retriever-dir $RETRIEVER --top-k 8 --max-doc-tokens 2048 --max-new-tokens 128 \
  --max-examples 500 --output-dir $EVAL/hotpotqa
```
