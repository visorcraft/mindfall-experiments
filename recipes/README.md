# Reusable recipes

## Standard Champion Training Process Flow

Every model family (`bolt`, `cascade3`, `qwen4`) follows the same repeatable two-stage **Recipe → Train → Strict Eval → Forensic Audit → New Recipe Version** loop until a single checkpoint passes every champion gate simultaneously:

```mermaid
flowchart LR
  D["1. Audited Commercial-Clean Data (SHA-256 pinned, 0 leakage)"] --> T1["2. Stage-1 Plain-Text RAG Teacher Recipe (fresh from base)"]
  T1 --> TE["3. Train + CPU-Exact Audit + Strict Eval (500/500 HF judge, GenCap, Locked-120)"]
  TE --> TF{"Teacher clears all gates?"}
  TF -- "No" --> TA["Forensic Trace + Code Audit -> Versioned Teacher Recipe (v2, v3...)"]
  TA --> T1
  TF -- "Yes" --> S1["4. Matched Stage-2 Compressed-State Student Recipe (MKKV / CHSP v2 / MHSP v2)"]
  S1 --> SE["5. Train + Full Cert (Wu25, GenCap, Locked-120, 12-cond Suite 1, HP500, Unseen OOD, Parity)"]
  SE --> SF{"Single ckpt clears ALL gates?"}
  SF -- "No" --> SA["Forensic Trace + Code Audit -> Versioned Student Recipe (v2, v3...)"]
  SA --> S1
  SF -- "Yes" --> P["6. Registry Ingest + Dual SHA-256 Backup + GGUF / Runtime Deployment"]
```

1. **Pre-launch discipline (mandatory before any GPU starts):**
   - Author a paired human runbook (`recipes/<model>/<id>.md`) and machine manifest (`recipes/<model>/<id>.json`) with pinned input SHA-256s, exact CLI arguments, and zero machine paths or credentials.
   - Run the real trainer CLI parser (`allow_abbrev=False`) and a deterministic CPU dataset/abstain/code/OOD/padding replay on the exact tokenizer and data files before launching GPU training.
   - Check `trial-db check` against the per-model MongrelDB partition (`db/<model>/`) so retired hypotheses (`HYP-*`) and duplicate micro-sweeps fail closed.
2. **Stage 1 — Plain-Text RAG Teacher (fresh from unrotated BF16 base):**
   - Train 100% plain-text RAG directly on saved ground-truth answers with **no warm-start** from prior adapters carrying high false-abstention priors, preserving 8-chunk distractor padding, tight calibrated `max_abstain_frac`, targeted refusal-prefix unlikelihood (without penalizing neutral factual openings), and frozen-base retention anchors.
   - Run the post-train CPU-exact audit (`kept_abstain`, source counts, padding counts, `0` pack/length skips) and dual-backup every checkpoint as it closes.
   - Evaluate every saved checkpoint on strict `500/500, inv=0` Wu et al. (ICLR 2025) with local HF `Qwen/Qwen2.5-14B-Instruct`, `GenCap`, and canonical `Locked-120`.
   - **Iterate until teacher-qualified:** Whenever a teacher misses Wu 2025, `_abs >= 9/30`, `FA <= 5.0%`, `GenCap >= 36/40`, or `Locked-120`, run a quantitative forensic audit over the full failure traces and trainer source code, record causal findings, create a new versioned recipe (`v2`, `v3`, …), re-verify on CPU, and re-run. Never patch model failures with decode-time hacks.
   - *Empirical proof:* On Bolt E4B, auditing Stage-1 `v1` (`238/500`) uncovered omitted 8-chunk distractor padding and high abstention dosage; restoring both in `v2` jumped the teacher **`+22 Qs` to `260/500 (52.00%, inv=0)`** with **`_abs 20/30 (66.7%)`** and **`GenCap 37/40 (92.5%)`** in a single iteration.
3. **Stage 2 — Teacher–Data-Matched Compressed-State Student (`MKKV` / `CHSP v2` / `MHSP v2`):**
   - Pin the winning Stage-1 Teacher checkpoint by exact SHA-256 **and match the student training data distribution to the teacher's data** (mismatched teacher/data cost `-26 Qs` on Bolt).
   - Train fresh from unrotated BF16 base using conservative refusal-filtered `--privileged-clean-support-kl` (never full-document KL, never inference-time routers/gates), frozen-base retention anchors, and architecture-matched KV/state quantization.
   - Run full single-checkpoint certification: strict `500/500, inv=0` Wu 2025 (`_abs >= 9/30`, `FA <= 5.0%`), `GenCap >= 36/40`, canonical `--suite2-chat-template` `Locked-120`, full 12-condition `Suite 1` (`>= 0.85` paired swap, `0` front-gated leaks), `HotpotQA-500`, `Unseen OOD`, and bit-exact codec parity.
   - **Iterate until champion:** Feed any missed gate back into a forensic trace-and-code audit, version the student recipe, and repeat until one checkpoint passes every gate simultaneously.
4. **Registry & durability:**
   - Ingest every run (passes and misses alike) into `db/<model>/` + `ledger/<model>/`, promote proven failure modes to `retired_hypotheses.jsonl`, and verify two independent SHA-256 backups beyond the worker before releasing compute.

## [Bolt](bolt/)

| Recipe | Files | Qualification |
| --- | --- | --- |
| Stage-1 plain-text RAG teacher, rank 64, v44 balanced v3 | [Runbook](bolt/stage1_r64_text_teacher_v44bal3.md) · [JSON](bolt/stage1_r64_text_teacher_v44bal3.json) | Bolt sampling replayed and arguments parsed. GPU results pending. |
| Stage-1 plain-text RAG teacher v2, rank 64, v44 balanced v3 | [Runbook](bolt/stage1_r64_text_teacher_v44bal3_v2.md) · [JSON](bolt/stage1_r64_text_teacher_v44bal3_v2.json) | Bolt CPU replay and parsers verified. GPU results pending. |
| Stage-1 plain-text RAG teacher v3, rank 64, v44 balanced v4 + ood288 | [Runbook](bolt/stage1_r64_text_teacher_v44bal4_v3.md) · [JSON](bolt/stage1_r64_text_teacher_v44bal4_v3.json) | Bolt CPU replay and parsers verified (`30/2,880` abstentions, `559` code draws, `191` OOD, `1,445` padded). GPU results pending. |
| Zero-teacher direct MongrelKV student, rank 32, v44 balanced v4 | [Runbook](bolt/direct_r32_kv70_text30_v44bal4.md) · [JSON](bolt/direct_r32_kv70_text30_v44bal4.json) | Bolt CPU replay and parser verified. Each update uses 11 KV and 5 text slots. GPU results pending. |
| Zero-teacher direct MongrelKV student (4 layers), rank 32, v44 balanced v3 | [Runbook](bolt/direct_r32_kv70_text30_v44bal3.md) · [JSON](bolt/direct_r32_kv70_text30_v44bal3.json) | Bolt CPU replay and parsers verified. The nearest supported KV70/text30 split is 11 KV and 5 text per update. GPU results pending. |
| Zero-teacher direct MongrelKV student (5 layers, adding L22 Q4), rank 32, v44 balanced v3 | [Runbook](bolt/direct_r32_fa5_plus22_kv70_text30_v44bal3.md) · [JSON](bolt/direct_r32_fa5_plus22_kv70_text30_v44bal3.json) | Bolt CPU replay and parsers verified. The nearest supported KV70/text30 split is 11 KV and 5 text per update. GPU results pending. |
| Stage-2 MongrelKV student, rank 16, from the v44 balanced v3 rank-64 teacher | [Runbook](bolt/stage2_student_from_r64_v44bal3.md) · [JSON](bolt/stage2_student_from_r64_v44bal3.json) | Frozen checkpoint-90, 12 KV and 4 text per update. CPU replay and parsers verified. Student GPU results pending. |
| Stage-2 MongrelKV student, rank 16, from the v44 balanced v4 rank-64 teacher (v3) | [Runbook](bolt/stage2_student_from_r64_v44bal4_v3.md) · [JSON](bolt/stage2_student_from_r64_v44bal4_v3.json) | Matched to Stage-1 v3 (`v44_balanced_v4 + ood288`), `max_abstain_frac=0.015` (`34/2,400`), `445` code draws, `155` `cf_ul`, `1,140` padded. CPU replay and parsers verified. Pending winning Stage-1 v3 teacher pin & GPU run. |

## [Cascade 3](cascade3/)

| Recipe | Files | Qualification |
| --- | --- | --- |
| C2A W21 anti-refusal v2 | [Runbook](cascade3/c2a_w21_antifa_v2.md) · [JSON](cascade3/c2a_w21_antifa_v2.json) | Historical ckpt90, 236/500. Includes the restart from step 60. |
| C2B v44 balanced v4 | [Runbook](cascade3/c2b_v44bal4.md) · [JSON](cascade3/c2b_v44bal4.json) | Proposed 90-step run on v44 balanced v4 (`ood288` excluded; chat-only trainer). Audited against recovered `cascade3_c2a_s2.py` (`+5` refusal suffixes, `max_abstain_frac=0.015`, `2,048` doc tokens, `symbol_loss_weight=3.0`, `long_ans_anti_eos=0`, `required_ids` & `fact_spans` fixes). GPU results pending. |

## [Qwen4](qwen4/)

| Recipe | Files | Qualification |
| --- | --- | --- |
| Q1B Batch 10 MHSP K4V8/L35Q8 | [Runbook](qwen4/q1b_mhsp_k4v8_l35q8.md) · [JSON](qwen4/q1b_mhsp_k4v8_l35q8.json) | Historical ckpt50, 287/499 valid, one invalid. Full parity failed. |

## Adapting the recipe

Use the matching runbook and JSON together. Stage the specified code, tokenizer, models and data under a fresh worker root. Check input hashes and preserve the seed, saved answers and evaluation protocol. Keep machine paths, credentials and run artifacts outside the repository. Historical scores do not imply promotion.

Bolt uses full commands in `bolt_argv`. Run the preparation blocks first, including `$OOD` for MongrelKV students and `$PAIRS` for Stage-2. Start fresh on unrotated BF16 weights. Full language LoRA covers attention and MLP projections. The scope selects controller layers.

Cascade and Qwen use ordered script and argument arrays in `commands`. Expand variables within each element and prepend `python -u`. Follow the runbook for environment, restart boundaries and certification. Use the named warm-start adapters. The specialized worker scripts are separate from the generic family presets in `train_approach1_lora.py`.

| Family | Adapter and runtime |
| --- | --- |
| Cascade 3 | The generic preset trains attention only. C2A and C2B also train Mamba-2 in_proj LoRA. Disable thinking and omit reasoning effort. |
| Qwen4 | Train QSA Q/K/V/O only. Freeze experts, router, indexer, GDN and CPU-offloaded PLE embeddings. Force reasoning effort off. |
