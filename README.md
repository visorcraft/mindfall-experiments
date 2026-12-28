# Mindfall Experiments (`trial-db`)

An open empirical experiment registry for **Mindfall** and **MongrelKV** (`MKKV` / `MHSP` / `CHSP`) training runs, checkpoint metrics, training telemetry, diagnostic failure traces, causal `parent -> child` knob deltas, and retired hypotheses — powered by an embedded **MongrelDB** database (`mongreldb-core` + `mongreldb-query` DataFusion SQL, WAL, Bε-tree memtable, `.sr` sorted runs, MVCC, Bitmap indexes, and FM-indexes).

> **Zero SQLite. Zero DuckDB.** Every query, causal effect table, Pareto frontier, failure cluster, and pre-launch guard runs directly against embedded MongrelDB via DataFusion SQL.

## Reusable Recipes (Per-Model)

All model families follow the standardized two-stage **Stage-1 Plain-Text Teacher → Forensic Audit → Versioned Recipe → Matched Stage-2 Compressed-State Student → Full Certification** workflow documented in [Standard Champion Training Process Flow](recipes/README.md#standard-champion-training-process-flow).

See the [recipe index](recipes/README.md) and per-model recipe directories (39 permanent recipes total; see also [Bolt & Qwen4 Champion Forensics](recipes/champion_forensics.md)):
- **Nemotron-3.5-Bolt-E4B (`recipes/bolt/`):**
  - [Stage-1 `r=64` plain-text RAG teacher (`v44_balanced_v3`)](recipes/bolt/stage1_r64_text_teacher_v44bal3.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal3.json))
  - [Stage-1 `r=64` plain-text RAG teacher v2 (`v44_balanced_v3`, 8-chunk distractor padding + `abs_cap=0.015`)](recipes/bolt/stage1_r64_text_teacher_v44bal3_v2.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal3_v2.json))
  - [Stage-1 `r=64` plain-text RAG teacher v3 (`v44_balanced_v4` + `ood288`, 8-chunk distractor padding + `abs_cap=0.015`)](recipes/bolt/stage1_r64_text_teacher_v44bal4_v3.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal4_v3.json))
  - [Stage-1 `r=64` plain-text RAG teacher v4 (`v44_balanced_v4`, superseded by v5)](recipes/bolt/stage1_r64_text_teacher_v44bal4_v4.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal4_v4.json))
  - [Stage-1 `r=64` plain-text RAG teacher v5 (`v44_balanced_v5`, `1,200` verbatim fenced blocks)](recipes/bolt/stage1_r64_text_teacher_v44bal4_v5.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal4_v5.json))
  - [Stage-1 `r=64` plain-text RAG teacher v6 (`v44_balanced_v6`, `1,300` raw unfenced blocks)](recipes/bolt/stage1_r64_text_teacher_v44bal6_v6.md) ([JSON](recipes/bolt/stage1_r64_text_teacher_v44bal6_v6.json))
  - [Stage-1 `r=32` plain-text RAG teacher v7 (`70% v44_balanced_v7 / 15% TimeQA / 15% NoMIRACL`, `max_abstain_frac=0.03`, uniform `u_shape`)](recipes/bolt/stage1_r32_text_teacher_v44bal7_v7.md) ([JSON](recipes/bolt/stage1_r32_text_teacher_v44bal7_v7.json))
  - [Stage-1 `r=32` plain-text RAG teacher v7base (pure stock base Bolt plain anchor — zero `v2/ckpt-90`, `HYP-009` A/B variant)](recipes/bolt/stage1_r32_text_teacher_v44bal7_v7base.md) ([JSON](recipes/bolt/stage1_r32_text_teacher_v44bal7_v7base.json))
  - [Stage-1 `r=32` plain-text RAG teacher v8 (`100% v44_balanced_v7` clean A/B control — zero TimeQA/NoMIRACL)](recipes/bolt/stage1_r32_text_teacher_v44bal7_v8.md) ([JSON](recipes/bolt/stage1_r32_text_teacher_v44bal7_v8.json))
  - [Stage-2 student from `r=64` teacher (`v44_balanced_v3`)](recipes/bolt/stage2_student_from_r64_v44bal3.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal3.json))
  - [Stage-2 student from `r=64` teacher v3 (`v44_balanced_v4` + `ood288`, `abs_cap=0.015`, 8-chunk distractor padding)](recipes/bolt/stage2_student_from_r64_v44bal4_v3.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal4_v3.json))
  - [Stage-2 student v4 from `r=64` teacher v3 (`268/500`, `r=32`, uniform `lr=5e-5`, `abs_cap=0.0225`, `clean_kl=0.05`)](recipes/bolt/stage2_student_from_r64_v44bal4_v4.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal4_v4.json) · [v3 Audit](recipes/bolt/s2v3_forensics.md))
  - [Stage-2 student v5 from `r=64` teacher v3 (`268/500`, warm `r=64` `lr=4e-6`, `clean_kl=0.10`, `447` fenced code excerpts, `abs_cap=0.01`)](recipes/bolt/stage2_student_from_r64_v44bal4_v5.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal4_v5.json) · [v4 Audit](recipes/bolt/s2v4_forensics.md))
  - [Stage-2 student v6 from GenCap-36/40 `ckpt90` (`263/500`, `clean_kl=0.40`, `3×` conflict, `1,262` natural-question fenced code excerpts, `100` steps `save=20` — **#1 Bolt KV Champion `50.00%`**)](recipes/bolt/stage2_student_from_r64_v44bal4_v6.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal4_v6.json) · [v5 Audit](recipes/bolt/s2v5_forensics.md))
  - [Stage-2 student v7a control (`cf=0.02`, `abs_cap=0.01`, `96`-tok plain anchor)](recipes/bolt/stage2_student_from_r64_v44bal4_v7a_control.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal4_v7a_control.json))
  - [Stage-2 student v7b bounded code (`892` tokenizer-bounded source blocks)](recipes/bolt/stage2_student_from_r64_v44bal4_v7b_bounded_code.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal4_v7b_bounded_code.json))
  - [Stage-2 student v7c bounded code + Wu grounding (`892` bounded blocks + `705` grounding rows)](recipes/bolt/stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal4_v7c_bounded_code_grounding.json))
  - [Stage-2 student v8a (`v44_balanced_v6`, `1,300` raw blocks, `cf=0.045`, `abs_cap=0.01`)](recipes/bolt/stage2_student_from_r64_v44bal6_v8a.md) ([JSON](recipes/bolt/stage2_student_from_r64_v44bal6_v8a.json))
  - [Zero-teacher direct 4-layer MongrelKV student (`r=32`, KV70/text30, `v44_balanced_v3`)](recipes/bolt/direct_r32_kv70_text30_v44bal3.md) ([JSON](recipes/bolt/direct_r32_kv70_text30_v44bal3.json))
  - [Zero-teacher direct 4-layer MongrelKV student (`r=32`, KV70/text30, `v44_balanced_v4` + `ood288`)](recipes/bolt/direct_r32_kv70_text30_v44bal4.md) ([JSON](recipes/bolt/direct_r32_kv70_text30_v44bal4.json))
  - [Zero-teacher direct 5-layer MongrelKV student (`fa_plus_22`, `r=32`, KV70/text30, `v44_balanced_v3` — retired `HYP-037`)](recipes/bolt/direct_r32_fa5_plus22_kv70_text30_v44bal3.md) ([JSON](recipes/bolt/direct_r32_fa5_plus22_kv70_text30_v44bal3.json))
- **Cascade 3-30B-A3B (`recipes/cascade3/`):**
  - [Stage-1 plain-text RAG teacher v1 (`v44_balanced_v4`, fresh from base, 17 refusal prefixes, `abs_cap=0.015`)](recipes/cascade3/stage1_text_teacher_v44bal4.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal4.json))
  - [Stage-1 plain-text RAG teacher v2 (`v44_balanced_v4`, `r=32/16`, `3e-5/1.2e-5`, `180` steps, 23 capped-frequency prefixes)](recipes/cascade3/stage1_text_teacher_v44bal4_v2.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal4_v2.json) · [v1 Audit](recipes/cascade3/cascade3_s1_v1_forensics.md))
  - [Stage-1 plain-text RAG teacher v3 (`v44_balanced_v4`, trailing citations + bare-EOS UL + calibrated `prefix_ul` + `447` fenced code excerpts)](recipes/cascade3/stage1_text_teacher_v44bal4_v3.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal4_v3.json) · [v2 Audit](recipes/cascade3/cascade3_s1_v2_forensics.md))
  - [Stage-1 plain-text RAG teacher v4 (`v44_balanced_v4`, preempted at `ckpt45` to pivot to v5)](recipes/cascade3/stage1_text_teacher_v44bal4_v4.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal4_v4.json))
  - [Stage-1 plain-text RAG teacher v5 (`v44_balanced_v5`, `attn r=64/128`, `mamba r=16/32`, `576` unique code blocks — **#1 C3 Wu25 `49.80%`**)](recipes/cascade3/stage1_text_teacher_v44bal5_v5.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal5_v5.json))
  - [Stage-1 plain-text RAG teacher v6 (`v44_balanced_v6`, `225` steps, `1,300` raw blocks — **#1 C3 Locked-120 `0.3301/0.2725` & GenCap `39/40`**)](recipes/cascade3/stage1_text_teacher_v44bal6_v6.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal6_v6.json))
  - [Stage-1 plain-text RAG teacher v7 (`70% v44_balanced_v7 / 15% TimeQA / 15% NoMIRACL`, `attn lr=2.6e-5`, `mamba lr=1e-5`, `225` steps, `1,400/1,400` verbatim blocks)](recipes/cascade3/stage1_text_teacher_v44bal7_v7.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal7_v7.json))
  - [Stage-1 plain-text RAG teacher v8 (`100% v44_balanced_v7` clean A/B control — zero TimeQA/NoMIRACL, matched `2.78%` abstentions)](recipes/cascade3/stage1_text_teacher_v44bal7_v8.md) ([JSON](recipes/cascade3/stage1_text_teacher_v44bal7_v8.json))
  - [`C2A` `CHSP v2` anti-FA v2 provenance (`ckpt90` `47.20%`)](recipes/cascade3/c2a_w21_antifa_v2.md) ([JSON](recipes/cascade3/c2a_w21_antifa_v2.json))
  - [`C2B` `CHSP v2` on `v44_balanced_v4 + multidoc_conflict_sft_v2`](recipes/cascade3/c2b_v44bal4.md) ([JSON](recipes/cascade3/c2b_v44bal4.json))
- **Qwen4-35B-A3B (`recipes/qwen4/`):**
  - [Stage-1 plain-text RAG teacher v1 (`v44_balanced_v4`, fresh from base, 8 frequency-weighted refusal suffixes, `abs_cap=0.015`)](recipes/qwen4/stage1_text_teacher_v44bal4.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal4.json) · [FA Audit](recipes/qwen4/qwen4_fa_forensics.md))
  - [Stage-1 plain-text RAG teacher v2 (`v44_balanced_v4`, `50` steps, trailing citations + bare-EOS UL + per-token suffix UL + `96`-tok plain anchor)](recipes/qwen4/stage1_text_teacher_v44bal4_v2.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal4_v2.json) · [v1 Audit](recipes/qwen4/qwen4_s1_v1_forensics.md))
  - [Stage-1 plain-text RAG teacher v3 (`v44_balanced_v4`, `QSA r=32/64`, `lr=4e-5`, `120` steps, `2×` per-token suffix UL `0.80` — **FA crushed 4× to `7.02%`, GC `38/40`, L120 `0.2816/0.2860`**)](recipes/qwen4/stage1_text_teacher_v44bal4_v3.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal4_v3.json))
  - [Stage-1 plain-text RAG teacher v4 (`v44_balanced_v5`, `QSA r=64/128`, `bare_eos_prob=1.0`, `15` prefixes — **FA `5.53%`, non_abs `56.60%`, HP500 `0.6995`**)](recipes/qwen4/stage1_text_teacher_v44bal5_v4.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal5_v4.json))
  - [Stage-1 plain-text RAG teacher v5 (`v44_balanced_v6`, `QSA r=64/128`, `lr=2e-5`, `save=20`, `1,300` raw blocks — **#1 Qwen4 GenCap `39/40`**)](recipes/qwen4/stage1_text_teacher_v44bal6_v5.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal6_v5.json))
  - [Stage-1 plain-text RAG teacher v6 (`70% v44_balanced_v7 / 15% TimeQA / 15% NoMIRACL`, `QSA r=64/128`, `lr=2e-5`, `160` steps, `1,400/1,400` verbatim blocks)](recipes/qwen4/stage1_text_teacher_v44bal7_v6.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal7_v6.json))
  - [Stage-1 plain-text RAG teacher v7 (`100% v44_balanced_v7` clean A/B control — zero TimeQA/NoMIRACL, `8,651` post-cap, `259` abstentions)](recipes/qwen4/stage1_text_teacher_v44bal7_v7.md) ([JSON](recipes/qwen4/stage1_text_teacher_v44bal7_v7.json))
  - [`Q1B` `MHSP K4V8/L35Q8` champion provenance (`ckpt50` `57.52%`)](recipes/qwen4/q1b_mhsp_k4v8_l35q8.md) ([JSON](recipes/qwen4/q1b_mhsp_k4v8_l35q8.json))

## Per-Model MongrelDB Databases & Leaderboards

Each model family lives in its own isolated embedded **MongrelDB** database and canonical ledger directory:

| Model Family | Database | Canonical Ledger | Leaderboard Exports | Live Counts |
|---|---|---|---|---|
| **Nemotron-3.5-Bolt-E4B** (`bolt_e4b`) | `db/bolt/` | `ledger/bolt/` | [Markdown](ledger/bolt/leaderboard.md) · [CSV](ledger/bolt/leaderboard.csv) · [JSONL](ledger/bolt/leaderboard.jsonl) | `124` runs (`2` running, `1` paused), `229` ckpts, `24` traces, `31` guards |
| **Qwen4-35B-A3B** (`qwen4_35b`) | `db/qwen4/` | `ledger/qwen4/` | [Markdown](ledger/qwen4/leaderboard.md) · [CSV](ledger/qwen4/leaderboard.csv) · [JSONL](ledger/qwen4/leaderboard.jsonl) | `15` runs (`1` running), `31` ckpts, `4` traces, `8` guards |
| **Cascade 3-30B-A3B** (`cascade3_30b`) | `db/cascade3/` | `ledger/cascade3/` | [Markdown](ledger/cascade3/leaderboard.md) · [CSV](ledger/cascade3/leaderboard.csv) · [JSONL](ledger/cascade3/leaderboard.jsonl) | `14` runs (`1` running), `27` ckpts, `17` traces, `8` guards |

## Current Registry Snapshot

- **Combined Totals Across All 3 Per-Model MongrelDB Partitions:** **`153` runs** (`4` currently running, `1` paused), **`287` checkpoints**, **`45` forensic failure traces**, **`37` unique retired hypotheses / guards (`HYP-001..HYP-037`)** — `0` UTC lineage inversions, `100%` SHA-256 canonicalized, and `0` open-repository hygiene leaks.
- **Key Empirical Findings Across Model Families:**
  - **Bolt E4B (`MKKV` 4L `fa_5_11_17_23`, `l23q8_restq4` & Stage-1 Text Teacher):**
    - **`stage2_student_from_r64_v44bal4_v6` (`r=64/128`, warm-start from `stage1_v3 ckpt-90`, `clean_kl=0.40`, `5/5` complete):** **HISTORIC FIRST-EVER `50.00%` BOLT MONGREL-KV CHAMPION — `ckpt60 = 50.00%` (`250/500`, `inv=0`)** (`non_abs 50.21%`, `_abs 46.67% [14/30 PASS]`, `FA 4.04% PASS`, `GenCap 36/40 PASS`, `L120 0.2656/0.2411/0.9833`, **Unseen OOD `50/50` PASS**, **Suite 1 `13/13` PASS `0/400` leaks**, **HP500 KV `cg=68.20%` > RAG `67.80%`**); `ckpt80 = 49.60% (248/500, FA 4.04%, GC 35/40, L120 0.2625/0.2475)`; `ckpt40 = 49.40% (247/500, _abs 16/30, GC 36/40, Suite 1 PASS, Unseen 50/50, HP500 cg=68.90%)`; `ckpt100 = 48.20% (241/500)`; `ckpt20 = 47.60% (238/500)`.
    - **`stage2_student_from_r64_v44bal4_v7{a,b,c}` (`completed`) & `v8a` (`running`, `v44_balanced_v6`):** `s2v7a` (`4/4`): `ckpt40` hit **ALL-TIME BOLT KV `Locked-120 sym_f1 = 0.2865/0.2480/0.9833`** (`Wu25 47.80%`, `GC 36/40`), `ckpt60` `48.20%` with **lowest Bolt KV `FA 2.98%`**, `ckpt100` `HP500 KV cg=70.00% > RAG 69.20%`. `s2v7b` (`3/3`) peaked `ckpt80 = 48.80%` (Suite 1 + Unseen PASS). `s2v7c` (`4/4`) peaked `ckpt80 = 49.00% (245/500, ku 44.87%)`. **`s2v8a`** (native `v44_balanced_v6` raw blocks) landed **`ckpt80 = 48.80% (244/500, inv=0, non_abs 49.36%, _abs 12/30, ku 43.59%, L120 0.2415/0.2383)`**, **`ckpt60 = 48.60% (243/500, inv=0, _abs 13/30 PASS, FA 4.26% PASS, L120 0.2411/0.2292/0.9917)`**, and **`ckpt40 = 47.60% (238/500, inv=0, FA 3.62%, GC 36/40 PASS, L120 0.2473/0.2296/0.9917)`** (`ckpt100` LME-500 live).
    - **`stage1_r64_text_teacher_v44bal4_v3` (`4/4`), `v5` (`4/4`), & `v6` (`running`):** `stage1_v3 adapter_final (180)` remains **ALL-TIME BOLT E4B RECORD `53.60%` (`268/500`, `inv=0`)** (`ckpt90 = 52.60% [263/500, GC 36/40]`, `ckpt135 = 52.40%`, `ckpt45 = 50.00%`). `stage1_v5` (`v44_balanced_v5`, `4/4` complete) cleared **`GenCap 38/38/36/37`** with `ckpt180 = 49.40% (247/500, GC 37/40)` and diagnosed the `[mem:XXXXX]` fenced-code bare-cite trigger + git/swe cut fixed in `v44_balanced_v6` (`stage1_v6`, `4/4` GenCap `35/40`, `ckpt45 L120 0.2135/0.2345/0.9833` [`+0.0252` vs `v5`, `0/3` unclosed], LME-500 live).
    - **`stage2_student_from_r64_v44bal4_v5` (`5/5` complete):** `s30 = 48.10% (240/499, inv=1)`, `s60 = 47.40% (237/500, FA 4.47%, L120 0.2077/0.2209)`, `s90 = 46.80%`, `s150 = 47.40% (237/500, HP500 cg=66.20%)`.
    - **`direct_r32_kv70_text30_v44bal3` (`4L fa_5_11_17_23`, `4,032 B/tok`) vs `direct_r32_fa5_plus22_kv70_text30_v44bal3` (`5L fa_plus_22`, `5,184 B/tok`, `+28.6%` KV size — `HYP-037` RETIRED):** Matched 4L beat 5L by `+16 Qs` at `ckpt120` (`46.80% [234/500]` vs `43.60% [218/500]`) and `+13 Qs` at `ckpt150` (`47.20% [236/500, inv=0, non_abs 46.38%, _abs 18/30, FA 12.34%, GC 35/40, L120 0.1192/0.2037/0.9667, Suite 1 PASS arm2/3/4, HP500 0.2483, Unseen OOD PASS]` vs `44.60% [223/500, inv=0, non_abs 44.68%, _abs 13/30, FA 7.23%, GC 36/40, L120 0.1665/0.2081/0.9833]`), retiring `fa_plus_22` under **`HYP-037`** and locking **`fa_5_11_17_23` (`4,032 B/tok`)** as the Bolt champion scope.
  - **Qwen4-35B-A3B (`MHSP K4V8/L35Q8` & Stage-1 Text Teacher):**
    - **`qwen4_q1d_a_privfilter_antifa` (`ckpt10`):** **ALL-TIME QWEN4 `MHSP` RECORD `57.80%` (`289/500`, `inv=0`)** (`+2.40pp > own Text-RAG 55.40%`, `non_abs 55.96%`, `_abs 86.67% [26/30]`, `FA 28.72%`, `GC 34/40`); `qwen4_q1b_clean_b10` (`ckpt50`: `57.52% = 287/499`, `GC 35/40`, **Suite 1 + DiD `0/600` front-gated leaks**) remains the `GenCap`-gated `MHSP` champion.
    - **`qwen4_stage1_text_teacher_v44bal4_v2` (`4/4`) → `v3` (`4/4`) → `v4` (`4/4`) → `v5` (`running`):** `v2` (`0` bare cites across 2,000 rows, `eval-50 GC 36/40`, `56.80–57.92%`) proved bare-EOS fixed while `r=8` stayed under-powered vs FA (`27–29%`). **`v3` (`QSA r=32/64`, `120` steps) CRUSHED FA `4×` (`27–30% → 7.02–8.30%`)** while setting **ALL-TIME QWEN4 `GenCap = 38/40 PASS`** (`eval-90`) and **ALL-TIME QWEN4 `Locked-120 = 0.2816 sym / 0.2860 ans / 0.9833 abs`** (`eval-60/90`, `Wu25 56.20–56.60%`, `HP500 0.6532`). **`v4` (`QSA r=64/128`, `v44_balanced_v5`)** drove **`FA` to a NEW QWEN4 LOW `5.53%`** (`eval-120`, `GC 38/40`), **ALL-TIME QWEN4 `non_abs = 56.60%` (`266/470`)** and **ALL-TIME QWEN4 `HP500 F1 = 0.6995` (`EM 52.60%`)** (`eval-90`, `GC 38/40`). **`v5`** (`v44_balanced_v6`, `save=20`) is live on `pH200-n7` (`eval-60 GC 33/40` landed).
  - **Cascade 3-30B-A3B (`CHSP K8V4/L5K4V8` & Stage-1 Text Teacher):**
    - **`cascade3_stage1_text_teacher_v44bal5_v5` (`attn r=64/128`, `mamba r=16/32`, `4/4` complete):** **NEW ALL-TIME CASCADE 3 WU 2025 RECORD — `ckpt180 = 49.80%` (`249/500`, `inv=0`)** (`non_abs 49.79%`, `_abs 15/30 PASS`, `FA 5.11%`, `GC 36/40`, `0` empty / `0` bare); `ckpt45 = 48.80% (FA 2.13%)`, `ckpt135 = 48.70% (inv=1)`, `ckpt90 = 48.20% (FA 3.83%)`.
    - **`cascade3_stage1_text_teacher_v44bal6_v6` (`v44_balanced_v6`, `225/225` train complete, `running`):** **`ckpt135` SHATTERED ALL-TIME `Locked-120` ACROSS FAMILIES AT `0.3301 sym` (`2.2×` `v5`!) / `0.2725 ans / 0.9750 abs`** (`git 0.5383/0.5612`, `formal 0.3241/0.3451`, `swe 0.1633/0.2285`, `0` bare) + **NEW ALL-TIME CASCADE 3 `GenCap = 39/40 PASS`** (`coding 10/10, cs 10/10, math 10/10, inst 9/10`); `ckpt90` cleared `GC 37/40 PASS` + `L120 0.2964/0.2693/0.9750`; LME-500 evals live across 3 H200s.
    - **`cascade3_stage1_text_teacher_v44bal4_v3` (`completed`) & `c2a_w21_antifa_v2` (`CHSP v2`):** `v3` restored `_abs` `5×` (`0–3/30 → 15/30`) at `ckpt180 = 45.40% (FA 0.64%, GC 38/40)` and `ckpt135 GC 39/40`; **`c2a_w21_antifa_v2 ckpt90 = 47.20% (236/500, GC 38/40, L120 0.2021/0.2023)`** remains the shipped `CHSP v2` compressed-state baseline.

---

## Architecture

- **`ledger/<model>/*.jsonl`** — Canonical, git-diffable per-model JSONL ledgers (`ledger/{bolt,qwen4,cascade3}/{runs,checkpoints,failure_traces,retired_hypotheses}.jsonl`) plus exported `leaderboard.{md,csv,jsonl}` validated by a fail-closed open-repository hygiene checker (no host IPs, no local machine paths, no tokens, failure snippets `<= 240` chars).
- **`db/<model>/`** — Isolated live embedded MongrelDB storage per model family (`db/{bolt,qwen4,cascade3}/`) materialized deterministically from `ledger/<model>/*.jsonl` via `trial-db rebuild` or `trial-db sync` (flushed into immutable `.sr` sorted runs with WAL durability). Pass `--model bolt|qwen4|cascade3` or `--db db/<model>` to target a specific partition, or omit `--model` on `rebuild`/`sync`/`stats`/`export` to operate across all 3 partitions.
- **Secondary Indexes (MongrelDB native):**
  - **Bitmap indexes (`USING bitmap`):** `runs.model_family`, `runs.license_tier`, `runs.stage`, `runs.parent_run_id`, `checkpoints.run_id`, `failure_traces.run_id`, `failure_traces.failure_mode`, `retired_hypotheses.model_family`.
  - **FM-indexes (`USING fm`):** `runs.notes`, `failure_traces.pred_snippet`, `failure_traces.root_cause`, `retired_hypotheses.reason`.

### License Tier Separation (`commercial_clean` vs `research_only_squad2`)

Every run carries an explicit `license_tier`:
- **`commercial_clean`**: 100% commercially shippable training lineage (first-party/MIT/Apache-2.0/synthetic commercial-clean packs, zero `squad_v2` / zero `CC-BY-SA-4.0`).
- **`research_only_squad2`**: Quarantined empirical ablations (e.g., Batch 8 Goldilocks & Pareto Crown sweeps) that included `rajpurkar/squad_v2` (`CC-BY-SA-4.0`). Useful for causal diagnosis and never promoted to commercial releases. Use `--commercial-only` on `trial-db pareto` or `WHERE license_tier = 'commercial_clean'` in SQL.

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
# Blocked: violates HYP-001 (squad_v2 under commercial_clean), HYP-002 (syn_tms), HYP-003 (priv_kl=6.0), HYP-004 (unscoped direct_eos)
./target/release/trial-db check --model bolt_e4b --knobs-json '{
  "stage": "stage1",
  "parent_run_id": "bolt_b6_vm6_parent",
  "license_tier": "commercial_clean",
  "priv_kl": 6.0,
  "direct_eos": 0.25,
  "dataset_mix": "v4_sft+syn_tms+squad_v2"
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

# Full empirical frontier (including quarantined research_only_squad2 ablations)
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
| **Dominant Failure Mode & Candidate Fix** | **Measured:** Stacked onset losses (`HYP-022`), uncapped `cf_mix_ratio >= 0.05` (`HYP-023`), `b11_extra_1x` (`HYP-024`), zero-shot KV precision swap (`HYP-025`), unfiltered `cf_ul` + `75%` terse rows (`HYP-026`), fresh-AdamW `b5` continuations (`HYP-027`), linear `b5+W20` LoRA merges (`HYP-028`), no-op `--include-shared-readout-layers` (`HYP-029`), and `W20` `216/500` teacher ceiling (`HYP-030`). **Active path:** Upgrade Stage-1 text teacher (`W21`, 2,700 reasoning + paired near-miss `_abs` rows) + Modal `150`-step `KV100` vs `75/25` + `r64` `text240->kv60` + fresh-from-base `fa_plus_22` (`5L`) structural test | **Measured:** `Q1B ckpt50` hit `57.52%` (`+2.12pp >` own Text-RAG `55.40%`); `Q1C-A/B` (`56.60%`/`55.60%`, `28.7%–30.0%` FA) shared an unfiltered `t_priv_logits` code path flagged by static code audit as a candidate refusal-leak bug (`HYP-031` code-audit bug guard, not yet experimentally isolated). **Active path:** Controlled `Q1D-A` (refusal-filtered `priv_kl`) vs `Q1D-B` (zero-`priv_kl` pure CE) ablation + `MHSP v2` (`3.22×`) + full 12-condition Suite 1 | **Measured:** `C1C`/`C1D` cured `bare_cite_eos` (`0%`) and matched/beat own Text-RAG (`34.20%`–`34.80%`), but `C1D` was rejected (`rejected_non_champion`) on `42.55%` FA, below-threshold `Locked-120`, weaker HP500 F1, 4/12 Suite 1, and `CHSP v2` `3/8` greedy32 parity. **Active path:** Break `42.5%` dialogue refusal prior + fix `CHSP v2` parity before promotion |

---

## License & Evidence Scope

- **Code (`src/`, `tests/`, `Cargo.toml`):** Dual-licensed under [LICENSE-MIT](LICENSE-MIT) or [LICENSE-APACHE](LICENSE-APACHE) at your option.
- **Empirical Registry Metadata (`ledger/*.jsonl`, `README.md` tables):** Licensed under **CC-BY-4.0**. No raw third-party benchmark splits or verbatim dataset dumps are included; diagnostic `failure_traces.jsonl` snippets are capped at `<= 240` characters for error analysis.
- **Commercial Lineage Boundary:** Runs tagged `research_only_squad2` record historical ablations that used `rajpurkar/squad_v2` (`CC-BY-SA-4.0`) and are quarantined from `commercial_clean` lineage via transitive `HYP-001` enforcement in `trial-db check` and `trial-db sync`.
