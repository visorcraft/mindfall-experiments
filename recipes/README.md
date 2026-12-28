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
| Stage-2 MongrelKV student, rank 16, from the v44 balanced v4 rank-64 teacher (v3) | [Runbook](bolt/stage2_student_from_r64_v44bal4_v3.md) · [JSON](bolt/stage2_student_from_r64_v44bal4_v3.json) | Matched to Stage-1 v3 (`v44_balanced_v4 + ood288`), `max_abstain_frac=0.015`, split LR `5e-6/5e-5`. Completed (`176/500`, FA `2.13%`, `formal 0.378/0.398`, MLP 10× under-adapted — see audit & v4). |
| Stage-2 MongrelKV student, rank 32, uniform LR, from Stage-1 v3 (`268/500`) (v4) | [Runbook](bolt/stage2_student_from_r64_v44bal4_v4.md) · [JSON](bolt/stage2_student_from_r64_v44bal4_v4.json) · [v3 Audit](bolt/s2v3_forensics.md) | Pinned to Stage-1 v3 `adapter_final` (`268/500`, `2dbafacb...`); restores `r=32/64`, uniform `lr=5e-5`, `11 KV / 5 text`, `max_abstain_frac=0.0225` (`51/2,400`), `plain_anchor=0.18`, `privileged_clean_support_kl=0.05` (`1,321` candidates). Completed (`231/500` at s120, FA `5.53%`, `GenCap 36/40`, `Unseen OOD 50/50`, `Suite 1 PASS`, `L120 0.1635/0.2074` — weak `0.0078` teacher KL & missing fenced code excerpts; see v4 audit & v5). |
| Stage-2 MongrelKV student, rank 64 warm continuation, grounded code excerpts (v5) | [Runbook](bolt/stage2_student_from_r64_v44bal4_v5.md) · [JSON](bolt/stage2_student_from_r64_v44bal4_v5.json) · [v4 Audit](bolt/s2v4_forensics.md) | Warm continuation (`--init-adapter`, `r=64/128`, `lr=4e-6`) from Stage-1 v3 `adapter_final` (`268/500`). Completed (`s30 = 240/499 [48.10%, FA 3.83% PASS]`, `s60 = 237/500 [47.40%, inv=0, FA 4.47% PASS, L120 0.2077/0.2209, Unseen 50/50]`; missed `GenCap 35/40` via `adapter_final` anchor & synthetic code trigger — see v5 audit & v6). |
| Stage-2 MongrelKV student, rank 64 warm continuation from GenCap-36/40 `ckpt90`, `4×` clean KL & `1,262` natural code excerpts (v6) | [Runbook](bolt/stage2_student_from_r64_v44bal4_v6.md) · [JSON](bolt/stage2_student_from_r64_v44bal4_v6.json) · [v5 Audit](bolt/s2v5_forensics.md) | Warm continuation (`--init-adapter` & `--teacher-adapter` = Stage-1 v3 `checkpoint-90`, `263/500`, `GenCap 36/40` PASS, `e9ed4eef...`), `4×` `privileged_clean_support_kl=0.40`, `3×` conflict upsample, `1,262` natural-question in-place fenced code excerpts (`209` fenced draws), `max_abstain_frac=0.012`, `100` steps (`save=20`). `trial-db check`, parser & CPU replay verified. GPU results pending. |

## [Cascade 3](cascade3/)

| Recipe | Files | Qualification |
| --- | --- | --- |
| Stage-1 plain-text RAG teacher v1, v44 balanced v4 | [Runbook](cascade3/stage1_text_teacher_v44bal4.md) · [JSON](cascade3/stage1_text_teacher_v44bal4.json) | Fresh from unrotated BF16 base, 100% full-text RAG (`cascade3_s1.py` staged from `cascade3_c2a_s2.py`), 17 refusal prefixes, `max_abstain_frac=0.015` (`5/12/16`), `316` code draws, `2,048` doc tokens. Completed (`183/193/198`, FA `44.5%` — under-trained; see v1 audit & v2). |
| Stage-1 plain-text RAG teacher v2, v44 balanced v4 | [Runbook](cascade3/stage1_text_teacher_v44bal4_v2.md) · [JSON](cascade3/stage1_text_teacher_v44bal4_v2.json) · [v1 Audit](cascade3/cascade3_s1_v1_forensics.md) | 4× LoRA (`r=32/16`, `8.52M` params), `3e-5/1.2e-5`, `180` steps (`save_steps=45`), 23 refusal prefixes with 1-in-4 capped frequency allocation. Completed (`167/215/221/226`, `raw_fa` crushed `210×` to `0.21%`, `GenCap 37/40` at step 135; remaining gaps: `108` cite-spam loops, `_abs 3/30`, `0/120` fenced code excerpts — see v2 audit & v3). |
| Stage-1 plain-text RAG teacher v3, v44 balanced v4 | [Runbook](cascade3/stage1_text_teacher_v44bal4_v3.md) · [JSON](cascade3/stage1_text_teacher_v44bal4_v3.json) · [v2 Audit](cascade3/cascade3_s1_v2_forensics.md) | Trailing citation headers (`5,606` trailing + `2,009` `"Memory "` subject, `0` citation-first positives) + forced bare-cite EOS UL (`0.50×0.50`) + single calibrated `prefix_ul` (`0.25×0.50`, zero stacked `hp_brier`/`ref_ul`/`abs_brier`, `max_abstain_frac=0.02`) + in-memory `447` grounded verbatim fenced code excerpts + random `[mem:<id>]` remapping (`seed=516`) + `plain_anchor=0.35`. CPU replay verified. GPU results pending. |
| C2A W21 anti-refusal v2 | [Runbook](cascade3/c2a_w21_antifa_v2.md) · [JSON](cascade3/c2a_w21_antifa_v2.json) | Historical ckpt90, 236/500. Includes the restart from step 60. |
| C2B v44 balanced v4 | [Runbook](cascade3/c2b_v44bal4.md) · [JSON](cascade3/c2b_v44bal4.json) | Proposed 90-step run on v44 balanced v4 (`ood288` excluded; chat-only trainer). Audited against recovered `cascade3_c2a_s2.py` (`+5` refusal suffixes, `max_abstain_frac=0.015`, `2,048` doc tokens, `symbol_loss_weight=3.0`, `long_ans_anti_eos=0`, `required_ids` & `fact_spans` fixes). GPU results pending. |

## [Qwen4](qwen4/)

| Recipe | Files | Qualification |
| --- | --- | --- |
| Stage-1 plain-text RAG teacher v1, v44 balanced v4 | [Runbook](qwen4/stage1_text_teacher_v44bal4.md) · [JSON](qwen4/stage1_text_teacher_v44bal4.json) · [FA Audit](qwen4/qwen4_fa_forensics.md) | Fresh from BF16 base, 100% plain-text RAG (`QSA Q/K/V/O r=8`, CPU PLE, `layer.mlp` GC, 8 frequency-weighted Qwen4 refusal suffixes covering `87–93%` of FAs, `max_abstain_frac=0.015`, 8-chunk pad). Completed (`281/500` peak at step 50, FA `30.64%`, GC `34/40`; step 100 collapsed to `231/499` via 52 bare citations & `3,367×` vanishing joint UL — see v1 audit & v2). |
| Stage-1 plain-text RAG teacher v2, v44 balanced v4 | [Runbook](qwen4/stage1_text_teacher_v44bal4_v2.md) · [JSON](qwen4/stage1_text_teacher_v44bal4_v2.json) · [v1 Audit](qwen4/qwen4_s1_v1_forensics.md) | Fresh from BF16 base, `50` steps (`save_steps=10`), trailing citation headers + forced bare-EOS UL + mean per-token suffix UL + `96`-tok plain anchor. Eval live: cured bare cites (`0` across all suites), cleared `GenCap 36/40` & `Locked-120` floors (`eval-50`), `eval-10` `sym=0.2487`; `eval-50` `FA=32.8%` (`97.4%` exact penalized prefixes -> capacity/step limited at `r=8`, `50` steps). |
| Stage-1 plain-text RAG teacher v3, v44 balanced v4 | [Runbook](qwen4/stage1_text_teacher_v44bal4_v3.md) · [JSON](qwen4/stage1_text_teacher_v44bal4_v3.json) | Scales `v2`'s `bare=0` / `GenCap 36/40` foundation to `4×` capacity (`QSA r=32/64`, `6.88M` params), `lr=4e-5`, `120` steps (`save_steps=30`), `2×` mean per-token refusal UL (`0.80×1.0`, weights `[48,25,18,6,2,1]`), `plain_anchor=0.60×0.75`, plus in-place `447` natural-question fenced code excerpts & random `[mem:<id>]` remapping (`seed=516`). CPU replay + 4L Qwen4 `r=32` gradient probe verified. GPU results pending. |
| Q1B Batch 10 MHSP K4V8/L35Q8 | [Runbook](qwen4/q1b_mhsp_k4v8_l35q8.md) · [JSON](qwen4/q1b_mhsp_k4v8_l35q8.json) | Historical ckpt50, 287/499 valid, one invalid. Full parity failed. |

## Adapting the recipe

Use the matching runbook and JSON together. Stage the specified code, tokenizer, models and data under a fresh worker root. Check input hashes and preserve the seed, saved answers and evaluation protocol. Keep machine paths, credentials and run artifacts outside the repository. Historical scores do not imply promotion.

Bolt uses full commands in `bolt_argv`. Run the preparation blocks first, including `$OOD` for MongrelKV students and `$PAIRS` for Stage-2. Start fresh on unrotated BF16 weights. Full language LoRA covers attention and MLP projections. The scope selects controller layers.

Cascade and Qwen use ordered script and argument arrays in `commands`. Expand variables within each element and prepend `python -u`. Follow the runbook for environment, restart boundaries and certification. Use the named warm-start adapters. The specialized worker scripts are separate from the generic family presets in `train_approach1_lora.py`.

| Family | Adapter and runtime |
| --- | --- |
| Cascade 3 | The generic preset trains attention only. C2A and C2B also train Mamba-2 in_proj LoRA. Disable thinking and omit reasoning effort. |
| Qwen4 | Train QSA Q/K/V/O only. Freeze experts, router, indexer, GDN and CPU-offloaded PLE embeddings. Force reasoning effort off. |
