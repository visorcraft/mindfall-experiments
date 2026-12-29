# Reusable Recipes

All **82 permanent recipes** are organized cleanly by model family under [`bolt/`](bolt/) (`40`), [`qwen4/`](qwen4/) (`26`), and [`cascade3/`](cascade3/) (`16`), each paired with a human runbook (`.md`) and a machine manifest (`.json`) pinning input SHA-256s, exact CLI flags, and zero machine paths or credentials.

## End-Game Champion Matrix (Recipe Map)

| Model Family | Frozen Base No-RAG (`mem_off`) | Frozen Base + Text RAG | Stage-1 Text-RAG Trained | Zero-Shot Compressed Baseline | Stage-2 Compressed-State Student / Champion |
|---|---|---|---|---|---|
| **Nemotron-3.5-Bolt-E4B** (`bolt/`) | [`eval_frozen_base_no_rag`](bolt/eval_frozen_base_no_rag.md) ([JSON](bolt/eval_frozen_base_no_rag.json)) | [`eval_frozen_base_text_rag`](bolt/eval_frozen_base_text_rag.md) ([JSON](bolt/eval_frozen_base_text_rag.json)) | [`stage1_r32_text_teacher_v44bal7_v8`](bolt/stage1_r32_text_teacher_v44bal7_v8.md) ([JSON](bolt/stage1_r32_text_teacher_v44bal7_v8.json)) · [`w20_clean_text_rag_from_base`](bolt/w20_clean_text_rag_from_base.md) ([JSON](bolt/w20_clean_text_rag_from_base.json)) | [`eval_frozen_base_text_rag`](bolt/eval_frozen_base_text_rag.md) (`l23q8_restq4`) | **`s2_v8_180_s2v6cf`** ([MD](bolt/s2_v8_180_s2v6cf.md) · [JSON](bolt/s2_v8_180_s2v6cf.json)) · [`s2_v8_180_v2_tkl075`](bolt/s2_v8_180_v2_tkl075.md) ([JSON](bolt/s2_v8_180_v2_tkl075.json)) |
| **Qwen4-35B-A3B** (`qwen4/`) | [`eval_frozen_base_no_rag`](qwen4/eval_frozen_base_no_rag.md) ([JSON](qwen4/eval_frozen_base_no_rag.json)) | [`eval_frozen_base_text_rag`](qwen4/eval_frozen_base_text_rag.md) ([JSON](qwen4/eval_frozen_base_text_rag.json)) | **[`v9c`](qwen4/stage1_text_teacher_v44bal7_v9c.md)** (`25 58.40%`) · **[`v9b`](qwen4/stage1_text_teacher_v44bal7_v9b.md)** (`140 55.00%`) · [`v8`](qwen4/stage1_text_teacher_v44bal7_v8.md) | **`v9b/140`** (`56.60%`!) · `v9c/25` (`55.80%`) *(historical `v7` disqualified)* | **`C2` CHAMPION** ([C2](qwen4/stage2_mhsp_v2_student_c2.md)) · **`B1/B1R`** ([B1](qwen4/stage2_mhsp_v2_student_b1.md) · [B1R](qwen4/stage2_mhsp_v2_student_b1r.md)) · **`B2`** ([B2](qwen4/stage2_mhsp_v2_student_b2.md)) · `C1` ([C1](qwen4/stage2_mhsp_v2_student_c1.md)) · `A1/A2` ([A1](qwen4/stage2_mhsp_v2_student_a1.md) · [A2](qwen4/stage2_mhsp_v2_student_a2.md)) · `v3` ([v3](qwen4/stage2_mhsp_v2_student_v3.md)) |
| **Cascade 3-30B-A3B** (`cascade3/`) | [`eval_frozen_base_no_rag`](cascade3/eval_frozen_base_no_rag.md) ([JSON](cascade3/eval_frozen_base_no_rag.json)) | [`eval_frozen_base_text_rag`](cascade3/eval_frozen_base_text_rag.md) ([JSON](cascade3/eval_frozen_base_text_rag.json)) | [`stage1_text_teacher_v44bal7_v9`](cascade3/stage1_text_teacher_v44bal7_v9.md) ([JSON](cascade3/stage1_text_teacher_v44bal7_v9.json)) · [`v10`](cascade3/stage1_text_teacher_v44bal7_v10.md) · [`v11`](cascade3/stage1_text_teacher_v44bal7_v11.md) | [`eval_v9_final_chsp_zeroshot`](cascade3/eval_v9_final_chsp_zeroshot.md) ([JSON](cascade3/eval_v9_final_chsp_zeroshot.json)) | **`stage2_chsp_student_v1`** ([MD](cascade3/stage2_chsp_student_v1.md) · [JSON](cascade3/stage2_chsp_student_v1.json)) |

## Standard Champion Training Process Flow

Every model family (`bolt`, `qwen4`, `cascade3`) follows the same repeatable two-stage **Recipe → Train → Strict Eval → Forensic Audit → New Recipe Version** loop until a single checkpoint passes every champion gate simultaneously:

```mermaid
flowchart LR
  D["1. Audited Commercial-Clean Data (SHA-256 pinned, 0 leakage)"] --> T1["2. Stage-1 Plain-Text RAG Teacher Recipe (fresh from base)"]
  T1 --> TE["3. Train + CPU-Exact Audit + Strict Eval (500/500 HF judge, GenCap, Locked-120)"]
  TE --> TF{"Teacher clears all gates?"}
  TF -- "No" --> TA["Forensic Trace + Code Audit -> Versioned Teacher Recipe (v2, v3...)"]
  TA --> T1
  TF -- "Yes" --> S1["4. Matched Stage-2 Compressed-State Student Recipe (MKKV / MHSP v2 / CHSP)"]
  S1 --> SE["5. Train + Full Cert (Wu25, GenCap, Locked-120, Suite 1, HP500, Unseen OOD, Parity)"]
  SE --> SF{"Single ckpt clears ALL gates?"}
  SF -- "No" --> SA["Forensic Trace + Code Audit -> Versioned Student Recipe (v2, v3...)"]
  SA --> S1
  SF -- "Yes" --> P["6. Registry Ingest + Dual SHA-256 Backup + GGUF / Runtime Deployment"]
```

1. **Pre-launch discipline (mandatory before any GPU starts):**
   - Author a paired human runbook (`recipes/<model>/<id>.md`) and machine manifest (`recipes/<model>/<id>.json`) with pinned input SHA-256s, exact CLI arguments, and zero machine paths or credentials.
   - Run the real trainer CLI parser (`allow_abbrev=False`) and a deterministic CPU dataset/abstain/code/OOD/padding replay on the exact tokenizer and data files before launching GPU training.
   - Check `trial-db check --model <family>` against the per-model MongrelDB partition (`db/<model>/`) so retired hypotheses (`HYP-*`) and duplicate micro-sweeps fail closed.
2. **Stage 1 — Plain-Text RAG Teacher (fresh from unrotated BF16 base):**
   - Train 100% plain-text RAG directly on saved ground-truth answers with calibrated `max_abstain_frac`, targeted refusal-prefix unlikelihood, 8-chunk distractor padding, and frozen-base retention anchors.
   - Evaluate every saved checkpoint on strict `500/500, inv=0` Wu et al. (ICLR 2025) with local HF `Qwen/Qwen2.5-14B-Instruct`, `GenCap`, and canonical `Locked-120`.
3. **Stage 2 — Teacher–Data-Matched Compressed-State Student (`MKKV` / `MHSP v2` / `CHSP`):**
   - Pin the winning Stage-1 Teacher checkpoint by exact SHA-256, match the student data distribution, apply refusal-filtered clean-support KL + architecture-matched KV/state QAT, and certify on `Wu 2025`, `GenCap`, `Locked-120`, `Suite 1`, `HotpotQA-500`, `Unseen OOD`, and parity.
4. **Registry & durability:**
   - Ingest every run (passes and misses alike) into `db/<model>/` + `ledger/<model>/`, promote proven failure modes to `retired_hypotheses.jsonl`, and verify dual SHA-256 backups beyond the worker before releasing compute.

See also [Bolt & Qwen4 Champion Forensics](champion_forensics.md).

---

## [Nemotron-3.5-Bolt-E4B](bolt/) (`40` permanent recipes)

### Baselines & Evaluations (`3`)
| Recipe | Files | Role / Status |
| --- | --- | --- |
| Frozen Base No-RAG (`mem_off`) | [Runbook](bolt/eval_frozen_base_no_rag.md) · [JSON](bolt/eval_frozen_base_no_rag.json) | End-Game Matrix `0`-adapter, `0`-context baseline (`bolt_base_frozen_no_rag`: `Wu 4.20%`, `non_abs 0.64%`, `_abs 60.00%`, `FA 39.15%`). |
| Frozen Base + Text RAG (and zero-shot Q4) | [Runbook](bolt/eval_frozen_base_text_rag.md) · [JSON](bolt/eval_frozen_base_text_rag.json) | End-Game Matrix `0`-adapter baseline (`Wu 41.40%`, `FA 32.55%`, `GC 34/40`, `HP500 0.1616 / 78.4%`; zero-shot Q4 `36.60%`). |
| `W20_CleanTextRAG_FromBase` reference | [Runbook](bolt/w20_clean_text_rag_from_base.md) · [JSON](bolt/w20_clean_text_rag_from_base.json) | Historical clean-from-base Text-RAG Pareto anchor (`Wu 42.80%`, `FA 1.70%`, `GC 36/40`, `HP500 0.3551 / 66.6%`). |

### Stage-1 Plain-Text RAG Teachers (`13`)
| Recipe | Files | Role / Status |
| --- | --- | --- |
| `stage1_r64_text_teacher_v44bal3` | [Runbook](bolt/stage1_r64_text_teacher_v44bal3.md) · [JSON](bolt/stage1_r64_text_teacher_v44bal3.json) | Stage-1 `r=64` v1 (`v44_balanced_v3`, `238/500`). |
| `stage1_r64_text_teacher_v44bal3_v2` | [Runbook](bolt/stage1_r64_text_teacher_v44bal3_v2.md) · [JSON](bolt/stage1_r64_text_teacher_v44bal3_v2.json) | Stage-1 `r=64` v2 (restored 8-chunk padding + `abs_cap=0.015`, `260/500`, `GC 37/40`). |
| `stage1_r64_text_teacher_v44bal4_v3` | [Runbook](bolt/stage1_r64_text_teacher_v44bal4_v3.md) · [JSON](bolt/stage1_r64_text_teacher_v44bal4_v3.json) | Stage-1 `r=64` v3 (`v44_balanced_v4 + ood288`, `final 53.60% [268/500]`, `ckpt90 52.60% [GC 36/40]`). |
| `stage1_r64_text_teacher_v44bal4_v4` | [Runbook](bolt/stage1_r64_text_teacher_v44bal4_v4.md) · [JSON](bolt/stage1_r64_text_teacher_v44bal4_v4.json) | Stage-1 `r=64` v4 (superseded by v5). |
| `stage1_r64_text_teacher_v44bal4_v5` | [Runbook](bolt/stage1_r64_text_teacher_v44bal4_v5.md) · [JSON](bolt/stage1_r64_text_teacher_v44bal4_v5.json) | Stage-1 `r=64` v5 (`v44_balanced_v5`, `1,200` fenced blocks). |
| `stage1_r64_text_teacher_v44bal6_v6` | [Runbook](bolt/stage1_r64_text_teacher_v44bal6_v6.md) · [JSON](bolt/stage1_r64_text_teacher_v44bal6_v6.json) | Stage-1 `r=64` v6 (`v44_balanced_v6`, `1,300` raw unfenced blocks). |
| **`stage1_r32_text_teacher_v44bal7_v8`** | [Runbook](bolt/stage1_r32_text_teacher_v44bal7_v8.md) · [JSON](bolt/stage1_r32_text_teacher_v44bal7_v8.json) | **#1 Bolt Stage-1 Teacher (`100% v44_balanced_v7`):** `ckpt180 Wu 54.40% (272/500)`, `GC 36/40`, `HP500 0.5719`, zero-shot Q4 `46.20%`. |
| `stage1_r32_text_teacher_v44bal7_v8base` | [Runbook](bolt/stage1_r32_text_teacher_v44bal7_v8base.md) · [JSON](bolt/stage1_r32_text_teacher_v44bal7_v8base.json) | Pure stock-base anchor A/B (`3× 37/40 GC`, `ckpt180 51.60%` full cert, zero-shot Q4 `44.80%`). |
| `stage1_r32_text_teacher_v44bal7_v8base_lowfa` | [Runbook](bolt/stage1_r32_text_teacher_v44bal7_v8base_lowfa.md) · [JSON](bolt/stage1_r32_text_teacher_v44bal7_v8base_lowfa.json) | Pure stock-base anchor with `abs_cap=0.015` (`ckpt135 50.00%`, `ckpt180 49.00%`). |
| `stage1_r64_text_teacher_v44bal7_v8_r64` | [Runbook](bolt/stage1_r64_text_teacher_v44bal7_v8_r64.md) · [JSON](bolt/stage1_r64_text_teacher_v44bal7_v8_r64.json) | 1-variable `r=64/128` clone of `v8` (`ckpt180 52.60%`, beaten by `r=32` `v8` by `+1.80pp`). |
| `stage1_r64_text_teacher_v44bal7_v8_r64_lowfa` | [Runbook](bolt/stage1_r64_text_teacher_v44bal7_v8_r64_lowfa.md) · [JSON](bolt/stage1_r64_text_teacher_v44bal7_v8_r64_lowfa.json) | Pure stock-base `r=64/128` `abs_cap=0.015` (`ckpt180 47.00%`). |
| `stage1_r32_text_teacher_v44bal7_v8base135_to_v8anchor` | [Runbook](bolt/stage1_r32_text_teacher_v44bal7_v8base135_to_v8anchor.md) · [JSON](bolt/stage1_r32_text_teacher_v44bal7_v8base135_to_v8anchor.json) | Recipe A warm-start off `v8base/135` (`3/3 GC 37/40`, `ckpt30 RAG 51.20%`, zero-shot Q4 `47.20% [FA 1.06%]`). |
| `stage1_r32_text_teacher_v44bal7_v8_anchor135` | [Runbook](bolt/stage1_r32_text_teacher_v44bal7_v8_anchor135.md) · [JSON](bolt/stage1_r32_text_teacher_v44bal7_v8_anchor135.json) | Recipe B fresh from base with `v8base/135` plain anchor (`3× 37/40 GC`, `ckpt180 50.40%`). |

### Stage-2 MongrelKV Students & Direct KV Ablations (`24`)
| Recipe | Files | Role / Status |
| --- | --- | --- |
| `stage2_student_from_r64_v44bal3` | [Runbook](bolt/stage2_student_from_r64_v44bal3.md) · [JSON](bolt/stage2_student_from_r64_v44bal3.json) | Stage-2 `r=16` off `v44bal3 ckpt90`. |
| `stage2_student_from_r64_v44bal4_v3` | [Runbook](bolt/stage2_student_from_r64_v44bal4_v3.md) · [JSON](bolt/stage2_student_from_r64_v44bal4_v3.json) | Stage-2 `r=16` v3 (`176/500`, split LR diagnostic). |
| `stage2_student_from_r64_v44bal4_v4` | [Runbook](bolt/stage2_student_from_r64_v44bal4_v4.md) · [JSON](bolt/stage2_student_from_r64_v44bal4_v4.json) · [v3 Audit](bolt/s2v3_forensics.md) | Stage-2 `r=32` v4 (`231/500`, `GC 36/40`, `Unseen 50/50`). |
| `stage2_student_from_r64_v44bal4_v5` | [Runbook](bolt/stage2_student_from_r64_v44bal4_v5.md) · [JSON](bolt/stage2_student_from_r64_v44bal4_v5.json) · [v4 Audit](bolt/s2v4_forensics.md) | Stage-2 `r=64` v5 (`237/500`, `GC 35/40`). |
| `stage2_student_from_r64_v44bal4_v6` | [Runbook](bolt/stage2_student_from_r64_v44bal4_v6.md) · [JSON](bolt/stage2_student_from_r64_v44bal4_v6.json) · [v5 Audit](bolt/s2v5_forensics.md) | Historical `r=64` `50.00%` (`250/500`) full-cert KV champion (`ckpt60`, `GC 36/40`, `Suite 1 13/13`, `HP500 68.2%`). |
| `stage2_student_from_r64_v44bal4_v7a_control` | [Runbook](bolt/stage2_student_from_r64_v44bal4_v7a_control.md) · [JSON](bolt/stage2_student_from_r64_v44bal4_v7a_control.json) | Stage-2 `r=64` v7a control (`HP500 cg=70.0%`). |
| `stage2_student_from_r64_v44bal4_v7b_bounded_code` | [Runbook](bolt/stage2_student_from_r64_v44bal4_v7b_bounded_code.md) · [JSON](bolt/stage2_student_from_r64_v44bal4_v7b_bounded_code.json) | Stage-2 `r=64` v7b bounded code (`ckpt80 48.80%`). |
| `stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding` | [Runbook](bolt/stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding.md) · [JSON](bolt/stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding.json) | Stage-2 `r=64` v7c bounded code + grounding (`ckpt80 49.00%`). |
| `stage2_student_from_r64_v44bal6_v8a` | [Runbook](bolt/stage2_student_from_r64_v44bal6_v8a.md) · [JSON](bolt/stage2_student_from_r64_v44bal6_v8a.json) | Stage-2 `r=64` v8a (`v44_balanced_v6`, `ckpt80 48.80%`). |
| `stage2_student_from_r32_v44bal7_v8b` | [Runbook](bolt/stage2_student_from_r32_v44bal7_v8b.md) · [JSON](bolt/stage2_student_from_r32_v44bal7_v8b.json) | Stage-2 `r=32` v8b (`ckpt20 L120 0.3628/0.3338`, `Wu 46.80%`). |
| `stage2_student_from_r32_v44bal7_v8c` | [Runbook](bolt/stage2_student_from_r32_v44bal7_v8c.md) · [JSON](bolt/stage2_student_from_r32_v44bal7_v8c.json) | Stage-2 `r=32` v8c (`75/25` KV/text, `abs_cap=0.015`). |
| `stage2_student_from_r32_v44bal7_v8d` | [Runbook](bolt/stage2_student_from_r32_v44bal7_v8d.md) · [JSON](bolt/stage2_student_from_r32_v44bal7_v8d.json) | Stage-2 `r=32` v8d (`25%` indirect-evidence, `ckpt40 L120 0.3663/0.3168`). |
| `s2_v8_180_v2` | [Runbook](bolt/s2_v8_180_v2.md) · [JSON](bolt/s2_v8_180_v2.json) | Stage-2 `r=32` off `v8/180` (`ckpt20 49.00%`, `FA 4.04%`, `L120 0.3492/0.3315`, `Unseen 50/50`). |
| **`s2_v8_180_s2v6cf`** | [Runbook](bolt/s2_v8_180_s2v6cf.md) · [JSON](bolt/s2_v8_180_s2v6cf.json) | **LOCKED BOLT `r=32` 4-BIT KV CHAMPION (`10/10` curve):** `ckpt80 49.80% (249/500, non_abs 50.43%, OOD 50/50, S1 13/13, HP500 Q4 64.4% > BF16 64.0%, Q4_K_M tripi2d GGUF `3a434a26...` live-verified Zhouyi V3 NPU `16/16` / `24.68 tok/s` / `62.8×` TTFT + `llama.cpp` bit-exact `215.2×` TTFT)` & `ckpt40 49.00%` (FULL CERT). |
| `s2_v8_180_v2_tkl075` | [Runbook](bolt/s2_v8_180_v2_tkl075.md) · [JSON](bolt/s2_v8_180_v2_tkl075.json) | 1-feature `teacher_kl=0.075` ablation (`ckpt30 ALL-TIME 4-bit KV L120 0.3838/0.3389`, 6-pt Wu `45.8%–47.4%`). |
| `s2_v8_r64_180_s2v6cf` | [Runbook](bolt/s2_v8_r64_180_s2v6cf.md) · [JSON](bolt/s2_v8_r64_180_s2v6cf.json) | Retired `r=64/128` clone (`ckpt80 46.40%`, beaten `-3.40pp` by `r=32` `s2_v8_180_s2v6cf`). |
| `s2_v8base_135_v1a` | [Runbook](bolt/s2_v8base_135_v1a.md) · [JSON](bolt/s2_v8base_135_v1a.json) | Stage-2 `r=32` off `v8base/135` (`ckpt60 46.00%`). |
| `s2_v8base_135_v1b` | [Runbook](bolt/s2_v8base_135_v1b.md) · [JSON](bolt/s2_v8base_135_v1b.json) | Text-RAG polish off `v8base/135` (`final 51.20%`, `GC 37/40`). |
| `s2_v8base_180_v1` | [Runbook](bolt/s2_v8base_180_v1.md) · [JSON](bolt/s2_v8base_180_v1.json) | Stage-2 `r=32` off `v8base/180`. |
| `s2_v8base_180_v2` | [Runbook](bolt/s2_v8base_180_v2.md) · [JSON](bolt/s2_v8base_180_v2.json) | Text-RAG synthetic-600 polish (`3/3 GC 37/40`, `ckpt10 52.00%`, `ckpt20 BF16 L120 0.3922/0.3503`, `final Q4 -0.20pp vs BF16`). |
| `s2_v8base_180_v2_s2v6cf` | [Runbook](bolt/s2_v8base_180_v2_s2v6cf.md) · [JSON](bolt/s2_v8base_180_v2_s2v6cf.json) | Pure-base `37/40 GC` Stage-2 4-bit KV record (`ckpt60 48.20%`, `FA 2.34%`). |
| `direct_r32_kv70_text30_v44bal3` | [Runbook](bolt/direct_r32_kv70_text30_v44bal3.md) · [JSON](bolt/direct_r32_kv70_text30_v44bal3.json) | Zero-teacher direct 4L `fa_5_11_17_23` (`4,032 B/tok`, `ckpt150 47.20%`). |
| `direct_r32_kv70_text30_v44bal4` | [Runbook](bolt/direct_r32_kv70_text30_v44bal4.md) · [JSON](bolt/direct_r32_kv70_text30_v44bal4.json) | Zero-teacher direct 4L (`v44_balanced_v4`). |
| `direct_r32_fa5_plus22_kv70_text30_v44bal3` | [Runbook](bolt/direct_r32_fa5_plus22_kv70_text30_v44bal3.md) · [JSON](bolt/direct_r32_fa5_plus22_kv70_text30_v44bal3.json) | Retired 5L `fa_plus_22` ablation (`HYP-037`, beaten `-13 to -16 Qs` by 4L). |

---

## [Qwen4-35B-A3B](qwen4/) (`26` permanent recipes)

### Baselines & Evaluations (`3`)
| Recipe | Files | Role / Status |
| --- | --- | --- |
| Frozen Base No-RAG (`mem_off`) | [Runbook](qwen4/eval_frozen_base_no_rag.md) · [JSON](qwen4/eval_frozen_base_no_rag.json) | End-Game Matrix `0`-adapter, `0`-context baseline (`qwen4_base_frozen_no_rag`: `Wu 5.80%`, `non_abs 1.70%`, `_abs 70.00%`, `FA 84.04%`). |
| Frozen Base + Text RAG | [Runbook](qwen4/eval_frozen_base_text_rag.md) · [JSON](qwen4/eval_frozen_base_text_rag.json) | End-Game Matrix `0`-adapter baseline (`Wu 56.80% [284/500]`, `FA 30.00% FAIL`, `GC 34/40`). |
| Stage-1 `v7 / ckpt-140` Zero-Shot `MHSP v2` | [Runbook](qwen4/eval_v7_140_mhsp_v2_zeroshot.md) · [JSON](qwen4/eval_v7_140_mhsp_v2_zeroshot.json) | *Historical provenance only — parent `v7` disqualified from active comparisons (refusal-UL tokenizer mismatch).* |

### Stage-1 Teachers & Stage-2 `MHSP v2` Students (`23`)
| Recipe | Files | Role / Status |
| --- | --- | --- |
| `stage1_text_teacher_v44bal4` | [Runbook](qwen4/stage1_text_teacher_v44bal4.md) · [JSON](qwen4/stage1_text_teacher_v44bal4.json) · [FA Audit](qwen4/qwen4_fa_forensics.md) | Stage-1 v1 (`r=8`, `281/500` peak, `FA 30.6%`). |
| `stage1_text_teacher_v44bal4_v2` | [Runbook](qwen4/stage1_text_teacher_v44bal4_v2.md) · [JSON](qwen4/stage1_text_teacher_v44bal4_v2.json) · [v1 Audit](qwen4/qwen4_s1_v1_forensics.md) | Stage-1 v2 (cured bare citations `0`, `GC 36/40`). |
| `stage1_text_teacher_v44bal4_v3` | [Runbook](qwen4/stage1_text_teacher_v44bal4_v3.md) · [JSON](qwen4/stage1_text_teacher_v44bal4_v3.json) | Stage-1 v3 (`r=32/64`, FA crushed `4×` to `7.02%`, `GC 38/40`, `L120 0.2816/0.2860`). |
| `stage1_text_teacher_v44bal5_v4` | [Runbook](qwen4/stage1_text_teacher_v44bal5_v4.md) · [JSON](qwen4/stage1_text_teacher_v44bal5_v4.json) | Stage-1 v4 (`r=64/128`, `FA 5.53%`, `HP500 0.6995 / EM 52.6%`). |
| `stage1_text_teacher_v44bal6_v5` | [Runbook](qwen4/stage1_text_teacher_v44bal6_v5.md) · [JSON](qwen4/stage1_text_teacher_v44bal6_v5.json) | Stage-1 v5 (`eval-80` ALL-TIME Qwen4 `GenCap 39/40`). |
| `stage1_text_teacher_v44bal7_v7` | [Runbook](qwen4/stage1_text_teacher_v44bal7_v7.md) · [JSON](qwen4/stage1_text_teacher_v44bal7_v7.json) | *Disqualified from active comparisons (refusal-UL tokenizer mismatch; retained in historical ledger only).* |
| **`stage1_text_teacher_v44bal7_v8`** | [Runbook](qwen4/stage1_text_teacher_v44bal7_v8.md) · [JSON](qwen4/stage1_text_teacher_v44bal7_v8.json) | **Sole legitimate Qwen4 Stage-1 Text-RAG baseline:** `eval-140 Wu 54.40%`, `non_abs 56.81%`, `FA 1.06%`, `GC 37/40`, `L120 0.2791/0.3104` (`eval-160 sym 0.2895`). |
| **`stage1_text_teacher_v44bal7_v9a`** | [Runbook](qwen4/stage1_text_teacher_v44bal7_v9a.md) · [JSON](qwen4/stage1_text_teacher_v44bal7_v9a.json) | **Completed Stage-1 Teacher A (`9e2973f9...`, fresh Base `120/120`):** `ckpt120` dual-arm `52.20%` RAG / `51.80%` ZS (`-0.40pp` gap, **ALL-TIME `KU 71.79%`**, `_abs 80–83%`, `FA 25.3%` — parent for `A1`/`A2`). |
| **`stage1_text_teacher_v44bal7_v9b`** | [Runbook](qwen4/stage1_text_teacher_v44bal7_v9b.md) · [JSON](qwen4/stage1_text_teacher_v44bal7_v9b.json) | **Completed Stage-1 Teacher B (`124388a7...`, fresh Base `160/160`):** **`ckpt140` ALL-TIME STAGE-1 ZS `MHSP v2 56.60%` (`+1.60pp` > RAG `55.00%`!, `GC 38`, `0/0/0/0/0`, `96` FA-recovery Qs — parent for `B1`/`B2`)**; `ckpt120` ZS `55.40%` > RAG `55.20%` (`GC 37`). |
| **`stage1_text_teacher_v44bal7_v9c`** | [Runbook](qwen4/stage1_text_teacher_v44bal7_v9c.md) · [JSON](qwen4/stage1_text_teacher_v44bal7_v9c.json) | **ALL-TIME Stage-1 Teacher C (`6de53e09...`, `40/40` warm off `v8/140`):** **`ckpt25` Text-RAG `58.40%` (`292/500`, `non_abs 59.36%`, `FA 3.62%`, `GC 38`) + ZS `MHSP v2` `55.80%` (`FA 1.91%`)**; `ckpt40` RAG `57.20%` (`FA 2.98%`) + ZS `55.40%`; `ckpt15` ZS `55.40%` + ALL-TIME `L120 ans 0.3175`; `ckpt30` ZS ALL-TIME `L120 sym 0.3180`. |
| `stage2_mhsp_v2_student_v1` | [Runbook](qwen4/stage2_mhsp_v2_student_v1.md) · [JSON](qwen4/stage2_mhsp_v2_student_v1.json) | *Historical provenance only — parent `v7` disqualified from active comparisons (`f6f664a1...`).* |
| **`stage2_mhsp_v2_student_v2`** | [Runbook](qwen4/stage2_mhsp_v2_student_v2.md) · [JSON](qwen4/stage2_mhsp_v2_student_v2.json) | **Completed Stage-2 `MHSP v2` Student v2 (`76ab1055...`, `6/6` complete off `v8/140`):** **`ckpt40 Wu 55.80%` (`non_abs 56.81%`, `FA 2.98%`, `L120 ans 0.3083`)**, **`ckpt60 55.60%` (`FA 2.13%`, `GC 37/40`)**, `ckpt20/50 54.80%`. |
| **`stage2_mhsp_v2_student_v3`** | [Runbook](qwen4/stage2_mhsp_v2_student_v3.md) · [JSON](qwen4/stage2_mhsp_v2_student_v3.json) | **PROVISIONAL QWEN4 `MHSP v2` CHAMPION (`8b7e6e33...`, `3/3 >= 56.00%` off `v2/40`):** **`ckpt20` `Wu 57.20% (286/500, inv=0)` — BEATS Base+RAG `56.80%`!**, ALL-TIME `non_abs 57.66%`, `_abs 15/30`, `FA 5.32%`, `GC 37/40`, **`HP500` `MHSP v2 F1 0.7344 / EM 57.0% / hit 71.8%` > RAG on all 3**; `ckpt30 56.60%` (`GC 37`), `ckpt10 56.00%` (`L120 0.2983/0.3117`). |
| **`stage2_mhsp_v2_student_v4`** | [Runbook](qwen4/stage2_mhsp_v2_student_v4.md) · [JSON](qwen4/stage2_mhsp_v2_student_v4.json) | **Completed 30-step Paired Discrimination Polish (`1a0bd077...`, `30/30` off `v2/40`):** `3/3` `GC PASS` (`37/36/36`), `3/3` `Wu25` complete: `ckpt10 55.60%` (`278/500`, `non_abs 56.38%`, `FA 2.98%`), `ckpt20 54.60%`, `ckpt30 54.60%`. |
| **`stage2_mhsp_v2_student_v4_from_base`** | [Runbook](qwen4/stage2_mhsp_v2_student_v4_from_base.md) · [JSON](qwen4/stage2_mhsp_v2_student_v4_from_base.json) | **Completed 40-step Direct-From-Base Paired Discrimination (`fd1e72c0...`, `40/40` stock Base Qwen4, `priv_kl=0`):** Gate-2 stopped at `ckpt10` (`GC 37/40`, `L120 abs 0.5917`) and `ckpt40` (`GC 34/40`, `L120 abs 0.6083`). |
| **`stage2_mhsp_v2_student_c1`** | [Runbook](qwen4/stage2_mhsp_v2_student_c1.md) · [JSON](qwen4/stage2_mhsp_v2_student_c1.json) | **Completed Wave-1 Stage-2 `C1` (`8/8` closed, `ff62bc16...`, off `v9c/ckpt-25`, `0` alerts):** `ckpt10` `Wu 56.80%` (`non_abs 58.09%`, `FA 2.77%`, `GC 36`), `ckpt20 56.00%` (`_abs 15/30`), `ckpt25 55.20%` (`GC 37`, `0/0/0/0/0`). |
| **`stage2_mhsp_v2_student_c2`** | [Runbook](qwen4/stage2_mhsp_v2_student_c2.md) · [JSON](qwen4/stage2_mhsp_v2_student_c2.json) | **LOCKED QWEN4 `MHSP v2` CHAMPION (`8/8` closed, `9f5b4cf6...`, off `v9c/ckpt-25`, `0` alerts):** **`ckpt35` `Wu 58.80%` (`294/500`, `+3.00pp` > paired RAG `55.80%` [`p=0.0154`], `non_abs 59.36%`, `FA 3.62%`, `HP500 73.60%` > RAG `72.40%`, `OOD 50/50`, `Suite 1 0/400` leaks, `Shuffled-V -81.0%` sym / `-55.8%` ans)**; `ckpt40 57.20%`, `ckpt20 57.00%`, `ckpt25 56.40%`, `ckpt5 56.40%`, `ckpt10 56.20%` (ALL-TIME `L120 0.3086/0.3287`). |
| **`stage2_mhsp_v2_student_a1`** | [Runbook](qwen4/stage2_mhsp_v2_student_a1.md) · [JSON](qwen4/stage2_mhsp_v2_student_a1.json) | **Completed Wave-2 Stage-2 `A1` (`5717ff92...`, `40/40` off `v9a/ckpt-120`):** `ckpt10/20/40` Gate-2 stopped (`L120 abs 0.77–0.82`), `ckpt30` Gate-1 stopped (`GC 34`). |
| **`stage2_mhsp_v2_student_a2`** | [Runbook](qwen4/stage2_mhsp_v2_student_a2.md) · [JSON](qwen4/stage2_mhsp_v2_student_a2.json) | **Completed Wave-2 Stage-2 `A2` (`8545c1a5...`, `40/40` off `v9a/ckpt-120`):** `ckpt10` Gate-1 stopped (`GC 35`), `ckpt20/30/40` Gate-2 stopped (`L120 abs 0.78–0.83`). |
| **`stage2_mhsp_v2_student_b1`** | [Runbook](qwen4/stage2_mhsp_v2_student_b1.md) · [JSON](qwen4/stage2_mhsp_v2_student_b1.json) | **Completed Wave-3 Stage-2 `B1` (`8/8` closed, `2d4465ac...`, off `v9b/ckpt-140`):** **`ckpt40 58.20%` (`#2` all-time, ALL-TIME `temp 54.89%`, `KU 66.67%`, `_abs 24/30`, `FA 20.85%`)**, **`ckpt35 57.80%` (`0/0/0/0/0`)**, `ckpt5 57.00%` (`_abs 25/30`), `ckpt30 55.80%` (`0/0/0/0/0`). |
| **`stage2_mhsp_v2_student_b2`** | [Runbook](qwen4/stage2_mhsp_v2_student_b2.md) · [JSON](qwen4/stage2_mhsp_v2_student_b2.json) | **Completed Wave-3 Stage-2 `B2` (`8/8` closed, `00aed9bd...`, off `v9b/ckpt-140`):** `ckpt15 56.71%` (`283/499, inv=1`, `GC 38/40`), `ckpt5 56.40%` (`0/0/0/0/0`), `ckpt25/35 53.60%`, `ckpt10/40` canary stopped at `n=150`. |
| **`stage2_mhsp_v2_student_b1r`** | [Runbook](qwen4/stage2_mhsp_v2_student_b1r.md) · [JSON](qwen4/stage2_mhsp_v2_student_b1r.json) | **Active Wave-4 Low-FA Stage-2 `B1R` (`c8864968...`, `40` steps off `v9b/ckpt-140`, Colab G4):** `lr=3.5e-6`, `priv_kl=0`, concentrated `P6_B1R ref_ul=0.55@0.80` (`328` draws), `hard_pos_brier=0.080`, `3.75%` neg (`160` MS / `144` TR), targeting `>=60.0%` Wu25 with `FA<=8%`. |
| `q1b_mhsp_k4v8_l35q8` | [Runbook](qwen4/q1b_mhsp_k4v8_l35q8.md) · [JSON](qwen4/q1b_mhsp_k4v8_l35q8.json) | Historical `Q1B` `MHSP` `ckpt50 57.52% (287/499)` (`Suite 1 0/600` leaks). |

---

## [Cascade 3-30B-A3B](cascade3/) (`16` permanent recipes)

### Baselines & Evaluations (`3`)
| Recipe | Files | Role / Status |
| --- | --- | --- |
| Frozen Base No-RAG (`mem_off`) | [Runbook](cascade3/eval_frozen_base_no_rag.md) · [JSON](cascade3/eval_frozen_base_no_rag.json) | End-Game Matrix `0`-adapter, `0`-context baseline (`Wu 5.60% [28/500]`, `non_abs 1.28%`, `FA 83.62%`). |
| Frozen Base + Text RAG | [Runbook](cascade3/eval_frozen_base_text_rag.md) · [JSON](cascade3/eval_frozen_base_text_rag.json) | End-Game Matrix `0`-adapter baseline (`Wu 34.60% [173/500]`, `FA 51.06% FAIL`, `GC 35/40`). |
| Stage-1 `v9 / adapter_final` Zero-Shot `CHSP` | [Runbook](cascade3/eval_v9_final_chsp_zeroshot.md) · [JSON](cascade3/eval_v9_final_chsp_zeroshot.json) | **LOCKED Cascade 3 Champion (`chsp_k8v4_l5k4v8`):** **`Wu 48.80% (244/500, inv=0)`**, `FA 2.98%`, `L120 0.3243/0.2908`, **`HP500 CHSP 66.80% > RAG 65.80% (F1 0.4374, FA 0.20%)`**, `Q4_K_M`/`tripi2d` GGUFs (`75b09623...` / `090453be...`) live-verified `llama.cpp` `CHSP` `4/4` recall. |

### Stage-1 Teachers & Stage-2 `CHSP` Students (`13`)
| Recipe | Files | Role / Status |
| --- | --- | --- |
| `stage1_text_teacher_v44bal4` | [Runbook](cascade3/stage1_text_teacher_v44bal4.md) · [JSON](cascade3/stage1_text_teacher_v44bal4.json) | Stage-1 v1 (`198/500`, `FA 44.5%`). |
| `stage1_text_teacher_v44bal4_v2` | [Runbook](cascade3/stage1_text_teacher_v44bal4_v2.md) · [JSON](cascade3/stage1_text_teacher_v44bal4_v2.json) · [v1 Audit](cascade3/cascade3_s1_v1_forensics.md) | Stage-1 v2 (`226/500`, `raw_fa` crushed to `0.21%`, `GC 37/40`). |
| `stage1_text_teacher_v44bal4_v3` | [Runbook](cascade3/stage1_text_teacher_v44bal4_v3.md) · [JSON](cascade3/stage1_text_teacher_v44bal4_v3.json) · [v2 Audit](cascade3/cascade3_s1_v2_forensics.md) | Stage-1 v3 (trailing citations + bare-EOS UL + `447` code blocks). |
| `stage1_text_teacher_v44bal4_v4` | [Runbook](cascade3/stage1_text_teacher_v44bal4_v4.md) · [JSON](cascade3/stage1_text_teacher_v44bal4_v4.json) | Stage-1 v4 (pivoted at `ckpt45` to v5). |
| `stage1_text_teacher_v44bal5_v5` | [Runbook](cascade3/stage1_text_teacher_v44bal5_v5.md) · [JSON](cascade3/stage1_text_teacher_v44bal5_v5.json) | Stage-1 v5 (`#1` historical C3 Wu `49.80%`). |
| `stage1_text_teacher_v44bal6_v6` | [Runbook](cascade3/stage1_text_teacher_v44bal6_v6.md) · [JSON](cascade3/stage1_text_teacher_v44bal6_v6.json) | Stage-1 v6 (`ckpt135 GC 39/40`, `L120 0.3301/0.2725`). |
| `stage1_text_teacher_v44bal7_v8` | [Runbook](cascade3/stage1_text_teacher_v44bal7_v8.md) · [JSON](cascade3/stage1_text_teacher_v44bal7_v8.json) | Stage-1 v8 (`100% v44_balanced_v7` clean control, `ckpt45 43.60%`, `GC 38/40`). |
| **`stage1_text_teacher_v44bal7_v9`** | [Runbook](cascade3/stage1_text_teacher_v44bal7_v9.md) · [JSON](cascade3/stage1_text_teacher_v44bal7_v9.json) | **#1 `v7`-era Cascade 3 Teacher (`final 48.60% [243/500]`, ALL-TIME C3 `non_abs 50.43%`, `FA 2.34%`, `GC 37/40`, `L120 0.3400/0.2894` peaks)** — locked parent for Stage-2 `CHSP`. |
| `stage1_text_teacher_v44bal7_v10` | [Runbook](cascade3/stage1_text_teacher_v44bal7_v10.md) · [JSON](cascade3/stage1_text_teacher_v44bal7_v10.json) | Stage-1 v10 (`0` fences, `ckpt135 GC 39/40 + Wu 46.60%`, `final L120 0.3362/0.2795 + Wu 43.20%`). |
| `stage1_text_teacher_v44bal7_v11` | [Runbook](cascade3/stage1_text_teacher_v44bal7_v11.md) · [JSON](cascade3/stage1_text_teacher_v44bal7_v11.json) | Stage-1 v11 (`ckpt45 Wu 45.40% [GC 36/40]`, `ckpt90 Wu 43.40% [GC 37/40, L120 0.2718/0.2489]`). |
| **`stage2_chsp_student_v1`** | [Runbook](cascade3/stage2_chsp_student_v1.md) · [JSON](cascade3/stage2_chsp_student_v1.json) | **Stage-2 `CHSP` Student v1 (`65a05c83...`):** `chsp_k8v4_l5k4v8`, `HYP-014` Brier + `priv_kl=0.35`, `60` steps, 96GB G4 OOM-proof. |
| `c2a_w21_antifa_v2` | [Runbook](cascade3/c2a_w21_antifa_v2.md) · [JSON](cascade3/c2a_w21_antifa_v2.json) | Historical `C2A` `CHSP` `ckpt90 47.20% (236/500)`. |
| `c2b_v44bal4` | [Runbook](cascade3/c2b_v44bal4.md) · [JSON](cascade3/c2b_v44bal4.json) | Historical `C2B` `CHSP` recipe (`v44_balanced_v4`). |

---

## Adapting the Recipe

Use the matching runbook and JSON together. Stage the specified code, tokenizer, models and data under a fresh worker root. Check input hashes and preserve the seed, saved answers and evaluation protocol. Keep machine paths, credentials and run artifacts outside the repository. Historical scores do not imply promotion.

| Family | Adapter and Runtime |
| --- | --- |
| **Bolt E4B** | `bolt_argv` uses full CLI commands on unrotated BF16 weights (`4,032 B/tok` 4L `fa_5_11_17_23`, `l23q8_restq4`). |
| **Qwen4-35B-A3B** | Train QSA `Q/K/V/O` only (`10L`). Freeze experts, router, indexer, GDN, and CPU-offloaded PLE embeddings. Force `enable_thinking=false` and `reasoning_effort=none`. |
| **Cascade 3-30B-A3B** | Train `6` Attention layers (`r=64/128`) + `23` Mamba-2 `in_proj` (`r=16/32`) with `23` MoE + `mamba2_chunk_scan` checkpointing. Disable thinking (`EOS=11`). |
