# Cascade 3 Stage-1 Plain-Text Teacher v4 (`stage1_text_teacher_v44bal4_v4`)

Machine-readable recipe: [stage1_text_teacher_v44bal4_v4.json](stage1_text_teacher_v44bal4_v4.json)

## Forensic Diagnosis of `v3` (`ckpt45 -> ckpt90 -> ckpt135 -> ckpt180`)

- **Monotonic `Locked-120` slide (`0.2230/0.2250 -> 0.1914/0.2042 -> 0.1803/0.1977 -> 0.1838/0.2021`):** `96%` of the decline came from the three software domains (Git `-0.0888`, Formal `-0.0331`, SWE `-0.0112`). `v3`'s `447` enriched examples were narrow fragments (`rust_import`, `changed_import`, 2-line diffs, `Hunk header:` fragments) — **0 complete unified diffs (`0/2,880` draws)** and only `187/2,880 (6.49%)` fenced draws (median Git 2w, SWE 5w vs Locked-120 gold 45–65.5w).
- **`Wu 2025` plateau (`215–227/500`) despite `0.43–0.64%` FA:** `176/240 (73.3%)` packed-hit answerable failures were in `multi-session` (`80`, all requiring 2–5 sessions, `65/80` under-citing distinct IDs), `temporal` (`78`), and `preference` (`18`). In addition, `17` unflagged answerable failures at `ckpt180` began with curly-apostrophe `I’m sorry, but` (`0/21` apology openings judge-correct).
- **Retaining `ckpt90` `GenCap 38/40` & `0.43–0.64%` FA:** Keep `v3`'s exact LoRA capacity (`attn r=32/64` + `23` Mamba-2 `in_proj r=16/32`), optimizer (`lr=3e-5/1.2e-5`, `180` steps, `save=45`, `seed=6245`), frozen-base anchors (`plain_anchor=0.35`, `base_kl=0.20`), `forced_bare_cite_eos=0.50x0.50`, `prefix_ul=0.25x0.50`, `tok2m=0.25`, `abs_cap=0.02`, and `40` abstentions (`10`/45 steps), replacing only the low-value `('[I', ' cannot determine')` template with `('I’m', ' sorry, but')`.

## Deterministic `v4` Curriculum (`schedule.jsonl` SHA-256 `71cd643bc2652af51e0cdbc3606d96ab5617dc9a32685ef71f88a5bdac5f27cd`)

- **`2,880` exact rows (`720` per 45-step checkpoint interval, fail-closed on schedule skip/exhaustion):**
  - **`576` fenced code draws (`3.08x` `v3`, `144` per 45 steps):** `96` complete unified `diff --git` patches + `96` before/after diffs + `96` Python statements + `96` Rust declarations/impls + `96` Git revision/import copies + `96` original elementary Lean 4 `Nat.add_comm`/`Nat.mul_comm` declarations (`0` nested/unclosed fences, validated `<= 240` Cascade tokens including EOS).
  - **Multi-evidence Wu synthesis (`2,304` draws):** `600` `w21_multisession_agg`, `600` `w21_temporal_reasoning`, `240` `w21_personal_preference`, `200` `w21_knowledge_update`, `360` verified commercial-clean `step2_1_w20_prose_only` SSU/SSA, `160` `multidoc_conflict_sft_v2`, `104` `personal_aggregate`, and `40` genuine incomplete-evidence abstentions (`20` temporal + `20` aggregate, `10`/45 steps; zero `w21_nearmiss_*`, zero `personal_missing`).
- **Audits & Registry Clearance:** `0` prohibited markers, `0` eval overlap across `13` audited evaluation suites (with `5` newly detected Locked-372 collisions stripped), `trainer_sha256 = 92035562eeffa17df9978d6209d54ecb7ff9bd6b23920632ae85a19d921e3ef6`, and **`trial-db check --model cascade3_30b` PASS (`config_hash=5d8522b3bf37fcbb...`)**.

## Promotion Gates (All on ONE Single Checkpoint)

- **Wu 2025 (`500/500, inv=0`, HF `Qwen/Qwen2.5-14B-Instruct`):** `>= 255/500`, `_abs >= 9/30` (prefer `>= 15/30`), `FA <= 5.0% (<= 23/470)` (prefer `<= 3/470`)
- **GenCap 128:** `>= 37/40` (prefer `>= 38/40`)
- **Locked-120:** `>= 0.280` sym / `>= 0.315` ans / `>= 0.950` abs, `0` invalid numeric citations, `0` bare raw & normalized, `0` unclosed/nested fences
