# Mindfall Experiments (`trial-db`)

An open empirical experiment registry for **Mindfall** and **MongrelKV** (`MKKV` / `MHSP` / `CHSP`) training runs, checkpoint metrics, training telemetry, diagnostic failure traces, causal `parent -> child` knob deltas, and retired hypotheses — powered by an embedded **MongrelDB** database (`mongreldb-core` + `mongreldb-query` DataFusion SQL, WAL, Bε-tree memtable, `.sr` sorted runs, MVCC, Bitmap indexes, and FM-indexes).

> **Zero SQLite. Zero DuckDB.** Every query, causal effect table, Pareto frontier, failure cluster, and pre-launch guard runs directly against embedded MongrelDB via DataFusion SQL.

## Reusable Recipes (Per-Model)

All model families follow the standardized two-stage **Stage-1 Plain-Text Teacher → Forensic Audit → Versioned Recipe → Matched Stage-2 Compressed-State Student → Full Certification** workflow documented in [Standard Champion Training Process Flow](recipes/README.md#standard-champion-training-process-flow).

See the [recipe index](recipes/README.md) and per-model recipe directories (82 permanent recipes total: 40 Bolt, 26 Qwen4, 16 Cascade 3; see also [Bolt & Qwen4 Champion Forensics](recipes/champion_forensics.md)):
- **Nemotron-3.5-Bolt-E4B (`recipes/bolt/` — `40` recipes):**
  - [Frozen Base No-RAG (`mem_off`, `0` adapter — `Wu 4.20%`, `non_abs 0.64%`, `FA 39.15%`)](recipes/bolt/eval_frozen_base_no_rag.md) ([JSON](recipes/bolt/eval_frozen_base_no_rag.json))
  - [Frozen Base + Text RAG (`Wu 41.40%`, `FA 32.55%`, `GC 34/40`, `HP500 0.1616 / 78.4%`)](recipes/bolt/eval_frozen_base_text_rag.md) ([JSON](recipes/bolt/eval_frozen_base_text_rag.json))
  - [`W20_CleanTextRAG_FromBase` reference baseline (`Wu 42.80%`, `FA 1.70%`, `GC 36/40`, `HP500 0.3551 / 66.6%`)](recipes/bolt/w20_clean_text_rag_from_base.md) ([JSON](recipes/bolt/w20_clean_text_rag_from_base.json))
  - [Stage-1 `r=64` plain-text RAG teacher (`v44_balanced_v3`)](recipes/bolt/stage1_r64_text_teacher_v44bal3.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal3.json))
  - [Stage-1 `r=64` plain-text RAG teacher v2 (`v44_balanced_v3`, 8-chunk distractor padding + `abs_cap=0.015`)](recipes/bolt/stage1_r64_text_teacher_v44bal3_v2.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal3_v2.json))
  - [Stage-1 `r=64` plain-text RAG teacher v3 (`v44_balanced_v4` + `ood288`, 8-chunk distractor padding + `abs_cap=0.015`)](recipes/bolt/stage1_r64_text_teacher_v44bal4_v3.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal4_v3.json))
  - [Stage-1 `r=64` plain-text RAG teacher v4 (`v44_balanced_v4`, superseded by v5)](recipes/bolt/stage1_r64_text_teacher_v44bal4_v4.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal4_v4.json))
  - [Stage-1 `r=64` plain-text RAG teacher v5 (`v44_balanced_v5`, `1,200` verbatim fenced blocks)](recipes/bolt/stage1_r64_text_teacher_v44bal4_v5.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal4_v5.json))
  - [Stage-1 `r=64` plain-text RAG teacher v6 (`v44_balanced_v6`, `1,300` raw unfenced blocks)](recipes/bolt/stage1_r64_text_teacher_v44bal6_v6.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal6_v6.json))
  - [Stage-1 `r=32` plain-text RAG teacher v8 (`100% v44_balanced_v7` clean control — **#1 Bolt `ckpt180 54.40%`, `L120 0.3342/0.3304`, `HP500 0.5719`**)](recipes/bolt/stage1_r32_text_teacher_v44bal7_v8.md) ([JSON](recipes/bolt/stage1_r32_text_teacher_v44bal7_v8.json))
  - [Stage-1 `r=32` plain-text RAG teacher v8base (`100% v44_balanced_v7` pure stock base anchor A/B)](recipes/bolt/stage1_r32_text_teacher_v44bal7_v8base.md) ([JSON](recipes/bolt/stage1_r32_text_teacher_v44bal7_v8base.json))
  - [Stage-1 `r=32` plain-text RAG teacher v8base_lowfa (`100% v44_balanced_v7` pure stock base, `abs_cap=0.015`)](recipes/bolt/stage1_r32_text_teacher_v44bal7_v8base_lowfa.md) ([JSON](recipes/bolt/stage1_r32_text_teacher_v44bal7_v8base_lowfa.json))
  - [Stage-1 `r=64` plain-text RAG teacher v8_r64 (`100% v44_balanced_v7` 1-variable `r=64/128` clone of `v8`)](recipes/bolt/stage1_r64_text_teacher_v44bal7_v8_r64.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal7_v8_r64.json))
  - [Stage-1 `r=64` plain-text RAG teacher v8_r64_lowfa (`100% v44_balanced_v7` pure stock base, `r=64/128`, `abs_cap=0.015`)](recipes/bolt/stage1_r64_text_teacher_v44bal7_v8_r64_lowfa.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal7_v8_r64_lowfa.json))
  - [Stage-1 `r=32` plain-text RAG teacher `v8base135_to_v8anchor` (warm off `v8base/135`, `v8/180` KL `0.30` + plain anchor, `45` steps)](recipes/bolt/stage1_r32_text_teacher_v44bal7_v8base135_to_v8anchor.md) ([JSON](recipes/bolt/stage1_r32_text_teacher_v44bal7_v8base135_to_v8anchor.json))
  - [Stage-1 `r=32` plain-text RAG teacher `v8_anchor135` (fresh from stock base, `v8base/135` plain anchor, `225` steps)](recipes/bolt/stage1_r32_text_teacher_v44bal7_v8_anchor135.md) ([JSON](recipes/bolt/stage1_r32_text_teacher_v44bal7_v8_anchor135.json))
  - [Stage-2 student from `r=64` teacher (`v44_balanced_v3`)](recipes/bolt/stage2_student_from_r64_v44bal3.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal3.json))
  - [Stage-2 student from `r=64` teacher v3 (`v44_balanced_v4` + `ood288`, `abs_cap=0.015`, 8-chunk distractor padding)](recipes/bolt/stage2_student_from_r64_v44bal4_v3.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal4_v3.json))
  - [Stage-2 student v4 from `r=64` teacher v3 (`268/500`, `r=32`, uniform `lr=5e-5`, `abs_cap=0.0225`, `clean_kl=0.05`)](recipes/bolt/stage2_student_from_r64_v44bal4_v4.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal4_v4.json) · [v3 Audit](recipes/bolt/s2v3_forensics.md))
  - [Stage-2 student v5 from `r=64` teacher v3 (`268/500`, warm `r=64` `lr=4e-6`, `clean_kl=0.10`, `447` fenced code excerpts, `abs_cap=0.01`)](recipes/bolt/stage2_student_from_r64_v44bal4_v5.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal4_v5.json) · [v4 Audit](recipes/bolt/s2v4_forensics.md))
  - [Stage-2 student v6 from GenCap-36/40 `ckpt90` (`263/500`, `clean_kl=0.40`, `3×` conflict, `1,262` natural-question fenced code excerpts, `100` steps `save=20` — **#1 Bolt KV Champion `50.00%`**)](recipes/bolt/stage2_student_from_r64_v44bal4_v6.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal4_v6.json) · [v5 Audit](recipes/bolt/s2v5_forensics.md))
  - [Stage-2 student v7a control (`cf=0.02`, `abs_cap=0.01`, `96`-tok plain anchor)](recipes/bolt/stage2_student_from_r64_v44bal4_v7a_control.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal4_v7a_control.json))
  - [Stage-2 student v7b bounded code (`892` tokenizer-bounded source blocks)](recipes/bolt/stage2_student_from_r64_v44bal4_v7b_bounded_code.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal4_v7b_bounded_code.json))
  - [Stage-2 student v7c bounded code + Wu grounding (`892` bounded blocks + `705` grounding rows)](recipes/bolt/stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding.json))
  - [Stage-2 student v8a (`v44_balanced_v6`, `1,300` raw blocks, `cf=0.045`, `abs_cap=0.01`)](recipes/bolt/stage2_student_from_r64_v44bal6_v8a.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal6_v8a.json))
  - [Stage-2 student v8b (`r=32/64` warm off `Bolt v8 ckpt-180`, `60` steps, `abs_cap=0.010`, `+400` update supplement)](recipes/bolt/stage2_student_from_r32_v44bal7_v8b.md) ([JSON](recipes/bolt/stage2_student_from_r32_v44bal7_v8b.json))
  - [Stage-2 student v8c (`r=32/64` warm off `Bolt v8 ckpt-180`, 75/25 KV/text, `100` steps, `abs_cap=0.015`, early-stop `_abs >= 20/30`)](recipes/bolt/stage2_student_from_r32_v44bal7_v8c.md) ([JSON](recipes/bolt/stage2_student_from_r32_v44bal7_v8c.json))
  - [Stage-2 student v8d (`r=32/64` warm off `Bolt v8 ckpt-180`, 25% `indirect_evidence_v1` / 75% stratified `v7`, `40` steps, `lr=2e-6`)](recipes/bolt/stage2_student_from_r32_v44bal7_v8d.md) ([JSON](recipes/bolt/stage2_student_from_r32_v44bal7_v8d.json))
  - [Stage-2 student `s2_v8_180_v2` (anti-terse `2×` W21 multi+temp off `Bolt v8 ckpt-180`, `100` steps, `gold_rank0=0.50`)](recipes/bolt/s2_v8_180_v2.md) ([JSON](recipes/bolt/s2_v8_180_v2.json))
  - [Stage-2 student `s2_v8base_135_v1a` (anti-terse `2×` W21 multi+temp off pure-base `Bolt v8base ckpt-135`, `100` steps)](recipes/bolt/s2_v8base_135_v1a.md) ([JSON](recipes/bolt/s2_v8base_135_v1a.json))
  - [Stage-2 student `s2_v8base_180_v1` (anti-terse `2×` W21 multi+temp off pure-base `Bolt v8base ckpt-180`, `100` steps)](recipes/bolt/s2_v8base_180_v1.md) ([JSON](recipes/bolt/s2_v8base_180_v1.json))
  - [Text-RAG polish `s2_v8base_135_v1b` (`25%` synth600 dedup/updates/dates + `75%` anti-terse `v7` off `Bolt v8base ckpt-135`, `45` steps)](recipes/bolt/s2_v8base_135_v1b.md) ([JSON](recipes/bolt/s2_v8base_135_v1b.json))
  - [Text-RAG polish `s2_v8base_180_v2` (`25%` synth600 indirect-reasoning + contrastive twins + `75%` anti-terse `v7` off `Bolt v8base ckpt-180`, `30` steps)](recipes/bolt/s2_v8base_180_v2.md) ([JSON](recipes/bolt/s2_v8base_180_v2.json))
  - [Stage-2 student `s2_v8base_180_v2_s2v6cf` (`r=32/64` off `s2_v8base_180_v2 final`, restored `s2v6` CF/conflict/anchor knobs + `2×` W21 + `par=0`)](recipes/bolt/s2_v8base_180_v2_s2v6cf.md) ([JSON](recipes/bolt/s2_v8base_180_v2_s2v6cf.json))
  - [Stage-2 student `s2_v8_180_s2v6cf` (`r=32/64` off `Bolt v8 ckpt-180`, `s2v6` CF/conflict/anchor knobs + `abs_cap=0.015`)](recipes/bolt/s2_v8_180_s2v6cf.md) ([JSON](recipes/bolt/s2_v8_180_s2v6cf.json))
  - [Stage-2 student `s2_v8_180_v2_tkl075` (`r=32/64` off `Bolt v8 ckpt-180`, 1-feature `s2_v8_180_v2` + `teacher_kl_weight=0.075` skip-abstain)](recipes/bolt/s2_v8_180_v2_tkl075.md) ([JSON](recipes/bolt/s2_v8_180_v2_tkl075.json))
  - [Stage-2 student `s2_v8_r64_180_s2v6cf` (`r=64/128` off `Bolt v8_r64 ckpt-180`, `s2v6` CF/conflict/anchor knobs + `abs_cap=0.015`)](recipes/bolt/s2_v8_r64_180_s2v6cf.md) ([JSON](recipes/bolt/s2_v8_r64_180_s2v6cf.json))
  - [Zero-teacher direct 4-layer MongrelKV student (`r=32`, KV70/text30, `v44_balanced_v3`)](recipes/bolt/direct_r32_kv70_text30_v44bal3.md) ([JSON](recipes/bolt/direct_r32_kv70_text30_v44bal3.json))
  - [Zero-teacher direct 4-layer MongrelKV student (`r=32`, KV70/text30, `v44_balanced_v4` + `ood288`)](recipes/bolt/direct_r32_kv70_text30_v44bal4.md) ([JSON](recipes/bolt/direct_r32_kv70_text30_v44bal4.json))
  - [Zero-teacher direct 5-layer MongrelKV student (`fa_plus_22`, `r=32`, KV70/text30, `v44_balanced_v3` — retired `HYP-037`)](recipes/bolt/direct_r32_fa5_plus22_kv70_text30_v44bal3.md) ([JSON](recipes/bolt/direct_r32_fa5_plus22_kv70_text30_v44bal3.json))
- **Cascade 3-30B-A3B (`recipes/cascade3/` — `16` recipes):**
  - [Frozen Base No-RAG (`mem_off`, `Wu 5.60%`, `non_abs 1.28%`, `FA 83.62%`)](recipes/cascade3/eval_frozen_base_no_rag.md) ([JSON](recipes/cascade3/eval_frozen_base_no_rag.json))
  - [Frozen Base + Text RAG (`Wu 34.60%`, `FA 51.06%`, `GC 35/40`)](recipes/cascade3/eval_frozen_base_text_rag.md) ([JSON](recipes/cascade3/eval_frozen_base_text_rag.json))
  - [Stage-1 `v9 / adapter_final` Zero-Shot `CHSP` (`chsp_k8v4_l5k4v8` — `Wu 48.80%`, `FA 2.98%`, `L120 0.3243/0.2908`)](recipes/cascade3/eval_v9_final_chsp_zeroshot.md) ([JSON](recipes/cascade3/eval_v9_final_chsp_zeroshot.json))
  - [Stage-1 plain-text RAG teacher v1 (`v44_balanced_v4`, fresh from base, 17 refusal prefixes, `abs_cap=0.015`)](recipes/cascade3/stage1_text_teacher_v44bal4.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal4.json))
  - [Stage-1 plain-text RAG teacher v2 (`v44_balanced_v4`, `r=32/16`, `3e-5/1.2e-5`, `180` steps, 23 capped-frequency prefixes)](recipes/cascade3/stage1_text_teacher_v44bal4_v2.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal4_v2.json) · [v1 Audit](recipes/cascade3/cascade3_s1_v1_forensics.md))
  - [Stage-1 plain-text RAG teacher v3 (`v44_balanced_v4`, trailing citations + bare-EOS UL + calibrated `prefix_ul` + `447` fenced code excerpts)](recipes/cascade3/stage1_text_teacher_v44bal4_v3.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal4_v3.json) · [v2 Audit](recipes/cascade3/cascade3_s1_v2_forensics.md))
  - [Stage-1 plain-text RAG teacher v4 (`v44_balanced_v4`, preempted at `ckpt45` to pivot to v5)](recipes/cascade3/stage1_text_teacher_v44bal4_v4.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal4_v4.json))
  - [Stage-1 plain-text RAG teacher v5 (`v44_balanced_v5`, `attn r=64/128`, `mamba r=16/32`, `576` unique code blocks — **#1 C3 Wu25 `49.80%`**)](recipes/cascade3/stage1_text_teacher_v44bal5_v5.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal5_v5.json))
  - [Stage-1 plain-text RAG teacher v6 (`v44_balanced_v6`, `225` steps, `1,300` raw blocks — **#1 C3 Locked-120 `0.3301/0.2725` & GenCap `39/40`**)](recipes/cascade3/stage1_text_teacher_v44bal6_v6.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal6_v6.json))
  - [Stage-1 plain-text RAG teacher v8 (`100%` native `v44_balanced_v7` clean control, `2.78%` abstentions)](recipes/cascade3/stage1_text_teacher_v44bal7_v8.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal7_v8.json))
  - [Stage-1 plain-text RAG teacher v9 (Codex causal-diff fix: `365` W21 + `250` fenced code + `21` conflict-v3, `attn_lr=3e-5`, `mamba_lr=1.2e-5`, `abs_cap=0.02`)](recipes/cascade3/stage1_text_teacher_v44bal7_v9.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal7_v9.json))
  - [Stage-1 plain-text RAG teacher v10 (raw verbatim code `0` fences + `72/3600` [`2.00%`] neg twins + `prefix_ul 0.15/0.30` + `200` indirect-evidence + `gold_rank0=0.50`)](recipes/cascade3/stage1_text_teacher_v44bal7_v10.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal7_v10.json))
  - [Stage-1 plain-text RAG teacher v11 (96GB `npG4-uk10`: raw verbatim code `0` fences + diversified `72/3600` negs [`40` twins + `16` temp + `16` agg] + restored `step2_ss`/W21 + `gold_rank0=0.80`)](recipes/cascade3/stage1_text_teacher_v44bal7_v11.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal7_v11.json))
  - [`C2A` `CHSP v2` anti-FA v2 provenance (`ckpt90` `47.20%`)](recipes/cascade3/c2a_w21_antifa_v2.md) ([JSON](recipes/cascade3/c2a_w21_antifa_v2.json))
  - [`C2B` `CHSP v2` on `v44_balanced_v4 + multidoc_conflict_sft_v2`](recipes/cascade3/c2b_v44bal4.md) ([JSON](recipes/cascade3/c2b_v44bal4.json))
  - [Stage-2 `CHSP` Student v1 (parameterized `--init-adapter`, `chsp_k8v4_l5k4v8`, `HYP-014` Brier + `priv_kl=0.35`, `60` steps, 96GB G4)](recipes/cascade3/stage2_chsp_student_v1.md) ([JSON](recipes/cascade3/stage2_chsp_student_v1.json))
- **Qwen4-35B-A3B (`recipes/qwen4/` — `26` recipes):**
  - [Frozen Base No-RAG (`mem_off`, `0` adapter — `Wu 5.80%`, `non_abs 1.70%`, `FA 84.04%`)](recipes/qwen4/eval_frozen_base_no_rag.md) ([JSON](recipes/qwen4/eval_frozen_base_no_rag.json))
  - [Frozen Base + Text RAG (`Wu 56.80%`, `FA 30.00%`, `GC 34/40`)](recipes/qwen4/eval_frozen_base_text_rag.md) ([JSON](recipes/qwen4/eval_frozen_base_text_rag.json))
  - [Stage-1 `v7 / ckpt-140` Zero-Shot `MHSP v2` *(historical — parent `v7` disqualified from active comparisons due to refusal-UL tokenizer mismatch)*](recipes/qwen4/eval_v7_140_mhsp_v2_zeroshot.md) ([JSON](recipes/qwen4/eval_v7_140_mhsp_v2_zeroshot.json))
  - [Stage-1 plain-text RAG teacher v1 (`v44_balanced_v4`, fresh from base, 8 frequency-weighted refusal suffixes, `abs_cap=0.015`)](recipes/qwen4/stage1_text_teacher_v44bal4.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal4.json) · [FA Audit](recipes/qwen4/qwen4_fa_forensics.md))
  - [Stage-1 plain-text RAG teacher v2 (`v44_balanced_v4`, `50` steps, trailing citations + bare-EOS UL + per-token suffix UL + `96`-tok plain anchor)](recipes/qwen4/stage1_text_teacher_v44bal4_v2.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal4_v2.json) · [v1 Audit](recipes/qwen4/qwen4_s1_v1_forensics.md))
  - [Stage-1 plain-text RAG teacher v3 (`v44_balanced_v4`, `QSA r=32/64`, `lr=4e-5`, `120` steps, `2×` per-token suffix UL `0.80` — **FA crushed 4× to `7.02%`, GC `38/40`, L120 `0.2816/0.2860`**)](recipes/qwen4/stage1_text_teacher_v44bal4_v3.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal4_v3.json))
  - [Stage-1 plain-text RAG teacher v4 (`v44_balanced_v5`, `QSA r=64/128`, `bare_eos_prob=1.0`, `15` prefixes — **FA `5.53%`, non_abs `56.60%`, HP500 `0.6995`**)](recipes/qwen4/stage1_text_teacher_v44bal5_v4.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal5_v4.json))
  - [Stage-1 plain-text RAG teacher v5 (`v44_balanced_v6`, `QSA r=64/128`, `lr=2e-5`, `save=20`, `1,300` raw blocks — **#1 Qwen4 GenCap `39/40`**)](recipes/qwen4/stage1_text_teacher_v44bal6_v5.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal6_v5.json))
  - [Stage-1 plain-text RAG teacher v7 *(historical — disqualified from active comparisons due to refusal-UL tokenizer mismatch)*](recipes/qwen4/stage1_text_teacher_v44bal7_v7.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal7_v7.json))
  - [Stage-1 plain-text RAG teacher v8 (**sole legitimate Qwen4 Stage-1 Text-RAG baseline:** `eval-140 54.40%`, `non_abs 56.81%`, `FA 1.06%`, `GC 37/40`, `L120 0.2791/0.3104`)](recipes/qwen4/stage1_text_teacher_v44bal7_v8.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal7_v8.json))
  - [Stage-1 plain-text RAG teacher `v9a` (Teacher A — Evidence Discrimination: fresh Base `r=64`, `120` steps, `6.25%` negs, `180` reversible update pairs, decoupled `ref_ul=0.20@0.50 P7`)](recipes/qwen4/stage1_text_teacher_v44bal7_v9a.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal7_v9a.json))
  - [Stage-1 plain-text RAG teacher `v9b` (Teacher B — Cascade-Style Reasoning Curriculum: fresh Base `r=64`, `160` steps, `47.5%` MS+TR, `w21_conclusion` disabled + fenced code, `5.0%` negs, `128` reversible pairs, `ref_ul=0.25@0.60 P13`)](recipes/qwen4/stage1_text_teacher_v44bal7_v9b.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal7_v9b.json))
  - [Stage-1 plain-text RAG teacher `v9c` (Teacher C — Fast Calibration Recovery: warm off `v8/140`, `40` steps `lr=3e-6`, `7.5%` negs, `48` reversible pairs, Brier `.65` / tok2m `.45`, `ref_ul=0.05@0.20 P7`)](recipes/qwen4/stage1_text_teacher_v44bal7_v9c.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal7_v9c.json))
  - [`Q1B` `MHSP K4V8/L35Q8` champion provenance (`ckpt50` `57.52%`)](recipes/qwen4/q1b_mhsp_k4v8_l35q8.md) ([JSON](recipes/qwen4/q1b_mhsp_k4v8_l35q8.json))
  - [Stage-2 `MHSP v2` Student v1 *(historical — parent `v7` disqualified from active comparisons)*](recipes/qwen4/stage2_mhsp_v2_student_v1.md) ([JSON](recipes/qwen4/stage2_mhsp_v2_student_v1.json))
  - [Stage-2 `MHSP v2` Student v2 (parent `v8 eval-140` `56.81% non_abs`, `3.75%` diversified negs, class-balanced `abstain_brier=0.50` + `tok2m=0.35` + `hard_pos_brier=0.04`, `60` steps)](recipes/qwen4/stage2_mhsp_v2_student_v2.md) ([JSON](recipes/qwen4/stage2_mhsp_v2_student_v2.json))
  - [Stage-2 `MHSP v2` Student v3 (30-step abstention-calibration polish off `student_v2/ckpt-40`, `10.0%` diversified negs, `abstain_brier=0.65` + `tok2m=0.45`, `plain_anchor=0.90/0.75`)](recipes/qwen4/stage2_mhsp_v2_student_v3.md) ([JSON](recipes/qwen4/stage2_mhsp_v2_student_v3.json))
  - [Stage-2 `MHSP v2` Student v4 (30-step paired sufficiency + chronological-update discrimination polish off `student_v2/ckpt-40`, `lr=2e-6`, hard loss gating on `144` paired draws)](recipes/qwen4/stage2_mhsp_v2_student_v4.md) ([JSON](recipes/qwen4/stage2_mhsp_v2_student_v4.json))
  - [Stage-2 `MHSP v2` Student v4 From Base (40-step direct-from-Frozen-Base QSA-10L `r=64` paired discrimination, `lr=1e-5`, `priv_kl=0`, `192` paired draws)](recipes/qwen4/stage2_mhsp_v2_student_v4_from_base.md) ([JSON](recipes/qwen4/stage2_mhsp_v2_student_v4_from_base.json))
  - [Stage-2 `MHSP v2` Student `C1` (`v9c_retain` off `v9c/ckpt-25`, `40` steps `lr=1.5e-6`, `10/6` state/text, `priv_kl=0.10`, `ref_ul=0`, `brier=0.75` / `tok2m=0.50`, `48` suff + `56` upd pairs)](recipes/qwen4/stage2_mhsp_v2_student_c1.md) ([JSON](recipes/qwen4/stage2_mhsp_v2_student_c1.json))
  - [Stage-2 `MHSP v2` Student `C2` (`v9c_recover` off `v9c/ckpt-25`, `40` steps `lr=2.5e-6`, `11/5` state/text, `priv_kl=0.30`, `ref_ul=0.10@0.30`, `128` MS / `112` TR + `56` upd pairs)](recipes/qwen4/stage2_mhsp_v2_student_c2.md) ([JSON](recipes/qwen4/stage2_mhsp_v2_student_c2.json))
  - [Stage-2 `MHSP v2` Student `A1` (`v9a_discrim` off `v9a/ckpt-120`, `40` steps `lr=3.0e-6`, `11/5` state/text, `priv_kl=0.15`, `ref_ul=0.22@0.55 P7`, `plain=0.85/0.90`, `40` suff + `48` upd + `112` code)](recipes/qwen4/stage2_mhsp_v2_student_a1.md) ([JSON](recipes/qwen4/stage2_mhsp_v2_student_a1.json))
  - [Stage-2 `MHSP v2` Student `A2` (`v9a_ku` off `v9a/ckpt-120`, `40` steps `lr=2.5e-6`, `12/4` state/text, `priv_kl=0.10`, `ref_ul=0.20@0.55 P7`, `64` upd + `48` conflict + `112` code)](recipes/qwen4/stage2_mhsp_v2_student_a2.md) ([JSON](recipes/qwen4/stage2_mhsp_v2_student_a2.json))
  - [Stage-2 `MHSP v2` Student `B1` (`v9b_reason` off `v9b/ckpt-140`, `40` steps `lr=2.5e-6`, `11/5` state/text, `priv_kl=0.15`, `P13 ref_ul=0.25@0.60`, `32` suff + `40` upd + `96` fenced code)](recipes/qwen4/stage2_mhsp_v2_student_b1.md) ([JSON](recipes/qwen4/stage2_mhsp_v2_student_b1.json))
  - [Stage-2 `MHSP v2` Student `B2` (`v9b_ground` off `v9b/ckpt-140`, `40` steps `lr=2.0e-6`, `10/6` state/text, `priv_kl=0.15`, `full_doc_kl=0.05`, `P7 ref_ul=0.20@0.55`, `36` suff + `44` upd + `112` fenced code)](recipes/qwen4/stage2_mhsp_v2_student_b2.md) ([JSON](recipes/qwen4/stage2_mhsp_v2_student_b2.json))
  - [Stage-2 `MHSP v2` Student `B1R` (`v9b_reason_lowfa` Wave-4 off `v9b/ckpt-140`, `40` steps `lr=3.5e-6`, `priv_kl=0`, `P6_B1R ref_ul=0.55@0.80`, `hard_pos_brier=0.080`, `3.75%` neg, `160` MS / `144` TR)](recipes/qwen4/stage2_mhsp_v2_student_b1r.md) ([JSON](recipes/qwen4/stage2_mhsp_v2_student_b1r.json))

## Per-Model MongrelDB Databases & Leaderboards

Each model family lives in its own isolated embedded **MongrelDB** database and canonical ledger directory:

| Model Family | Database | Canonical Ledger | Leaderboard Exports | Live Counts |
|---|---|---|---|---|
| **Nemotron-3.5-Bolt-E4B** (`bolt_e4b`) | `db/bolt/` | `ledger/bolt/` | [Markdown](ledger/bolt/leaderboard.md) · [CSV](ledger/bolt/leaderboard.csv) · [JSONL](ledger/bolt/leaderboard.jsonl) | `148` runs (`0` running, `1` paused), `333` ckpts, `24` traces, `31` guards |
| **Qwen4-35B-A3B** (`qwen4_35b`) | `db/qwen4/` | `ledger/qwen4/` | [Markdown](ledger/qwen4/leaderboard.md) · [CSV](ledger/qwen4/leaderboard.csv) · [JSONL](ledger/qwen4/leaderboard.jsonl) | `33` runs (`1` running), `143` ckpts, `4` traces, `8` guards |
| **Cascade 3-30B-A3B** (`cascade3_30b`) | `db/cascade3/` | `ledger/cascade3/` | [Markdown](ledger/cascade3/leaderboard.md) · [CSV](ledger/cascade3/leaderboard.csv) · [JSONL](ledger/cascade3/leaderboard.jsonl) | `20` runs (`0` running), `57` ckpts, `17` traces, `8` guards |

## End-Game Champion Matrix

| Model Family | Frozen Base No-RAG (`mem_off`) | Frozen Base + Text RAG | Stage-1 Text-RAG Trained | Compressed-State Champion (`LME-500`) | Champion `HP500` & Deployment |
|---|---|---|---|---|---|
| **Bolt E4B** (`MKKV Q4`) | **`4.20%`** (`non_abs 0.64%`, `FA 39.2%`) ([Recipe](recipes/bolt/eval_frozen_base_no_rag.md)) | `41.40%` (`FA 32.6%`, `GC 34`) ([Recipe](recipes/bolt/eval_frozen_base_text_rag.md)) | `v8/180` **`54.40%`** ([Recipe](recipes/bolt/stage1_r32_text_teacher_v44bal7_v8.md)) · `W20` `42.80%` ([Recipe](recipes/bolt/w20_clean_text_rag_from_base.md)) | **LOCKED:** `s2v6cf/80` **`49.80%`** (`OOD 50/50`, `S1 13/13`, **`120/120` `Shuffled-V` `-96.4%` Q4 / `-99.2%` INT8**) & `s2v6cf/40` **`49.00%`** (`OOD+S1 13/13`) ([Recipe](recipes/bolt/s2_v8_180_s2v6cf.md)) | **100% DONE:** `ckpt-80` **`Q4 64.4% > BF16 64.0%`** (`FA 0.4%`, `RAG 67.8%`); `Q4_K_M tripi2d` GGUF (`3a434a26...`) **live-verified Zhouyi V3 NPU `16/16` (`24.68 tok/s` PLD, CIX P1 `tripi v2.1.0` `45.6×` cold-RAG TTFT / `6.85×` smaller `22.1 MiB` page, `compose_superpage 4/4` char-exact `79.6×` TTFT + `mem_off` bit-exact) + `llama.cpp` bit-exact (`215.2×` TTFT)** |
| **Qwen4-35B-A3B** (`MHSP v2`) | **`5.80%`** (`non_abs 1.70%`, `FA 84.0%`) ([Recipe](recipes/qwen4/eval_frozen_base_no_rag.md)) | **`56.80%`** (`FA 30.0% FAIL`, `GC 34`) ([Recipe](recipes/qwen4/eval_frozen_base_text_rag.md)) | **`v9c/25` `58.40%`** (`292/500`, `non_abs 59.36%`, `FA 3.62%`, **`GC 38/40`**, ZS `55.80%`) · `v9b/140` ZS **`56.60%`** > RAG `55.00%` ([v9c](recipes/qwen4/stage1_text_teacher_v44bal7_v9c.md) · [v9b](recipes/qwen4/stage1_text_teacher_v44bal7_v9b.md) · [v8](recipes/qwen4/stage1_text_teacher_v44bal7_v8.md)) | **LOCKED CHAMPION:** **`C2/35` `58.80%`** (`294/500`, **beats same-adapter Text-RAG `55.80%` by `+3.00pp` [`p=0.0154`, McNemar `26` vs `11`, `p=0.0201`] & `v9c/25` RAG `58.40%` & Base+RAG `56.80%`!**, ALL-TIME `non_abs 59.36%`, `_abs 15/30`, `FA 3.62%`, `GC 36`, `L120 0.2754/0.2977` `0/0/0`, **`unseen_ood50 50/50` + `Suite 1` `0/400` leaks [`same_dist` + `ood_format`]**, **`120/120` `Shuffled-V` `-81.0%` sym / `-55.8%` ans**) · `B1/40 58.20%` (`temp 54.89%`) · `B1/35 57.80%` ([C2](recipes/qwen4/stage2_mhsp_v2_student_c2.md) · [B1](recipes/qwen4/stage2_mhsp_v2_student_b1.md) · [B1R](recipes/qwen4/stage2_mhsp_v2_student_b1r.md)) | **100% DONE:** `C2/35` **`HP500` ALL-TIME `MHSP v2 hit 73.60% > RAG 72.40%`** (`F1 0.7052 / EM 53.6%`, `0` FA/leaks, faster warm decode `2.01s < 2.15s`); **GGUF #5 `Q4_K_M tripi2d` (`0bf520ae...`, `912/912`, `40/40` bit-exact) live-verified `llama.cpp` `MHSP v2` `4/4` (`pp512 9,747`, `tg128 215.8 tok/s`, `mem_off_eq: true`) + CIX P1 `tripi v2.1.0` Row 6 (`63.1×` vs cold RAG [`1.22s`], `tg128 13.76 tok/s`, `71.8 MiB` portable page [`1.46×` smaller], `10/10` recall — ALL `6/6` CIX P1 rows DONE!)** |
| **Cascade 3-30B-A3B** (`CHSP`) | **`5.60%`** (`non_abs 1.28%`, `FA 83.6%`) ([Recipe](recipes/cascade3/eval_frozen_base_no_rag.md)) | **`34.60%`** (`FA 51.1% FAIL`, `GC 35`) ([Recipe](recipes/cascade3/eval_frozen_base_text_rag.md)) | `v9/225` **`48.60%`** (`FA 2.3%`, `GC 37`) ([Recipe](recipes/cascade3/stage1_text_teacher_v44bal7_v9.md)) · `v10/135` `46.60%` · `v11/45` `45.40%` | **LOCKED:** `v9/225` `CHSP` **`48.80%`** (`FA 2.98%`, `GC 37/40`, `L120 0.3243/0.2908` — beats all 3 baselines!) ([Recipe](recipes/cascade3/eval_v9_final_chsp_zeroshot.md)) | **100% DONE:** `v9/225` **`CHSP 66.8% > RAG 65.8%`** (`F1 0.4374`, `FA 0.20%`); `Q4_K_M` (`75b09623...`) + `tripi2d` (`090453be...`) GGUFs **live-verified `llama.cpp` `CHSP` `4/4` (`pp512 12,831`, `tg128 335 tok/s`) + CIX P1 `tripi@50c9413` pure NoPE `87.8×` warm TTFT (`3.46s` vs `304.0s`) / `26.5 MiB` portable page (`10/10` recall)** |

## Current Registry Snapshot

- **Combined Totals Across All 3 Per-Model MongrelDB Partitions:** **`201` runs** (`1` currently running, `1` paused), **`533` checkpoints**, **`45` forensic failure traces**, **`37` unique retired hypotheses / guards (`HYP-001..HYP-037`)** — `0` UTC lineage inversions, `100%` SHA-256 canonicalized, and `0` open-repository hygiene leaks.
- **Cross-Family `v44_balanced_v7` Controlled A/B Verdict (`100%` native `v7` vs retired `70/30` external mix):**
  - Clean **`100%` native `v44_balanced_v7`** decisively beat the retired `70/30` external mix across **all 3 model families**: Bolt `v8` beat `v7` by **`+7.60pp`** at `ckpt-90` (`50.60%` vs `43.00%`, `avg_w 22.85` vs `11.34`, `multi +12.78pp`, `temp +12.78pp`), **`+4.00pp`** at `ckpt-135` (`51.20%` vs `47.20%`), peaked at **ALL-TIME BOLT RECORD `54.40%` (`272/500`)** at `ckpt-180`, and held `5/5` `GenCap 36/40` vs `35/35/36/36/35`; Cascade 3 `v8` beat `v7` on `GenCap` (`38/37` vs `37/36`) and `ckpt-90` Wu (`41.60%` vs `41.20%`); Qwen4 **`v8`** (sole legitimate `100% v7` Qwen4 Stage-1 baseline; `v7` disqualified from comparisons due to refusal-UL tokenizer mismatch) set Qwen4 `L120` records (`0.2791/0.3104` at `eval-140`, `0.2895/0.3007` at `eval-160`) and **`56.81%` `non_abs`** with `FA 1.06%` (`GC 37/40`).
  - Under identical `70/30`, pure stock-base **`Bolt v7base`** (`plain_anchor_teacher=base`, zero `v2/ckpt-90`) cleanly beat `v2/ckpt-90`-anchored `Bolt v7` on `GenCap` (`5/5 36/40` vs `35/35/36/36/35`) and Wu 2025 (`43.60%` vs `43.00%` at `90`; `48.20%` vs `47.20%` at `135`). Under `100% v7`, **`v8base`** (`max_abstain_frac=0.030`) also beat **`v8base_lowfa`** (`0.015`) across every metric, and **`r=32/64` `v8` (`54.40%`)** beat **`r=64/128` `v8_r64` (`52.60%`)** by `+1.80pp`.
- **Key Empirical Findings Across Model Families:**
  - **Bolt E4B (`MKKV` 4L `fa_5_11_17_23`, `l23q8_restq4` & Stage-1 Text Teacher):**
    - **`stage1_r32_text_teacher_v44bal7_v8` (`100% v44_balanced_v7`, `5/5` complete) & `37/40` Pure-Base / `r=64` Follow-Up Wave:** `v8 ckpt180` hit **ALL-TIME BOLT 4B WU RECORD `54.40%` (`272/500`, `inv=0`)** (`_abs 22/30`, `FA 10.85%`, `L120 RAG 0.3342/0.3304`, `BF16 KV 0.3598/0.3308`, zero-shot `l23q8_restq4 Wu 46.20% [231/500, FA 5.11%, _abs 12/30]` & `L120 0.3106/0.3034/0.9917 [unclosed_f=0]`, Suite 1 `13/13`, Unseen `50/50`); `ckpt90` hit **ALL-TIME BOLT `HP500 0.5719 / EM 40.0%`**. Pure-base **`v8base`** (`completed`, `3× 37/40 STRONG PASS` & **`>= 51.0%` Wu across `135/180/final`!**) delivered `ckpt90 Wu 48.80% (L120 0.2842/0.3011, KV 0.3311/0.3188)`, **`ckpt135 Wu 51.00% (255/500, inv=0, _abs 23/30, FA 5.96%, Unseen OOD 50/50)`**, **`ckpt180` FULL CERT COMPLETE: `Wu 51.60%` (`258/500`, zero-shot `l23q8_restq4 Wu 44.80% [FA 3.19% PASS]` & `L120 0.3421/0.3184/0.9917 PASS`, `L120 RAG 0.3467/0.3241`, `BF16 KV 0.3584/0.3331`, `Unseen OOD 50/50 PASS`, `Suite 1 13/13 PASS`, `HP500 RAG F1 0.5154 / hit 66.8% & BF16 KV hit 64.8% [p=0.28 tie]`)**, and **`ckpt225 (final)` `L120 RAG 0.3568 / 0.3314 / 0.9583` + `Wu 51.20% (256/500)`**; `v8base_lowfa`: `ckpt135 50.00%`, `ckpt180 49.00% (FA 5.74%)`; `v8_r64` (`completed`): `ckpt180 52.60% (BF16 KV 0.3629/0.3137)`, `ckpt135 49.00%`; `v8_r64_lowfa` (`completed`): `ckpt180 47.00% (FA 5.74%)`; **`v8base135_to_v8anchor`** (`completed`, `45/45`, **`3/3 GC 37/40 STRONG PASS`**, **`ckpt30 Wu 51.20% (_abs 23/30, FA 6.60%)` / zero-shot Q4 `Wu 47.20% (FA 1.06% PASS)` & `L120 0.3630/0.3290`**, `final Wu 50.40% (L120 RAG 0.3332/0.3167)`) & **`v8_anchor135`** (`completed`, `225/225`, **`5/5 GC: 35/36/37/37/37 [3× 37/40 STRONG PASS]`**, **`ckpt135 Wu 49.40% (_abs 17/30, FA 3.83% PASS, 4-arm L120 RAG 0.3078/0.3073 | BF16 KV 0.3067/0.3016 | Q4 KV 0.3017/0.2976)`**, **`ckpt180 Wu 50.40% (_abs 22/30, FA 12.77%)`**).
    - **`stage2_student_from_r32_v44bal7_v8b/v8c/v8d` (`completed`) & Anti-Terse / Synth600 / `s2v6cf` / `tkl075` Wave (`s2_v8_180_v2`, `s2_v8base_135_v1a/v1b`, `s2_v8base_180_v1/v2`, `s2_v8base_180_v2_s2v6cf`, `s2_v8_180_s2v6cf`, `s2_v8_180_v2_tkl075`):** **`s2_v8_180_v2`** (`completed`, `7/7 GC 36/40`, 5-point Wu curve) set **NEW ALL-TIME `r=32` 4-BIT KV RECORD at `ckpt20`: `Wu 49.00% (245/500, inv=0, non_abs 49.36%, _abs 13/30 PASS, FA 4.04% PASS, par=0, L120 0.3492/0.3315 [unclosed_f=0], Unseen OOD 50/50 PASS)`** alongside `ckpt10 Wu 46.20% (FA 4.89%, L120 0.3375/0.3218)`, **`ckpt30 L120 0.3662/0.3225/0.9917 + Wu 45.40% (FA 4.04%, par=0)`**, `ckpt40 Wu 47.40% (FA 4.68%, L120 0.3473/0.3198)`, `ckpt60 46.60%`, `ckpt80 L120 0.3348/0.3109`, and `ckpt100 L120 0.3294/0.3115`; **`s2_v8base_180_v2`** (`completed`, `3/3 GC 37/40`, 3-point RAG Wu + 3-point zero-shot Q4 KV Wu COMPLETE!) set **NEW ALL-TIME PURE STOCK-BASE BOLT WU 2025 RECORD at `ckpt10`: `52.00% (260/500, inv=0, non_abs 51.06%, _abs 20/30, FA 11.06%, L120 RAG 0.3464/0.3272 | BF16 KV 0.3472/0.3335 | zero-shot Q4 Wu 45.80% [FA 2.13% PASS] & L120 0.3561/0.3293/0.9833 [unclosed_f=0], Unseen OOD 50/50 PASS)`**, **NEW ALL-TIME BOLT `RAG symF1` (`0.3619/0.3272`), `BF16 KV` (`0.3922/0.3503/0.9833`, `unclosed_f=0`), & `4-BIT KV symF1` zero-shot `l23q8_restq4` (`0.3752/0.3280/0.9833`) + `Wu 51.00%` / zero-shot Q4 `Wu 47.00% (FA 2.98% PASS)` at `ckpt20`**, and `l23q8_restq4 0.3700/0.3329/0.9833 (unclosed_f=0)` + `RAG Wu 50.20%` / zero-shot `BF16 KV 46.40% (FA 3.19%)` vs **`l23q8_restq4 46.20% (FA 2.98%, quant delta -0.20pp p=0.929)`** at `ckpt30 (final)` — now serving as parent/teacher for **`s2_v8base_180_v2_s2v6cf`** (`completed`, `100/100` + 4-point Wu curve complete, restored `s2v6` CF/conflict/anchor knobs, **`8/9 GC 37/40` (`80: 36/40`)**, `ckpt20 Wu 42.80% (FA 2.77%, L120 0.3313/0.3264)`, `ckpt40 L120 0.3215/0.3014`, `ckpt50 Wu 48.00% (FA 2.55% PASS, par=0, L120 0.3485/0.3247)`, **`ckpt60 NEW ALL-TIME 37/40 PURE-BASE 4-BIT KV WU RECORD 48.20% (241/500, inv=0, non_abs 49.36% [ties r=32 4-bit KV non_abs!], _abs 9/30 PASS, FA 2.34% PASS, L120 0.3303/0.3113, unclosed_f=0)`**, `ckpt70 Wu 47.80% (non_abs 49.36%, FA 2.98% PASS, par=0, L120 0.3093/0.3084)`, `ckpt80 L120 0.3030/0.2988`); **`s2_v8_180_s2v6cf`** (`completed`, `100/100` + **ALL 10/10 `10..100` Wu curve complete [`70..100` all `48.8%–49.8%`!]**, `r=32/64` off `Bolt v8 ckpt-180`, `abs_cap=0.015`, **`10/10 GC 36/40 PASS`**, `ckpt10 Wu 46.40%`, `ckpt20 47.20%`, `ckpt30 47.60%`, `ckpt40 FULL CERT COMPLETE: Wu 49.00% (245/500, inv=0, non_abs 49.36%, _abs 13/30 PASS, FA 3.83% PASS, par=0, L120 0.3444/0.3174/0.9917, Unseen OOD 50/50 PASS, Suite 1 13/13 PASS 0/1200 leaks, 3-arm HP500 Q4 63.8% == BF16 63.8% [0.00pp quant loss, FA 1.0%] / RAG 67.6%)`, `ckpt50 47.60%`, `ckpt60 47.20%`, `ckpt70 48.80% (non_abs 50.00%)`, **`ckpt80 FULL CERT COMPLETE — NEW ALL-TIME r=32 4-BIT KV WU RECORD 49.80% (249/500, inv=0, NEW ALL-TIME r=32 4-BIT KV non_abs RECORD 50.43% [237/470], _abs 12/30 PASS, FA 4.26% PASS, par=0, L120 0.3337/0.3144/0.9917, Unseen OOD 50/50 PASS, Suite 1 13/13 PASS 0/400 leaks, 3-arm HP500 Q4 64.4% > BF16 64.0% [FA 0.4%] / RAG 67.8%)`**, `ckpt90 Wu 49.20% (246/500, non_abs 49.57%, _abs 13/30 PASS, FA 4.26% PASS, L120 0.3057/0.3002)`, `final (100) Wu 48.80% (244/500, _abs 13/30 PASS, FA 4.68% PASS, par=0, L120 0.3371/0.3196/0.9917 PASS)`); **`s2_v8_180_v2_tkl075`** (`completed`, `100/100` + 6-point `20/30/40/50/80/100` Wu curve complete: `ckpt20 L120 0.3793/0.3380 + Wu 47.40%`, **`ckpt30 NEW ALL-TIME BOLT 4-BIT KV L120 RECORD 0.3838/0.3389/0.9917 + Wu 47.20%`**, `ckpt40 47.40%`, `ckpt50 47.00%`, `ckpt80 L120 0.3229/0.3164 + Wu 46.20% [231/500, _abs 12/30, FA 4.89%]`, `final (100) 45.80%`); **`s2_v8_r64_180_s2v6cf`** (`completed`, retired dead-end — `r=32` beats `r=64` cleanly by `+3.40pp`: `ckpt40 GC 36/40 + L120 0.3059/0.3293`, `ckpt80 GC 36/40 + L120 0.3183/0.3155 + Wu 46.40% [232/500, _abs 9/30, FA 4.04%]`); pure-weights soups (`eval_only`, `completed`): **`s2_v8_180_s2v6cf_swa_40_70`** (`Wu 48.40% [_abs 12/30, FA 4.89%]`), **`s2_v8_180_s2v6cf_swa_40_80`** (`Wu 47.00% [_abs 12/30, FA 3.62%]`), & **`s2_v8_180_soup_70v2_30cf`** (`L120 0.3604/0.3259`, `Wu 47.60% [_abs 11/30, FA 4.04%]`); `s2_v8base_135_v1a` (`completed`): `ckpt40 Wu 45.80% (FA 1.91%)`, **`ckpt60 Wu 46.00% (230/500, inv=0, FA 3.40% PASS, par=20, L120 0.3192/0.2958)`**; **`s2_v8base_135_v1b` (`completed`) `final (45)`**: **`Wu 51.20% (256/500, inv=0, non_abs 50.64%, _abs 18/30, FA 9.79%, GC 37/40, L120 0.3145/0.3015 | BF16 KV 0.3365/0.3013)`**; `s2_v8d ckpt40`: ALL-TIME 4-bit KV `sym_f1 0.3663/0.3168`; `s2_v8b ckpt20`: ALL-TIME Stage-2 `ans_f1 0.3628/0.3338 + Wu 46.80% + Unseen 50/50`.
    - **`stage2_student_from_r64_v44bal4_v6` (`r=64/128`, warm-start from `stage1_v3 ckpt-90`, `clean_kl=0.40`, `5/5` complete):** **HISTORIC FIRST-EVER `50.00%` BOLT MONGREL-KV CHAMPION — `ckpt60 = 50.00%` (`250/500`, `inv=0`)** (`non_abs 50.21%`, `_abs 46.67% [14/30 PASS]`, `FA 4.04% PASS`, `GenCap 36/40 PASS`, `L120 0.2656/0.2411/0.9833`, **Unseen OOD `50/50` PASS**, **Suite 1 `13/13` PASS `0/400` leaks**, **HP500 KV `cg=68.20%` > RAG `67.80%`**); `ckpt80 = 49.60% (248/500)`; `ckpt40 = 49.40% (247/500, Suite 1 + Unseen + HP500)`; `ckpt100 = 48.20%`; `ckpt20 = 47.60%`.
    - **`stage2_student_from_r64_v44bal6_v8a` (`5/5` complete) & `v7{a,b,c}` (`completed`):** `s2v8a` (`v44_balanced_v6`): `ckpt80 = 48.80% (244/500, Unseen 50/50, HP500 KV cg=68.0% == RAG 68.0%)`, `ckpt60 = 48.60% (243/500, _abs 13/30, FA 4.26%, Unseen 50/50, Suite 1 13/13 PASS)`, `ckpt40 = 47.60% (GC 36/40, FA 3.62%, Unseen 50/50)`, `ckpt100 = 46.80%`, `ckpt20 GC 36/40`. `s2v7a` (`ckpt40` KV `L120 0.2865`, `ckpt60` `FA 2.98%`, `ckpt100` `HP500 cg=70.0%`), `s2v7b` (`ckpt80 48.80%`), `s2v7c` (`ckpt80 49.00%`).
    - **`stage1_r64_text_teacher_v44bal4_v3` (`4/4` complete):** `adapter_final (180) = 53.60%` (`268/500`, `inv=0`) (`ckpt90 = 52.60% [GC 36/40]`, `ckpt135 = 52.40%`, `ckpt45 = 50.00%`).
    - **`direct_r32_kv70_text30_v44bal3` (`4L fa_5_11_17_23`, `4,032 B/tok`) vs `direct_r32_fa5_plus22_kv70_text30_v44bal3` (`5L fa_plus_22`, `5,184 B/tok`, `+28.6%` KV size — `HYP-037` RETIRED):** Matched 4L beat 5L by `+16 Qs` at `ckpt120` (`46.80%` vs `43.60%`) and `+13 Qs` at `ckpt150` (`47.20%` vs `44.60%`), retiring `fa_plus_22` under **`HYP-037`** and locking **`fa_5_11_17_23` (`4,032 B/tok`)** as the Bolt champion scope.
  - **Qwen4-35B-A3B (`MHSP K4V8/L35Q8` & Stage-1 Text Teacher):**
    - **`qwen4_q1d_a_privfilter_antifa` (`ckpt10`):** **ALL-TIME QWEN4 `MHSP` RECORD `57.80%` (`289/500`, `inv=0`)** (`+2.40pp > own Text-RAG 55.40%`); `qwen4_q1b_clean_b10` (`ckpt50`: `57.52% = 287/499`, `GC 35/40`, **Suite 1 + DiD `0/600` leaks**) remains the `GenCap`-gated `MHSP` champion.
    - **`qwen4_stage1_text_teacher_v44bal7_v8`, `stage2_mhsp_v2_student_v2` / `v3` / `v4` / `v4_from_base`, `v9a`–`v9c` & Frozen Base Baselines:** **`Qwen4 Frozen Base No-RAG`** scored `5.80%` (`29/500`, `non_abs 1.70%`, `_abs 21/30`, `FA 84.04%`) and **`Frozen Base + Text RAG`** (`0` adapter) scored `56.80%` (`284/500`) with **`30.00%` FA FAIL** and `GC 34/40`. **`v8`** (**sole legitimate Qwen4 Stage-1 Text-RAG-Only Trained baseline**; earlier `v7` is disqualified from active comparisons due to a refusal-UL tokenizer mismatch and retained in historical ledger only) set Qwen4 `L120` records at **`eval-140` (`0.2791 sym / 0.3104 ans / 0.9833 abs`, `GC 37/40`, `Wu 54.40% [non_abs 56.81%, _abs 5/30, FA 1.06%]`)** and `eval-160` (`0.2895 sym / 0.3007 ans / 0.9833 abs`, `GC 36/40`). Stage-2 **`qwen4_stage2_mhsp_v2_student_v2`** (`completed`, `60/60`, parent `v8/140` `56.81% non_abs`, `3.75%` diversified negs, `abstain_brier=0.50`, `tok2m=0.35`, `hard_pos_brier=0.04`) hit **`ckpt40` NEW ALL-TIME `MHSP v2` RECORD `Wu25 = 55.80%` (`279/500`, `inv=0`, `non_abs 56.81%` [= 100% `v8/140` parity & `+1.49pp` > Base+RAG!], `_abs 12/30`, `FA 2.98%`, `GC 35/40`, ALL-TIME `MHSP v2 L120 ans 0.3083` [`0.2918/0.3083/0.9833`])**, `ckpt20` (`Wu25 54.80%`, `non_abs 56.17%`, `FA 2.77%`, `GC 36/40`), `ckpt30` (`Wu25 54.00%`, `FA 1.70%`, `GC 36/40`), `ckpt10` (`Wu25 53.60%`, `FA 1.49%`, `GC 38/40`), `ckpt50` (`Wu25 54.80%`, `non_abs 56.17%`, `FA 3.62%`, `GC 36/40`, `L120 0.2566/0.3000/0.9833`), and **`ckpt60` `Wu25 55.60%` (`278/500`, `inv=0`, `non_abs 56.60% > Base+RAG`, `_abs 12/30`, `FA 2.13%` [`14.1×` lower than Base+RAG!], `abs_prec 54.55%`, `GC 37/40`, `L120 0.2686/0.2962/0.9833`)** (all `6/6` complete); 30-step abstention polish **`qwen4_stage2_mhsp_v2_student_v3`** (`completed`, `8b7e6e33...`, `10%` clean negs off `v2/40`) hit **`3/3` `GenCap PASS` (`36/37/37`) & `3/3` `Wu25 >= 56.00%`**, crowning **PROVISIONAL QWEN4 `MHSP v2` CHAMPION at `ckpt20`: `Wu25 = 57.20%` (`286/500`, `inv=0` — strictly beats Frozen Base+RAG `56.80%` by `+0.40pp` & sole legitimate Stage-1 baseline `v8/140` `54.40%` by `+2.80pp`!, ALL-TIME Qwen4 `non_abs = 57.66%` [`271/470`, `+2.34pp > Base+RAG`], `_abs 15/30 [50.00%]`, `FA 5.32% PASS` [`5.6×` lower than Base+RAG], `GC 37/40 PASS`, `L120 0.2621/0.2909/0.9833`, **`HP500` `MHSP v2` ALL-TIME QWEN4 `F1 = 0.7344 / EM 57.0% / hit 71.8%` > Text RAG `0.7249 / 56.0% / 70.6%` [`FA 0.0%`, `-11.6%` warm decode]**)** alongside **`ckpt30` `Wu25 = 56.60%`** (`283/500`, `non_abs 56.81%`, `_abs 16/30`, `FA 5.32%`, `GC 37/40`, `L120 0.2656/0.3007`) and **`ckpt10` `Wu25 = 56.00%`** (`280/500`, `non_abs 57.23%`, `FA 4.04%`, `GC 36/40`, ALL-TIME Qwen4 `L120 0.2983 / 0.3117 / 0.9833`); paired evidence-discrimination polish **`qwen4_stage2_mhsp_v2_student_v4`** (`completed`, `30/30`, `1a0bd077...`, `3/3 GC PASS: 37/36/36`, `3/3 Wu25 COMPLETE`: `ckpt10 55.60%` [`278/500`, `non_abs 56.38%`, `_abs 13/30`, `FA 2.98%`], `ckpt20/30 54.60%`), direct-from-base **`student_v4_from_base`** (`completed`, `40/40`, `fd1e72c0...`, Gate-2 stopped at `ckpt10/40`), and Stage-1 teachers **`v9c`** (`completed`, `40/40`, **`ckpt25` ALL-TIME QWEN4 STAGE-1 TEXT-RAG RECORD `58.40%` [`292/500`, `inv=0`, ALL-TIME `non_abs 59.36%`, `_abs 13/30`, `FA 3.62%`, `GC 38/40`, `L120 0.3000/0.3144`] + ALL-TIME ZERO-SHOT `MHSP v2` `55.80%` [`FA 1.91%`]**, `ckpt40` Text-RAG `57.20%` [`FA 2.98%`, `_abs 16/30`, `GC 36/40`] + ZS `55.40%`, `ckpt15` ZS **`Wu 55.40%` [`FA 2.13%`] + ALL-TIME Qwen4 `L120 ans 0.3175`**, `ckpt20 GC 36/40`, `ckpt30` ZS ALL-TIME `L120 sym 0.3180`), **`v9a`** (`completed`, `120/120`, `ckpt120` dual-arm `52.20%` RAG / `51.80%` ZS, ALL-TIME `KU 71.79%`, `_abs 80–83%`), and **`v9b`** (`completed`, `160/160`, **`ckpt140` ALL-TIME STAGE-1 ZERO-SHOT `MHSP v2` RECORD `56.60%` [`283/500`, `+1.60pp` > paired Text-RAG `55.00%`!, `GC 38/40`, `0/0/0/0/0` telemetry, `96` FA-recovery Qs]**, `ckpt120` ZS `55.40%` > RAG `55.20%`) feed the 6-student wave (Wave-1 **`C1`** `40/40` `completed` [**`ckpt10` `Wu25 56.80%` (`284/500`, ALL-TIME `MHSP v2 non_abs 58.09%`, `FA 2.77%`, `GC 36/40`, `L120 0.2975/0.3024`)**, `ckpt20 Wu 56.00%`, `ckpt25 Wu 55.20%` (`GC 37/40`, `0/0/0/0/0`)] & **`C2`** `40/40` `completed` [**`ckpt35` NEW ALL-TIME QWEN4 PROVISIONAL CHAMPION `Wu25 58.80%` (`294/500`, `inv=0` — beats EVEN `v9c/25` Text-RAG `58.40%` & Base+RAG `56.80%`!, ALL-TIME `MHSP v2 non_abs 59.36%`, `_abs 15/30`, `FA 3.62%`, `temp 51.88%`, `ms 42.11%`, `pref 40.00%`, `GC 36/40`, `L120 0.2754/0.2977` `0/0/0`)**, `ckpt40 Wu25 57.20%` (`non_abs 58.30%`), `ckpt20 Wu25 57.00%` (`FA 2.34%`, `GC 37/40`), `ckpt25 Wu25 56.40%` (`GC 37/40`, ALL-TIME `L120 ans 0.3183` / `sym 0.3004`)] off `v9c/ckpt-25`; Wave-2 **`A1`** (`40/40` `completed`, `ckpt20/40 GC 37/40`) & **`A2`** (`40/40` `completed`, `ckpt20 GC 37/40`) + Wave-3 **`B1`** (`ckpt10/20 GC 36/40`) & **`B2`** training live). Prior highlights: `v4` **ALL-TIME QWEN4 `HP500 F1 = 0.6995` (`EM 52.60%`)**; `v5` **ALL-TIME QWEN4 `GenCap = 39/40`**.
  - **Cascade 3-30B-A3B (`CHSP K8V4/L5K4V8` & Stage-1 Text Teacher):**
    - **`cascade3_stage1_text_teacher_v44bal5_v5` (`4/4` complete):** **ALL-TIME CASCADE 3 WU 2025 RECORD — `ckpt180 = 49.80%` (`249/500`, `inv=0`)** (`_abs 15/30`, `FA 5.11%`, `GC 36/40`).
    - **`cascade3_stage1_text_teacher_v44bal6_v6` (`completed`):** **`ckpt135` ALL-TIME C3 `GenCap = 39/40` & `L120 sym = 0.3301/0.2725`** (`git 0.5383/0.5612`); `ckpt225 L120 0.3256/0.2766 (unclosed=0/2)` + `Wu25 44.80%`; `ckpt90 Wu25 46.00% (FA 1.70%, GC 37/40)`.
    - **`cascade3_stage1_text_teacher_v44bal7_v9` / `v10` / `v11` / `stage2_chsp_student_v1` (`completed`) & Frozen Base Baselines:** **`Cascade 3 Frozen Base No-RAG`** scored `5.60%` (`non_abs 1.28%`, `FA 83.62%`) and **`Frozen Base + Text RAG`** scored `34.60%` (`FA 51.06% FAIL`, `GC 35/40`). **`v9`** (`completed`, `5/5 GC: 36/38/37/37/37`) hit **`ckpt225 (final)` `Wu25 48.60%` (`243/500`, `inv=0`, ALL-TIME C3 `non_abs 50.43%`, `FA 2.34% PASS`, `L120 0.3102/0.2719`) AND LOCKED Cascade 3 Champion `CHSP` (`chsp_k8v4_l5k4v8`) `Wu25 48.80%` (`244/500`, `inv=0`, `non_abs 49.79%`, `_abs 10/30`, `FA 2.98% PASS`, `par=0`, `L120 0.3243/0.2908/0.9750`, `HotpotQA-500 CHSP 66.80% cg > RAG 65.80% [F1 0.4374, EM 29.0%, FA 0.20%]` — beats ALL 3 Cascade 3 baselines!)**, **`ckpt135` ALL-TIME C3 `L120 sym_f1 = 0.3400 / 0.2800` + `Wu25 48.00% (FA 1.28% PASS)`**, and **`ckpt180` ALL-TIME C3 `L120 ans_f1 = 0.3298 / 0.2894` + `Wu25 48.00% (FA 1.70% PASS)`**. **`v10`** (`completed`, `4/4 GC >= 37/40 PASS`, `unclosed_f=0`) hit `ckpt135 GC 39/40 + Wu 46.60% (FA 1.91%)`, `ckpt180 Wu 44.40%`, and `final (225) L120 0.3362/0.2795 + Wu 43.20% (FA 1.49%)`. **`v11`** (`completed`, `225/225`, `5/5` ckpts triple-verified, diversified `72/3600` negs) hit `ckpt45 GC 36/40 + L120 0.1860/0.2188 + Wu 45.40% (_abs 17/30)`, `ckpt90 GC 37/40 + L120 0.2718/0.2489 + Wu 43.40% (_abs 19/30)`, and `ckpt135 GC 37/40 + L120 0.2768/0.2551 + Wu 44.40% (FA 21.70%)`. **`cascade3_stage2_chsp_student_v1`** (parent `v9/adapter_final`, `chsp_k8v4_l5k4v8`, `vjp_terms=2`, `priv_kl=0.35` refusal-filtered) completed `60/60` (`6/6` ckpts triple-verified; **`ckpt30 GC 38/40 PASS`** [`10/10` coding/cs/math], `ckpt10 GC 36/40 PASS`, 3-GPU `CHSP` eval sweep live). **`c2a_w21_antifa_v2 ckpt90 = 47.20% (GC 38/40)`** remains the historical `CHSP v2` baseline.

---

## Architecture

- **`ledger/<model>/*.jsonl`** — Canonical, git-diffable per-model JSONL ledgers (`ledger/{bolt,qwen4,cascade3}/{runs,checkpoints,failure_traces,retired_hypotheses}.jsonl`) plus exported `leaderboard.{md,csv,jsonl}` validated by a fail-closed open-repository hygiene checker (no host IPs, no local machine paths, no tokens, failure snippets `<= 240` chars).
- **`db/<model>/`** — Isolated live embedded MongrelDB storage per model family (`db/{bolt,qwen4,cascade3}/`) materialized deterministically from `ledger/<model>/*.jsonl` via `trial-db rebuild` or `trial-db sync` (flushed into immutable `.sr` sorted runs with WAL durability). Pass `--model bolt|qwen4|cascade3` or `--db db/<model>` to target a specific partition, or omit `--model` on `rebuild`/`sync`/`stats`/`export` to operate across all 3 partitions.
- **Secondary Indexes (MongrelDB native):**
  - **Bitmap indexes (`USING bitmap`):** `runs.model_family`, `runs.license_tier`, `runs.stage`, `runs.parent_run_id`, `checkpoints.run_id`, `failure_traces.run_id`, `failure_traces.failure_mode`, `retired_hypotheses.model_family`.
  - **FM-indexes (`USING fm`):** `runs.notes`, `failure_traces.pred_snippet`, `failure_traces.root_cause`, `retired_hypotheses.reason`.

### License Tier Separation (`commercial_clean` vs `research_only`)

Every run carries an explicit `license_tier`:
- **`commercial_clean`**: 100% commercially shippable training lineage (first-party/MIT/Apache-2.0/synthetic commercial-clean packs, zero `CC-BY-SA-4.0` or non-commercial third-party datasets).
- **`research_only`**: Quarantined historical ablations (e.g., Batch 8 Goldilocks & Pareto Crown sweeps) that included a `CC-BY-SA-4.0` third-party dataset. Useful for causal diagnosis and never promoted to commercial releases. Use `--commercial-only` on `trial-db pareto` or `WHERE license_tier = 'commercial_clean'` in SQL.

---

## Quickstart & Runnable Examples

Requires **Rust `>= 1.95`** (pulls published `mongreldb-core` and `mongreldb-query` `0.70.4` directly from crates.io — builds standalone with no sibling repositories required).

### 1. Build, Rebuild All 3 Per-Model MongrelDB Databases, & Export Leaderboards

```bash
cargo build --release
./target/release/trial-db rebuild            # rebuilds db/bolt/, db/qwen4/, db/cascade3/
./target/release/trial-db export             # writes ledger/{bolt,qwen4,cascade3}/leaderboard.{md,csv,jsonl}
./target/release/trial-db stats              # per-model table, .sr, WAL, and index inventory

# Target a single model family via `--model` or `--db`
./target/release/trial-db --model bolt stats
./target/release/trial-db --db db/qwen4 sql "SELECT run_id, status FROM runs ORDER BY created_at DESC"
./target/release/trial-db --model cascade3 pareto --commercial-only
```

> **Fail-closed auto-sync:** Read and guard commands (`check`, `effects`, `pareto`, `panel-export`, `sql`, `stats`) verify `db/.ledger_sync_sha256` against `ledger/*.jsonl` and automatically sync whenever `db/` is missing or stale, so a fresh clone can never fail open on an empty database.

### 2. Mandatory Pre-Launch Dedup, Micro-Sweep & Retired-Hypothesis Guard (`check`)

Fails closed (exit code `2`) if a proposed run matches an existing `config_hash`, sits within normalized knob distance `<= 0.25` of a prior run (blocking wasteful micro-sweeps), or violates any active rule in `retired_hypotheses`:

```bash
# Blocked: violates HYP-001 (CC-BY-SA third-party dataset under commercial_clean), HYP-002 (syn_tms), HYP-003 (priv_kl=6.0), HYP-004 (unscoped direct_eos)
./target/release/trial-db check --model bolt_e4b --knobs-json '{
  "stage": "stage1",
  "parent_run_id": "bolt_b6_vm6_parent",
  "license_tier": "commercial_clean",
  "priv_kl": 6.0,
  "direct_eos": 0.25,
  "dataset_mix": "v4_sft+syn_tms+cc_by_sa_dataset"
}'

# Cleared: genuinely novel, commercial-clean Batch 10 candidate
./target/release/trial-db check --model bolt_e4b --knobs-json '{
  "stage": "stage1",
  "parent_run_id": "bolt_b6_vm6_parent",
  "license_tier": "commercial_clean",
  "lora_scope": "global_only",
  "lora_r": 64,
  "freeze_mlp_lora": true,
  "merge_init": true,
  "oscar": false,
  "lr": 2.5e-5,
  "steps": 20,
  "direct_eos": 0.15,
  "onset_ce": 0.35,
  "long_ans_anti_eos_w": 0.25,
  "long_ans_anti_eos_min_w": 9,
  "multihop_w": 0.25,
  "gate_kl_w": 2.0,
  "gate_kl_evid_only": true,
  "brier_w": 0.05,
  "tok2m_w": 0.40,
  "priv_kl": 0.50,
  "same_rag_kl": 0.35,
  "abs_cap": 0.04,
  "dataset_mix": "b10_commercial_clean_dated_2session_arith+pos_mix",
  "extra_flags": {
    "concise_losses_prose_only": true,
    "multihop_v2_body_only": true,
    "brier_ins_w": 8.0
  }
}'
```

### 3. Causal `parent -> child` Knob Effects (`effects`)

```bash
./target/release/trial-db effects --model bolt_e4b
./target/release/trial-db effects --model bolt_e4b --knob onset_ce
```

### 4. Live Pareto Frontier vs `W20_CleanTextRAG_FromBase` (`pareto`)

```bash
# Strictly commercial-clean Pareto frontier
./target/release/trial-db pareto --model bolt_e4b --commercial-only

# Full empirical frontier (including quarantined research_only ablations)
./target/release/trial-db pareto --model bolt_e4b
./target/release/trial-db pareto --model cascade3_30b --include-ungated
```

### 5. Quantitative Review Panel Brief (`panel-export`)

```bash
./target/release/trial-db panel-export --model bolt_e4b --format markdown
./target/release/trial-db panel-export --model bolt_e4b --format json
```

### 6. Direct MongrelDB DataFusion SQL (`sql`)

`trial-db sql` is **read-only by default** (`SELECT`, `WITH`, `EXPLAIN`, `SHOW`, `DESCRIBE`, `VALUES`) so ad-hoc queries cannot desynchronize `db/` from `ledger/*.jsonl`; pass `--allow-write` explicitly if you intentionally want to run mutating SQL against a scratch `db/`.

```bash
# Bitmap-indexed filter + checkpoint join
./target/release/trial-db sql "
  SELECT r.run_id, r.license_tier, c.ckpt_id, c.l120_sym, c.hp100_f1, c.wu25_overall
  FROM runs r
  JOIN checkpoints c ON c.run_id = r.run_id
  WHERE r.model_family = 'bolt_e4b' AND r.license_tier = 'commercial_clean'
  ORDER BY c.wu25_overall DESC NULLS LAST
"

# FM-indexed substring search across diagnostic failure traces
./target/release/trial-db sql "
  SELECT trace_id, run_id, failure_mode, pred_snippet
  FROM failure_traces
  WHERE pred_snippet LIKE '%[mem:%'
  ORDER BY failure_mode, trace_id
"

# Failure mode aggregation
./target/release/trial-db sql "
  SELECT failure_mode, COUNT(*) AS n
  FROM failure_traces
  GROUP BY failure_mode
  ORDER BY n DESC
"

# Live training telemetry anomalies (negative multihop i_ab or 1:17 Brier imbalance)
./target/release/trial-db sql "
  SELECT run_id, ckpt_id, multihop_applied, multihop_i_ab, brier_ins, brier_hp
  FROM checkpoints
  WHERE multihop_i_ab < 0 OR (brier_ins IS NOT NULL AND brier_hp > 10 * brier_ins)
"
```

### 7. Ingesting New Runs, Summaries, Evals, or Snapshots (`ingest`)

```bash
./target/release/trial-db ingest --run-json run.json
./target/release/trial-db ingest --train-summary train_summary.json --run-id my_run --step 20
./target/release/trial-db ingest --eval-json eval_l120.json --run-id my_run --step 20
./target/release/trial-db ingest --nebius-snapshot imports/nebius_snapshot.json
```

---

## Lessons for New Model Families

Empirical cross-architecture laws distilled directly from our MongrelDB trial ledger when porting **MongrelKV** to new model families:

| Dimension | Gemma 4 / Bolt E4B (`MKKV`) | Qwen 4 35B-A3B (`MHSP`) | Cascade 3 30B-A3B / NemotronH (`CHSP`) |
|---|---|---|---|
| **Hybrid / Sparse Topology** | `42L`: `28` SWA + `4` sparse global KV donor layers `[5,11,17,23]` (`L23` shared by `[23,29,35,41]`) | `40L`: `30` GDN linear-attention + `10` QSA global attention `[3,7,...,39]` + Layer-1 PLE (`ple_layer_ids=[2]` 1-indexed config!) | `52L`: `23` Mamba-2 SSM + `6` pure-NoPE global attention `[5,12,19,26,33,42]` + `23` MoE |
| **RoPE Geometry** | Split-half proportional partial RoPE (`head_dim=512`, `rope_dim=128`) | Contiguous prefix partial RoPE (`head_dim=256`, `rope_dim=64`, dense->sparse QSA jump at `n_pos > 2051`) | Pure NoPE (`rope_dim=0`, `partial_rotary_factor=0.0`) |
| **KV Quantization Sensitivity (`K` vs `V`)** | **Value-dominated (`V > K`)** due to `K-norm`; QAT-matched `l23q8_restq4` recovers `99.7%` of BF16 (never swap unmatched K/V onto QAT!) | **Value-dominated (`V > K`)** across `10/10` QSA layers, peaking at penultimate `L35` (`k4v8_l35q8` beats own RAG on S62) | **Key-dominated (`K >> V`)** on `5/6` Attn layers (no `K-norm`: `L12 11.6×`, `L19 10.4×`, `L42 4.5×`, `L33 4.1×`), flipping `V > K` on `L5` (`chsp_k8v4_l5k4v8`) |
| **OSCAR Weight Folding (`R_V` / `S`)** | **GO for pure orthogonal `R_V` ONLY** across all 4 `L23` consumers (`min_cos=0.99965`, `-19%..-29%` `V_Q4` MSE; NO `S` across `RMSNorm`) | **NO-GO for folded `R_V`** (per-channel `sigmoid(gate)` breaks commutation, `cos=0.9304`); use offline `MHSP v2` `INT8_g32` (`3.22×` disk compression) | **GO for pure orthogonal `R_V`** (full `S+R_V` cuts `V_Q4` MSE up to `-50.3%` on `L19`, but `S` BF16 rounding perturbs MoE routing); `CHSP v2` `3.42×` disk compression |
| **Recurrent State Precision & Composition** | Pure KV pages compose independently via RoPE rebasing; SWA stays unpolluted | Keep GDN/PLE FP32 in compute (`INT8_g32` disk-only); ordered-prefix capture + `S_main_pre` bookmarking (`2×2` causal proof `p < 0.05` on BOTH channels) | Keep Mamba-2 SSM/conv FP32 in compute (`INT8_g32` disk-only); ordered-prefix capture (`2×2` causal proof confirms BOTH Mamba-2 & Attn required) |
| **Training VJP & LoRA Scope Traps** | Protect `L23` (`l23_kv_lr_scale=0.25`); use `--global-only-lora` or `--freeze-mlp-lora` to lock `gencap 36/40`; keep `priv_kl <= 1.5`, `gate_kl_evid_only=true`, `long_ans_anti_eos_min_w <= 9` | Offload `41 GB` `layers.1.ple.ple_embedding` to CPU; use cache-safe `layer.mlp`-only GC (`transformers 5.27` layer GC nulls cache!); skip `lm_head` on Pass 0/2; compare BF16 parity vs `M`-matched `DynamicCache` | PEFT blocks Mamba `out_proj`/`conv1d`; target `6` Attn `r=8` + `23` Mamba-2 `in_proj` `r=4` (`58/58` VJP) + checkpoint `mamba2_chunk_scan` (`-74.3%` VRAM) |
| **Dominant Failure Modes & Locked / Active Path** | **Retired (`HYP-022..037`):** Stacked onset losses (`HYP-022`), uncapped `cf_mix >= 0.05` (`HYP-023`), `b11_extra_1x` (`HYP-024`), zero-shot KV swap (`HYP-025`), unfiltered `cf_ul` (`HYP-026`), fresh-AdamW `b5` (`HYP-027`), linear `b5+W20` merge (`HYP-028`), no-op shared-readout flag (`HYP-029`), `W20` `216/500` ceiling (`HYP-030`), and 5L `fa_plus_22` (`HYP-037`). **LOCKED Champion:** `s2_v8_180_s2v6cf/ckpt-80` (`r=32`, 4L `fa_5_11_17_23`, `l23q8_restq4`) — **`Wu 49.80%` (`non_abs 50.43%`, `FA 4.26%`, `GC 36/40`, `OOD 50/50`, `S1 13/13 0/400 leaks`, `HP500 Q4 64.4% > BF16 64.0%`)**, exported to `Q4_K_M tripi2d` GGUF (`3a434a26...`) and live-verified on Zhouyi V3 NPU (`16/16` recall, `24.68 tok/s`, `62.8×` TTFT) + `llama.cpp` bit-exact (`215.2×` TTFT). | **Retired / Fixed:** Unfiltered `t_priv_logits` refusal leak (`HYP-031`), refusal-UL tokenizer mismatch (`v7` disqualified from active comparisons), and Frozen Base `30.00%` FA prior. **Active Champion Path:** Sole legitimate Stage-1 baseline `v8/140` (`54.40%`, `non_abs 56.81%`, `FA 1.06%`, `GC 37/40`) -> **PROVISIONAL CHAMPION `student_v3/ckpt-20` `57.20%`** (`286/500`, strictly beats Base+RAG `56.80%`!, ALL-TIME `non_abs 57.66%`, `_abs 15/30`, `FA 5.32%`, `GC 37/40`, **`HP500` `MHSP v2 F1 0.7344 / EM 57.0% / hit 71.8%` > Text RAG on all 3**) + `v3/30 56.60%` + `v3/10 56.00%` (`L120 0.2983/0.3117`) + `student_v4` (`3/3 GC PASS`) + `v9a/v9b/v9c` (`v9c/15` ZS `Wu 55.40%` / `L120 ans 0.3175`, `v9c/25 GC 38/40`) -> 6-student wave targeting `>= 287/500`. | **Retired / Fixed:** `C1C`/`C1D` `42.55%` dialogue refusal prior, `v10`/`v11` unfenced/over-abstain drift. **LOCKED Champion:** `cascade3_stage1_text_teacher_v44bal7_v9 / adapter_final` (`ckpt-225`) zero-shot **`CHSP` (`chsp_k8v4_l5k4v8`) `Wu 48.80%` (`244/500`, `inv=0`, `non_abs 49.79%`, `FA 2.98%`, `GC 37/40`, `L120 0.3243/0.2908/0.9750`, `HP500 CHSP 66.8% > RAG 65.8%`)** — beats Frozen Base No-RAG (`5.60%`), Frozen Base+RAG (`34.60%`), and own Stage-1 Text-RAG (`48.60%`). |

---

## License & Evidence Scope

- **Code (`src/`, `tests/`, `Cargo.toml`):** Dual-licensed under [LICENSE-MIT](LICENSE-MIT) or [LICENSE-APACHE](LICENSE-APACHE) at your option.
- **Empirical Registry Metadata (`ledger/*.jsonl`, `README.md` tables):** Licensed under **CC-BY-4.0**. No raw third-party benchmark splits or verbatim dataset dumps are included; diagnostic `failure_traces.jsonl` snippets are capped at `<= 240` characters for error analysis.
- **Commercial Lineage Boundary:** Runs tagged `research_only` record historical ablations that used a `CC-BY-SA-4.0` third-party dataset and are quarantined from `commercial_clean` lineage via transitive `HYP-001` enforcement in `trial-db check` and `trial-db sync`.
