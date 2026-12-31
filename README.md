# Mindfall™ Experiments (`trial-db`)

[![Code License: Apache-2.0](https://img.shields.io/badge/code-Apache--2.0-blue.svg)](LICENSE-APACHE)
[![Data & Ledgers: CC BY 4.0](https://img.shields.io/badge/data%20%26%20ledgers-CC%20BY%204.0-green.svg)](LICENSE-CC-BY-4.0)
[![MongrelDB](https://img.shields.io/badge/MongrelDB-0.71.1-orange.svg)](https://github.com/visorcraft/mongreldb)

An open empirical experiment registry for [**Mindfall™ `v1.0.0`**](https://github.com/visorcraft/mindfall) and [**MongrelKV™ `v1.0.0`**](https://github.com/visorcraft/MongrelKV) (including `MHSP` and `CHSP` deployed on [**TriPi™ `v3.0.0`**](https://github.com/visorcraft/tripi)) training runs, checkpoint metrics, training telemetry, diagnostic failure traces, causal `parent -> child` knob deltas, and retired hypotheses — powered by an embedded [**MongrelDB™ `0.71.1`**](https://github.com/visorcraft/mongreldb) database (`mongreldb-core` + `mongreldb-query` DataFusion SQL, WAL, Bε-tree memtable, `.sr` sorted runs, MVCC, Bitmap indexes, and FM-indexes).

> **Zero SQLite. Zero DuckDB.** Every query, causal effect table, Pareto frontier, failure cluster, and pre-launch guard runs directly against embedded MongrelDB via DataFusion SQL.

## Paper Reproduction Kits (`visorcraft/visorcraft-papers`)

The self-contained paper reproduction harnesses, frozen benchmark result tables, per-question trace archives, and [`paper-artifacts-v1`](https://github.com/visorcraft/visorcraft-papers/releases/tag/paper-artifacts-v1) release assets live in the dedicated [**`visorcraft/visorcraft-papers`**](https://github.com/visorcraft/visorcraft-papers) repository:

- **MongrelKV™ / Mindfall™ Paper (`MongrelKV_paper/`):** Dual `MIT OR Apache-2.0` evaluation & aggregation scripts (`T/F/G/Q/FQ`, Frozen Base, `microsoft/phi-4` second judge, matched-abstention), `per_question/` 500-row trace archives (`CC BY 4.0`), and `./download_adapters.sh` (`14` archives in `paper-artifacts-v1`: `11` Bolt E4B + `1` Cascade 3 LoRA adapters under `OpenMDW-1.1`, plus `1` Qwen4-35B-A3B LoRA adapter + `1` `mindfall_p2_retriever` under `Apache-2.0`) — [`visorcraft/visorcraft-papers/MongrelKV_paper`](https://github.com/visorcraft/visorcraft-papers/tree/master/MongrelKV_paper)
- **MongrelDB™ Retrieval Contracts Paper (`MongrelDB_paper/`):** Dual `MIT OR Apache-2.0` benchmark harness, Rust adapter crates, BEIR/HotpotQA verification scripts, pinned MongrelDB commit references (`13d0082`, `8abf489`, `3793d4c`, `f448035`), and `./download_results.sh` (`mongreldb_paper_results_v1.tar.gz` in `paper-artifacts-v1`, `CC BY 4.0`) — [`visorcraft/visorcraft-papers/MongrelDB_paper`](https://github.com/visorcraft/visorcraft-papers/tree/master/MongrelDB_paper)

## Reusable Recipes (Per-Model)

All model families follow the standardized two-stage **Stage-1 Plain-Text Teacher → Forensic Audit → Versioned Recipe → Matched Stage-2 Compressed-State Student → Full Certification** workflow documented in [Standard Champion Training Process Flow](recipes/README.md#standard-champion-training-process-flow).

See the [recipe index](recipes/README.md) and per-model recipe directories (82 permanent recipes total: 40 Bolt, 26 Qwen4, 16 Cascade 3; see also [Bolt & Qwen4 Champion Forensics](recipes/champion_forensics.md)):
- **Nemotron-3.5-Bolt-E4B (`recipes/bolt/` — `40` recipes):**
  - [Frozen Base No-RAG (`mem_off`, `0` adapter — `Wu 4.20%`, `non_abs 0.64%`, `FA 39.15%`)](recipes/bolt/eval_frozen_base_no_rag.md) ([JSON](recipes/bolt/eval_frozen_base_no_rag.json))
  - [Frozen Base + Text RAG (`Wu 44.80%` clean `s01..sN`, `FA 30.43%`, `GC 34/40`, `HP500 0.1616 / 78.4%`)](recipes/bolt/eval_frozen_base_text_rag.md) ([JSON](recipes/bolt/eval_frozen_base_text_rag.json))
  - [`W20_CleanTextRAG_FromBase` reference baseline (`Wu 44.00%` clean `s01..sN`, `FA 1.28%`, `GC 36/40`, `HP500 0.3551 / 66.6%`)](recipes/bolt/w20_clean_text_rag_from_base.md) ([JSON](recipes/bolt/w20_clean_text_rag_from_base.json))
  - [Stage-1 `r=64` plain-text RAG teacher (`v44_balanced_v3`)](recipes/bolt/stage1_r64_text_teacher_v44bal3.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal3.json))
  - [Stage-1 `r=64` plain-text RAG teacher v2 (`v44_balanced_v3`, 8-chunk distractor padding + `abs_cap=0.015`)](recipes/bolt/stage1_r64_text_teacher_v44bal3_v2.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal3_v2.json))
  - [Stage-1 `r=64` plain-text RAG teacher v3 (`v44_balanced_v4` + `ood288`, 8-chunk distractor padding + `abs_cap=0.015`)](recipes/bolt/stage1_r64_text_teacher_v44bal4_v3.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal4_v3.json))
  - [Stage-1 `r=64` plain-text RAG teacher v4 (`v44_balanced_v4`, superseded by v5)](recipes/bolt/stage1_r64_text_teacher_v44bal4_v4.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal4_v4.json))
  - [Stage-1 `r=64` plain-text RAG teacher v5 (`v44_balanced_v5`, `1,200` verbatim fenced blocks)](recipes/bolt/stage1_r64_text_teacher_v44bal4_v5.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal4_v5.json))
  - [Stage-1 `r=64` plain-text RAG teacher v6 (`v44_balanced_v6`, `1,300` raw unfenced blocks)](recipes/bolt/stage1_r64_text_teacher_v44bal6_v6.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal6_v6.json))
  - [Stage-1 `r=32` plain-text RAG teacher v8 (`100% v44_balanced_v7` clean control — **#1 Bolt `ckpt180` clean `s01..sN` `T 56.20% / F 56.60% / FQ 55.60%`, `L120 0.3342/0.3304`, `HP500 0.5719`**)](recipes/bolt/stage1_r32_text_teacher_v44bal7_v8.md) ([JSON](recipes/bolt/stage1_r32_text_teacher_v44bal7_v8.json))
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
  - [Stage-2 student v6 from GenCap-36/40 `ckpt90` (`263/500`, `clean_kl=0.40`, `3×` conflict, `1,262` natural-question fenced code excerpts, `100` steps `save=20` — historical `r=64` pre-anon `50.00%`)](recipes/bolt/stage2_student_from_r64_v44bal4_v6.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal4_v6.json) · [v5 Audit](recipes/bolt/s2v5_forensics.md))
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
  - [Frozen Base + Text RAG (`Wu 35.80%` clean `s01..sN`, `phi-4 45.80%`, `FA 50.00%`, `GC 35/40`)](recipes/cascade3/eval_frozen_base_text_rag.md) ([JSON](recipes/cascade3/eval_frozen_base_text_rag.json))
  - [Stage-1 `v9 / adapter_final` Zero-Shot `CHSP` (`chsp_k8v4_l5k4v8` — clean `s01..sN` `Wu 48.00%`, `phi-4 57.60%`, `FA 2.55%`, `L120 0.3243/0.2908`)](recipes/cascade3/eval_v9_final_chsp_zeroshot.md) ([JSON](recipes/cascade3/eval_v9_final_chsp_zeroshot.json))
  - [Stage-1 plain-text RAG teacher v1 (`v44_balanced_v4`, fresh from base, 17 refusal prefixes, `abs_cap=0.015`)](recipes/cascade3/stage1_text_teacher_v44bal4.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal4.json))
  - [Stage-1 plain-text RAG teacher v2 (`v44_balanced_v4`, `r=32/16`, `3e-5/1.2e-5`, `180` steps, 23 capped-frequency prefixes)](recipes/cascade3/stage1_text_teacher_v44bal4_v2.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal4_v2.json) · [v1 Audit](recipes/cascade3/cascade3_s1_v1_forensics.md))
  - [Stage-1 plain-text RAG teacher v3 (`v44_balanced_v4`, trailing citations + bare-EOS UL + calibrated `prefix_ul` + `447` fenced code excerpts)](recipes/cascade3/stage1_text_teacher_v44bal4_v3.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal4_v3.json) · [v2 Audit](recipes/cascade3/cascade3_s1_v2_forensics.md))
  - [Stage-1 plain-text RAG teacher v4 (`v44_balanced_v4`, preempted at `ckpt45` to pivot to v5)](recipes/cascade3/stage1_text_teacher_v44bal4_v4.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal4_v4.json))
  - [Stage-1 plain-text RAG teacher v5 (`v44_balanced_v5`, `attn r=64/128`, `mamba r=16/32`, `576` unique code blocks — historical pre-anon Wu `49.80%`)](recipes/cascade3/stage1_text_teacher_v44bal5_v5.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal5_v5.json))
  - [Stage-1 plain-text RAG teacher v6 (`v44_balanced_v6`, `225` steps, `1,300` raw blocks — **#1 C3 Locked-120 `0.3301/0.2725` & GenCap `39/40`**)](recipes/cascade3/stage1_text_teacher_v44bal6_v6.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal6_v6.json))
  - [Stage-1 plain-text RAG teacher v8 (`100%` native `v44_balanced_v7` clean control, `2.78%` abstentions)](recipes/cascade3/stage1_text_teacher_v44bal7_v8.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal7_v8.json))
  - [Stage-1 plain-text RAG teacher v9 (Codex causal-diff fix: `365` W21 + `250` fenced code + `21` conflict-v3, `attn_lr=3e-5`, `mamba_lr=1.2e-5`, `abs_cap=0.02`)](recipes/cascade3/stage1_text_teacher_v44bal7_v9.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal7_v9.json))
  - [Stage-1 plain-text RAG teacher v10 (raw verbatim code `0` fences + `72/3600` [`2.00%`] neg twins + `prefix_ul 0.15/0.30` + `200` indirect-evidence + `gold_rank0=0.50`)](recipes/cascade3/stage1_text_teacher_v44bal7_v10.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal7_v10.json))
  - [Stage-1 plain-text RAG teacher v11 (`96GB` Blackwell GPU: raw verbatim code `0` fences + diversified `72/3600` negs [`40` twins + `16` temp + `16` agg] + restored `step2_ss`/W21 + `gold_rank0=0.80`)](recipes/cascade3/stage1_text_teacher_v44bal7_v11.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal7_v11.json))
  - [`C2A` `CHSP v2` anti-FA v2 provenance (`ckpt90` `47.20%`)](recipes/cascade3/c2a_w21_antifa_v2.md) ([JSON](recipes/cascade3/c2a_w21_antifa_v2.json))
  - [`C2B` `CHSP v2` on `v44_balanced_v4 + multidoc_conflict_sft_v2`](recipes/cascade3/c2b_v44bal4.md) ([JSON](recipes/cascade3/c2b_v44bal4.json))
  - [Stage-2 `CHSP` Student v1 (parameterized `--init-adapter`, `chsp_k8v4_l5k4v8`, `HYP-014` Brier + `priv_kl=0.35`, `60` steps, 96GB G4)](recipes/cascade3/stage2_chsp_student_v1.md) ([JSON](recipes/cascade3/stage2_chsp_student_v1.json))
- **Qwen4-35B-A3B (`recipes/qwen4/` — `26` recipes):**
  - [Frozen Base No-RAG (`mem_off`, `0` adapter — `Wu 5.80%`, `non_abs 1.70%`, `FA 84.04%`)](recipes/qwen4/eval_frozen_base_no_rag.md) ([JSON](recipes/qwen4/eval_frozen_base_no_rag.json))
  - [Frozen Base + Text RAG (`Wu 56.80%` clean `s01..sN`, `phi-4 66.20%`, `FA 29.15%`, `GC 34/40`)](recipes/qwen4/eval_frozen_base_text_rag.md) ([JSON](recipes/qwen4/eval_frozen_base_text_rag.json))
  - [Stage-1 `v7 / ckpt-140` Zero-Shot `MHSP v2` *(historical — parent `v7` disqualified from active comparisons due to refusal-UL tokenizer mismatch)*](recipes/qwen4/eval_v7_140_mhsp_v2_zeroshot.md) ([JSON](recipes/qwen4/eval_v7_140_mhsp_v2_zeroshot.json))
  - [Stage-1 plain-text RAG teacher v1 (`v44_balanced_v4`, fresh from base, 8 frequency-weighted refusal suffixes, `abs_cap=0.015`)](recipes/qwen4/stage1_text_teacher_v44bal4.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal4.json) · [FA Audit](recipes/qwen4/qwen4_fa_forensics.md))
  - [Stage-1 plain-text RAG teacher v2 (`v44_balanced_v4`, `50` steps, trailing citations + bare-EOS UL + per-token suffix UL + `96`-tok plain anchor)](recipes/qwen4/stage1_text_teacher_v44bal4_v2.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal4_v2.json) · [v1 Audit](recipes/qwen4/qwen4_s1_v1_forensics.md))
  - [Stage-1 plain-text RAG teacher v3 (`v44_balanced_v4`, `QSA r=32/64`, `lr=4e-5`, `120` steps, `2×` per-token suffix UL `0.80` — **FA crushed 4× to `7.02%`, GC `38/40`, L120 `0.2816/0.2860`**)](recipes/qwen4/stage1_text_teacher_v44bal4_v3.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal4_v3.json))
  - [Stage-1 plain-text RAG teacher v4 (`v44_balanced_v5`, `QSA r=64/128`, `bare_eos_prob=1.0`, `15` prefixes — **FA `5.53%`, non_abs `56.60%`, HP500 `0.6995`**)](recipes/qwen4/stage1_text_teacher_v44bal5_v4.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal5_v4.json))
  - [Stage-1 plain-text RAG teacher v5 (`v44_balanced_v6`, `QSA r=64/128`, `lr=2e-5`, `save=20`, `1,300` raw blocks — **#1 Qwen4 GenCap `39/40`**)](recipes/qwen4/stage1_text_teacher_v44bal6_v5.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal6_v5.json))
  - [Stage-1 plain-text RAG teacher v7 *(historical — disqualified from active comparisons due to refusal-UL tokenizer mismatch)*](recipes/qwen4/stage1_text_teacher_v44bal7_v7.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal7_v7.json))
  - [Stage-1 plain-text RAG teacher v8 (Row-5 GGUF Stage-1 baseline alongside `v9c/25`: clean `s01..sN` `eval-140 Wu 55.60%`, `phi-4 64.20%`, `non_abs 58.30%`, `FA 0.64%`, `GC 37/40`, `L120 0.2791/0.3104`)](recipes/qwen4/stage1_text_teacher_v44bal7_v8.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal7_v8.json))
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
| **Qwen4-35B-A3B** (`qwen4_35b`) | `db/qwen4/` | `ledger/qwen4/` | [Markdown](ledger/qwen4/leaderboard.md) · [CSV](ledger/qwen4/leaderboard.csv) · [JSONL](ledger/qwen4/leaderboard.jsonl) | `33` runs (`0` running), `151` ckpts, `4` traces, `8` guards |
| **Cascade 3-30B-A3B** (`cascade3_30b`) | `db/cascade3/` | `ledger/cascade3/` | [Markdown](ledger/cascade3/leaderboard.md) · [CSV](ledger/cascade3/leaderboard.csv) · [JSONL](ledger/cascade3/leaderboard.jsonl) | `20` runs (`0` running), `57` ckpts, `17` traces, `8` guards |

## End-Game Champion Matrix (Clean Anonymized `s01..sN` LongMemEval-S)

> **Session-ID Anonymization (`eval_longmemeval_s.py` SHA `82f171b4...`):** All headline LongMemEval-S scores below come from clean anonymized (`s01, s02, ...`, `anonymize_session_ids=True`, `0` leaks, `0` invalid verdicts) reruns across all 3 families. Earlier non-rerun historical ablations in `Current Registry Snapshot` and `db/` are tagged `wu25_protocol="pre_anonymization_archive"`.

| Model Family | Frozen Base No-RAG (`mem_off`) | Frozen Base + Text RAG (`s01..sN`) | Stage-1 Text-RAG Trained (`s01..sN`) | Compressed-State Champion (`LME-500`, `s01..sN`) | Champion `HP500` / `LoCoMo` & Deployment |
|---|---|---|---|---|---|
| **Bolt E4B** (`MongrelKV Q4`) | **`4.20%`** (`non_abs 0.64%`, `FA 39.2%`) ([Recipe](recipes/bolt/eval_frozen_base_no_rag.md)) | **`44.80%`** (`224/500`, `FA 30.43%`, `F 44.6% / G 40.4% / Q 40.8%`, `GC 34`) ([Recipe](recipes/bolt/eval_frozen_base_text_rag.md)) | `v8/180` **`T 56.20%`** (`F 56.6% / FQ 55.6% / G 47.6% / Q 47.2%`; `phi-4` `T 63.4% / F 64.4% / FQ 62.4%`, pooled `κ=0.8092`) ([Recipe](recipes/bolt/stage1_r32_text_teacher_v44bal7_v8.md)) · `W20` **`44.00%`** (`FA 1.28%`) ([Recipe](recipes/bolt/w20_clean_text_rag_from_base.md)) | **LOCKED:** `s2v6cf/80` **`Q 48.40%`** (`242/500`, `non_abs 49.79%`, `FA 4.04%`, `T 54.40%`, `OOD 50/50`, `S1 13/13`, **`120/120` `Shuffled-V` `-96.4%` Q4 / `-99.2%` INT8**) ([Recipe](recipes/bolt/s2_v8_180_s2v6cf.md)) | **100% DONE:** `ckpt-80` **`Q4 64.4% > BF16 64.0%`** (`FA 0.4%`, `RAG 67.8%`); `Q4_K_M tripi2d` GGUF (`3a434a26...`) **live-verified Zhouyi V3 NPU `16/16` (`24.68 tok/s` PLD, CIX P1 `tripi v2.1.0` `45.6×` cold-RAG TTFT / `6.85×` smaller `22.1 MiB` page, `compose_superpage 4/4` char-exact `79.6×` TTFT + `mem_off` bit-exact) + `llama.cpp` bit-exact (`215.2×` TTFT)** |
| **Qwen4-35B-A3B** (`MHSP v2`) | **`5.80%`** (`non_abs 1.70%`, `FA 84.0%`) ([Recipe](recipes/qwen4/eval_frozen_base_no_rag.md)) | **`56.80%`** (`284/500`, `phi-4 66.20%`, `FA 29.15% FAIL`, `GC 34`) ([Recipe](recipes/qwen4/eval_frozen_base_text_rag.md)) | **`v9c/25` `58.00%`** (`290/500`, `phi-4 63.40%`, `non_abs 59.15%`, `FA 1.91%`, **`GC 38/40`**, `C2/35` parent) · **`v8/140` `55.60%`** (`278/500`, `phi-4 64.20%`, `FA 0.64%`, Row-5 GGUF baseline) ([v9c](recipes/qwen4/stage1_text_teacher_v44bal7_v9c.md) · [v8](recipes/qwen4/stage1_text_teacher_v44bal7_v8.md)) | **LOCKED CHAMPION:** **`C2/35` `Q 57.00%`** (`285/500`, **`non_abs 58.09%`, `FA 2.77%`**, beats `F 56.80%`, `T 56.20%`, and Frozen Base `56.80%` with `10.5×` lower FA; **`phi-4 Q 62.80% / F 64.00% / T 62.40%`** [`κ=0.842–0.856`], `Q-F` & `Q-T` ±3pp EQUIV PASS on both judges, `GC 36`, `unseen_ood50 50/50`, `Suite 1 0/400` leaks, `Shuffled-V -81.0%` sym / `-55.8%` ans) ([C2](recipes/qwen4/stage2_mhsp_v2_student_c2.md)) | **100% DONE:** `C2/35` **`HP500` `MHSP v2 hit 73.60% > RAG 72.40%`** (`F1 0.7052 / EM 53.6%`, `0` FA/leaks, warm decode `2.01s < 2.15s`) & **`LoCoMo-500` `F1 0.4123` vs `0.4194` (`p=0.383` parity, `-6.9%` decode)**; **GGUF #5 `Q4_K_M tripi2d` (`0bf520ae...`, `912/912`, `40/40` bit-exact) live-verified `llama.cpp` `MHSP v2` `4/4` (`pp512 9,747`, `tg128 215.8 tok/s`, `mem_off_eq: true`) + CIX P1 `tripi v2.1.0` Row 6 (`63.1×` vs cold RAG [`1.22s`], `tg128 13.76 tok/s`, `71.8 MiB` page [`1.46×` smaller], `10/10` recall — ALL `6/6` CIX P1 rows DONE!)** |
| **Cascade 3-30B-A3B** (`CHSP`) | **`5.60%`** (`non_abs 1.28%`, `FA 83.6%`) ([Recipe](recipes/cascade3/eval_frozen_base_no_rag.md)) | **`35.80%`** (`179/500`, `phi-4 45.80%`, `FA 50.00% FAIL`, `GC 35`) ([Recipe](recipes/cascade3/eval_frozen_base_text_rag.md)) | `v9/225` **`T 48.60%`** (`243/500`, `phi-4 59.00%`, `FA 2.13%`, `GC 37`) ([Recipe](recipes/cascade3/stage1_text_teacher_v44bal7_v9.md)) | **LOCKED:** `v9/225` **`CHSP 48.00%`** (`240/500`, `non_abs 49.36%`, `FA 2.55%`, `phi-4 57.60%` [`κ=0.777`], ±3pp EQUIV vs `T 48.60%`, **`+12.20pp` `p=1.25e-6` over Frozen Base**) ([Recipe](recipes/cascade3/eval_v9_final_chsp_zeroshot.md)) | **100% DONE:** `v9/225` **`CHSP 66.8% > RAG 65.8%`** (`F1 0.4374`, `FA 0.20%`); `Q4_K_M` (`75b09623...`) + `tripi2d` (`090453be...`) GGUFs **live-verified `llama.cpp` `CHSP` `4/4` (`pp512 12,831`, `tg128 335 tok/s`) + CIX P1 `tripi@50c9413` pure NoPE `87.8×` warm TTFT (`3.46s` vs `304.0s`) / `26.5 MiB` portable page (`10/10` recall)** |

## Current Registry Snapshot

- **Combined Totals Across All 3 Per-Model MongrelDB Partitions:** **`201` runs** (`0` currently running, `1` paused), **`541` checkpoints** (`17` clean anonymized `s01..sN` paper checkpoints + historical `pre_anonymization_archive` sweeps), **`45` forensic failure traces**, **`37` unique retired hypotheses / guards (`HYP-001..HYP-037`)** — `0` UTC lineage inversions, `100%` SHA-256 canonicalized, and `0` open-repository hygiene leaks.
- **Clean Anonymized (`s01..sN`) Multi-Arm Summary (`eval_longmemeval_s.py` SHA `82f171b4...`, `0` leaks, `0` invalid):**
  - **Bolt E4B (`34` primary + `30` `phi-4` + `3` extras = `33,500` verdicts):** `v8/180` (`T 56.2% / F 56.6% / FQ 55.6% / G 47.6% / Q 47.2%`), `v8base/180` (`51.8 / 52.4 / 53.4 / 46.8 / 46.2%`), `v2/10` (`53.4 / 53.8 / 54.2 / 47.0 / 47.2%`), `v2/20` (`53.6 / 52.6 / 54.2 / 47.0 / 47.2%`), `v2/30` (`53.2 / 53.4 / 53.6 / 46.4 / 47.8%`), `v8anchor/30` (`52.8 / 53.0 / 54.8 / 47.0 / 48.0%`), Frozen Base (`T 44.8% / F 44.6% / G 40.4% / Q 40.8%`), Champion `s2v6cf/80` (`Q 48.4% / T 54.4%`), and `W20` (`T 44.0%`). `|F-T| <= 2pp` `7/7` PASS, `FQ` beats `G` & `Q` on `6/6` (`p <= 0.0070`), pooled `phi-4` agreement `90.50%` (`κ = 0.8092`).
  - **Qwen4-35B-A3B (`6` arms × `2` judges = `6,000` verdicts):** Champion `C2/35` (`Q 57.0% / F 56.8% / T 56.2%`; `phi-4` `62.8 / 64.0 / 62.4%`, `κ = 0.842–0.856`, `FA 2.77%`), `v9c/25` (`T 58.0%` / `phi-4 63.4%`), `v8/140` (`T 55.6%` / `phi-4 64.2%`, `v7` disqualified due to refusal-UL tokenizer mismatch), Frozen Base (`T 56.8%` / `phi-4 66.2%`, `FA 29.15%`).
  - **Cascade 3-30B-A3B (`3` arms × `2` judges = `3,000` verdicts):** Champion `v9/225` (`CHSP 48.0%` / `phi-4 57.6%`, `FA 2.55%` vs `T 48.6%` / `phi-4 59.0%`, `κ = 0.777`), Frozen Base (`T 35.8%` / `phi-4 45.8%`, `FA 50.00%`).
- **Historical Pre-Anonymization Registry Archive (`wu25_protocol="pre_anonymization_archive"` in `db/`):**
  - Clean **`100%` native `v44_balanced_v7`** decisively beat the retired `70/30` external mix across all 3 families (`Bolt v8` vs `v7`: `+7.60pp` at `ckpt-90`, `+4.00pp` at `ckpt-135`, `5/5` `GenCap 36/40`; `r=32/64` beat `r=64/128`; `4L fa_5_11_17_23` beat `5L fa_plus_22` retiring `HYP-037`).
  - Earlier pre-anonymization training sweeps (`Bolt s2v6/v7/v8a/v8b..d/s2v6cf/tkl075/soups`, `Qwen4 Q1B/Q1D/v4/v5/v8/student_v2..v4/v9a..v9c/C1/C2/A1/A2/B1/B2/B1R` [Wave-4 `B1R` dropped due to `13.83%` FA], and `Cascade 3 v5/v6/v9/v10/v11/C2A/C2B/stage2_chsp_student_v1`) remain preserved verbatim in `db/{bolt,qwen4,cascade3}/` with `wu25_protocol="pre_anonymization_archive"` (and pre-fix scores for the `17` re-evaluated checkpoints archived under `telemetry_json.pre_anonymization_wu25`) for full causal lineage auditing.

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

Requires **Rust `>= 1.95`** (pulls published `mongreldb-core` and `mongreldb-query` `0.71.1` directly from crates.io — builds standalone with no sibling repositories required).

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

| Dimension | Gemma 4 / Bolt E4B (`MongrelKV`) | Qwen 4 35B-A3B (`MHSP`) | Cascade 3 30B-A3B / NemotronH (`CHSP`) |
|---|---|---|---|
| **Hybrid / Sparse Topology** | `42L`: `28` SWA + `4` sparse global KV donor layers `[5,11,17,23]` (`L23` shared by `[23,29,35,41]`) | `40L`: `30` GDN linear-attention + `10` QSA global attention `[3,7,...,39]` + Layer-1 PLE (`ple_layer_ids=[2]` 1-indexed config!) | `52L`: `23` Mamba-2 SSM + `6` pure-NoPE global attention `[5,12,19,26,33,42]` + `23` MoE |
| **RoPE Geometry** | Split-half proportional partial RoPE (`head_dim=512`, `rope_dim=128`) | Contiguous prefix partial RoPE (`head_dim=256`, `rope_dim=64`, dense->sparse QSA jump at `n_pos > 2051`) | Pure NoPE (`rope_dim=0`, `partial_rotary_factor=0.0`) |
| **KV Quantization Sensitivity (`K` vs `V`)** | **Value-dominated (`V > K`)** due to `K-norm`; QAT-matched `l23q8_restq4` recovers `99.7%` of BF16 (never swap unmatched K/V onto QAT!) | **Value-dominated (`V > K`)** across `10/10` QSA layers, peaking at penultimate `L35` (`k4v8_l35q8` beats own RAG on S62) | **Key-dominated (`K >> V`)** on `5/6` Attn layers (no `K-norm`: `L12 11.6×`, `L19 10.4×`, `L42 4.5×`, `L33 4.1×`), flipping `V > K` on `L5` (`chsp_k8v4_l5k4v8`) |
| **OSCAR Weight Folding (`R_V` / `S`)** | **GO for pure orthogonal `R_V` ONLY** across all 4 `L23` consumers (`min_cos=0.99965`, `-19%..-29%` `V_Q4` MSE; NO `S` across `RMSNorm`) | **NO-GO for folded `R_V`** (per-channel `sigmoid(gate)` breaks commutation, `cos=0.9304`); use offline `MHSP v2` `INT8_g32` (`3.22×` disk compression) | **GO for pure orthogonal `R_V`** (full `S+R_V` cuts `V_Q4` MSE up to `-50.3%` on `L19`, but `S` BF16 rounding perturbs MoE routing); `CHSP v2` `3.42×` disk compression |
| **Recurrent State Precision & Composition** | Pure KV pages compose independently via RoPE rebasing; SWA stays unpolluted | Keep GDN/PLE FP32 in compute (`INT8_g32` disk-only); ordered-prefix capture + `S_main_pre` bookmarking (`2×2` causal proof `p < 0.05` on BOTH channels) | Keep Mamba-2 SSM/conv FP32 in compute (`INT8_g32` disk-only); ordered-prefix capture (`2×2` causal proof confirms BOTH Mamba-2 & Attn required) |
| **Training VJP & LoRA Scope Traps** | Protect `L23` (`l23_kv_lr_scale=0.25`); use `--global-only-lora` or `--freeze-mlp-lora` to lock `gencap 36/40`; keep `priv_kl <= 1.5`, `gate_kl_evid_only=true`, `long_ans_anti_eos_min_w <= 9` | Offload `41 GB` `layers.1.ple.ple_embedding` to CPU; use cache-safe `layer.mlp`-only GC (`transformers 5.27` layer GC nulls cache!); skip `lm_head` on Pass 0/2; compare BF16 parity vs `M`-matched `DynamicCache` | PEFT blocks Mamba `out_proj`/`conv1d`; target `6` Attn `r=8` + `23` Mamba-2 `in_proj` `r=4` (`58/58` VJP) + checkpoint `mamba2_chunk_scan` (`-74.3%` VRAM) |
| **Dominant Failure Modes & Locked / Active Path** | **Retired (`HYP-022..037`):** Stacked onset losses (`HYP-022`), uncapped `cf_mix >= 0.05` (`HYP-023`), `b11_extra_1x` (`HYP-024`), zero-shot KV swap (`HYP-025`), unfiltered `cf_ul` (`HYP-026`), fresh-AdamW `b5` (`HYP-027`), linear `b5+W20` merge (`HYP-028`), no-op shared-readout flag (`HYP-029`), `W20` ceiling (`HYP-030`), and 5L `fa_plus_22` (`HYP-037`). **LOCKED Champion (`s01..sN` clean anonymized LME-500):** `s2_v8_180_s2v6cf/ckpt-80` (`r=32`, 4L `fa_5_11_17_23`, `l23q8_restq4`) — **`Wu Q 48.40%` (`242/500`, `T 54.40%`, vs `W20 44.00%` & Frozen Base `T 44.80% / F 44.60% / G 40.40% / Q 40.80%`; `v8/180` `T 56.2% / F 56.6% / FQ 55.6% / G 47.6% / Q 47.2%`; pooled `phi-4` `κ=0.8092`, `GC 36/40`, `OOD 50/50`, `S1 13/13 0/400 leaks`, `HP500 Q4 64.4% > BF16 64.0%`)**, exported to `Q4_K_M tripi2d` GGUF (`3a434a26...`) and live-verified on Zhouyi V3 NPU (`16/16` recall, `24.68 tok/s`, `45.6×` cold-RAG page / `62.8×` `--pld` TTFT, `compose_superpage 4/4` char-exact `79.6×` TTFT) + `llama.cpp` bit-exact (`215.2×` TTFT). | **Retired / Fixed:** Unfiltered `t_priv_logits` refusal leak (`HYP-031`), refusal-UL tokenizer mismatch (`v7` disqualified), Wave-4 `B1R` (dropped due to `13.83%` FA), and Frozen Base `29.15%` FA prior. **LOCKED Champion (`s01..sN` clean anonymized LME-500):** `qwen4_stage2_mhsp_v2_student_c2 / checkpoint-35` (`c4c59348`, off `v9c/25` `T 58.00%`, alongside `v8/140` `T 55.60%` & Frozen Base `T 56.80%`) — **`Wu Q 57.00%` (`285/500`, `non_abs 58.09%`, `FA 2.77%`, beating `F 56.80%`, `T 56.20%`, and Frozen Base `56.80%` with `10.5×` lower FA; `phi-4 Q 62.80% / F 64.00% / T 62.40%` [`κ=0.842–0.856`], `GC 36/40`, `HP500 hit 73.60% > RAG 72.40%`, `LoCoMo-500 F1 0.4123` parity, `OOD 50/50`, `Suite 1 0/400` leaks, `Shuffled-V -81.0%` sym / `-55.8%` ans)**, exported to `Q4_K_M tripi2d` GGUF (`0bf520ae...`) and live-verified `llama.cpp` `MHSP v2` `4/4` (`mem_off_eq: true`) + CIX P1 `tripi v2.1.0` Row 6 (`63.1×` vs cold RAG, `71.8 MiB` page). | **Retired / Fixed:** `C1C`/`C1D` `42.55%` dialogue refusal prior, `v10`/`v11` unfenced/over-abstain drift. **LOCKED Champion (`s01..sN` clean anonymized LME-500):** `cascade3_stage1_text_teacher_v44bal7_v9 / adapter_final` (`ckpt-225`) zero-shot **`CHSP` (`chsp_k8v4_l5k4v8`) `Wu 48.00%` (`240/500`, `non_abs 49.36%`, `FA 2.55%`, `phi-4 57.60%` [`κ=0.777`], ±3pp equiv vs own `T 48.60%` / `phi-4 59.00%`, `+12.20pp` `p=1.25e-6` over Frozen Base `T 35.80%` / `phi-4 45.80%` [`FA 50.00%`]; `GC 37/40`, `HP500 CHSP 66.8% > RAG 65.8%`, CIX P1 Row 4 `87.8×` warm TTFT, `26.5 MiB` page)**. *(Pre-anonymization historical Wu25 scores remain archived under `telemetry_json.pre_anonymization_wu25` / `wu25_protocol='pre_anonymization_archive'` in MongrelDB.)* |

---

## License, Trademarks & Evidence Scope

- **Scripts & Code (`src/`, `tests/`, `Cargo.toml`):** Licensed under the **Apache License, Version 2.0** ([`LICENSE-APACHE`](LICENSE-APACHE)).
- **Experiment Data, Ledgers, Documentation & Recipes (`db/`, `ledger/`, `recipes/`, `README.md`):** Licensed under **Creative Commons Attribution 4.0 International (CC BY 4.0)** ([`LICENSE-CC-BY-4.0`](LICENSE-CC-BY-4.0)) — attribution / citation required. No raw third-party benchmark splits or verbatim dataset dumps are included in `ledger/`; diagnostic `failure_traces.jsonl` snippets are capped at `<= 240` characters for error analysis.
- **Paper Reproduction Kits & Release Artifacts:** Hosted in [`visorcraft/visorcraft-papers`](https://github.com/visorcraft/visorcraft-papers) (`MongrelDB_paper/` and `MongrelKV_paper/` code/scripts dual-licensed `MIT OR Apache-2.0`; paper text, figures, results & traces `CC BY 4.0`; Bolt E4B & Cascade 3 LoRA adapters `OpenMDW-1.1` with NVIDIA notices; Qwen4-35B-A3B LoRA adapter & Mindfall P2 dense retriever `Apache-2.0`).
- **Third-Party Datasets:** This repository ships no raw third-party benchmark corpora. Referenced benchmarks retain their original upstream licenses: [LongMemEval](https://huggingface.co/datasets/xiaowu0162/longmemeval-cleaned), [HotpotQA](https://hotpotqa.github.io/), and [LoCoMo](https://github.com/snap-research/locomo).
- **Trademarks:** **Mindfall™**, **MongrelKV™**, and **MongrelDB™** are trademarks of VisorCraft (`https://visorcraft.com`). Neither Apache-2.0 nor CC BY 4.0 grants trademark rights; see [`TRADEMARKS.md`](TRADEMARKS.md) for permitted uses and restrictions.
- **Commercial Lineage Boundary:** Runs tagged `research_only` record historical ablations that used a `CC-BY-SA-4.0` third-party dataset and are quarantined from `commercial_clean` lineage via transitive `HYP-001` enforcement in `trial-db check` and `trial-db sync`.
