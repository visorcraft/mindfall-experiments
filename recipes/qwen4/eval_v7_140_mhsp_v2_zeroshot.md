# Qwen4-35B-A3B — Stage-1 `v7 / ckpt-140` Zero-Shot `MHSP v2` Baseline

Machine manifest: [`eval_v7_140_mhsp_v2_zeroshot.json`](eval_v7_140_mhsp_v2_zeroshot.json)

## Purpose

Measures the exact **zero-shot `MHSP v2` (`mhsp_v2_k4v8_l35q8_rec8`)** parity, `Locked-120`, and official `LongMemEval-S` (`500/500, inv=0`) baseline of the locked Qwen4 Stage-1 teacher ([`stage1_text_teacher_v44bal7_v7`](stage1_text_teacher_v44bal7_v7.md) `checkpoint-140`, `55.00%` Text-RAG) before Stage-2 QAT ([`stage2_mhsp_v2_student_v1`](stage2_mhsp_v2_student_v1.md)).

## Pinned Inputs

- **Base model:** `Qwen/Qwen4-35B-A3B` (`bfloat16`, `enable_thinking=false`, `reasoning_effort=none`, `fla_gdn_enabled=true`).
- **Adapter:** `qwen4_stage1_text_teacher_v44bal7_v7 / checkpoint-140` (`adapter_model.safetensors = 3fba3726...`, `adapter_config.json = eedb07e5...`).
- **Arm:** `mhsp_v2_k4v8_l35q8_rec8` (10 QSA layers `K4/V8`, `L35 K8/V8`, 30 GDN recurrent states bit-exact `int8_g32`).
- **Evaluator:** `suite.py` (`680211d3...`).

## Recorded Diagnostics

- **`mhsp_v2_parity`:** `fp` extract/restore vs native split is **bit-exact `8/8` (`max_diff = 0.000000`)**; unadapted `v2` cosine `0.9093–0.9834` (`4/8` top-1) vs HF unquantized `joint` vs `native_split` `0.8825–0.9750`.
- **`Locked-120` (`mhsp_v2_k4v8_l35q8_rec8`):** `sym 0.2376 | ans 0.2573 | abs 0.9583` (`inv=0, bare=0`).
- **Official Wu 2025 (`500/500, inv=0`):** **`54.40%`** (`272/500`) | `non_abs 54.89%` | `_abs 46.67%` (`14/30`) | `FA 8.51%` (`40/470`) | `avg_w 27.77` — stored in `ledger/qwen4/checkpoints.jsonl` (`qwen4_stage1_text_teacher_v44bal7_v7_ckpt140` telemetry `l120_mhsp_v2_zeroshot` / `wu25_mhsp_v2_zeroshot`).
