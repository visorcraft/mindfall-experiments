# Cascade 3-30B-A3B — Stage-1 `v9 / adapter_final` Zero-Shot `CHSP` Baseline

Machine manifest: [`eval_v9_final_chsp_zeroshot.json`](eval_v9_final_chsp_zeroshot.json)

## Purpose

Measures the exact **zero-shot `CHSP` (`chsp_k8v4_l5k4v8`)** `Locked-120` and official `LongMemEval-S` (`500/500, inv=0`) baseline of the locked Cascade 3 Stage-1 teacher ([`stage1_text_teacher_v44bal7_v9`](stage1_text_teacher_v44bal7_v9.md) `adapter_final`, `48.60%` Text-RAG, `non_abs 50.43%`, `FA 2.34%`, `GC 37/40`) prior to Stage-2 CHSP QAT ([`stage2_chsp_student_v1`](stage2_chsp_student_v1.md)).

## Pinned Inputs

- **Base model:** `nvidia/Nemotron-Labs-Cascade-3-30B-A3B` (`bfloat16`, `enable_thinking=false`, `eos_id=11`).
- **Adapter:** `cascade3_stage1_text_teacher_v44bal7_v9 / adapter_final` (SHA prefix `372d1a54`).
- **Arm:** `chsp_k8v4_l5k4v8` (`L5 K4/V8`, `L12/19/26/33/42 K8/V4`, FP32 Mamba-2 recurrent states in compute).
- **Evaluator:** `suite.py` (`54abaee0...`).

## Runbook

Set `$MODEL`, `$ADAPTER`, `$RUN`, `$MINDFALL_TRAIN`, `$LOCKED`, `$TIERED`, `$RETRIEVER`, `$LME_JSON`, and `$EVAL`, then run `python -u` on `commands.{locked120,longmemeval,judge}` from [`eval_v9_final_chsp_zeroshot.json`](eval_v9_final_chsp_zeroshot.json).

## Verified Result

- **`Locked-120` (`chsp_k8v4_l5k4v8`):** `sym 0.3243 | ans 0.2908 | abs 0.9750` (beats own Text-RAG `0.3102/0.2719`)
- **Official Wu 2025 (`500/500, inv=0`):** **`48.80%`** (`244/500`) | `non_abs 49.79%` | `_abs 33.33%` (`10/30`) | `FA 2.98% PASS` (`14/470`) | `par=0` — **beats all 3 Cascade 3 baselines (`5.60%` No-RAG, `34.60%` Base+RAG, `48.60%` Stage-1 Text-RAG)!**
- **`HotpotQA-500` (`500/500`, `retrieval_gold_hit=99.8%`):** **`CHSP 66.80% cg (334/500) > Text-RAG 65.80% (329/500)`** | `F1 0.4374` (`p=0.986` parity vs RAG `0.4382`) | `EM 29.00%` | `FA 0.20%` (half of RAG `0.40%`) | `warm_decode 1544.67 ms` (`-6.1%` vs RAG `1644.41 ms`).
