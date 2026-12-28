# Qwen4 Stage-1 Plain-Text Teacher v5 (`qwen4_stage1_text_teacher_v44bal6_v5`)

Machine-readable recipe: [stage1_text_teacher_v44bal6_v5.json](stage1_text_teacher_v44bal6_v5.json)

## Key Upgrades Over `v4` (Per [champion_forensics.md](../champion_forensics.md))
- **Native `v44_balanced_v6` (`70f9f536...`, `8,848` post-cap pool, `132` abstentions, `0` eval overlap across `14/14` suites):**
  - **`1,300/1,300` raw unfenced code/diff targets** (`500` git-verified unified patches at `45%` issue/PR + `30%` historical + `25%` direct; `450` implementations with `40%` import-led file prefixes & `166` `"before timestamp"` prompts; `350` `rustc`-compiled declarations; `100% <= 189` Bolt tokens).
  - Restores **`360` `git_evolution`** + **`360` `swe_resolution`**, protects **`1,000` `w21_multisession_agg`**, and excludes all `4` bad temporal rows and `8` embedded-protocol rows.
- **Verbatim raw-block loader fix (`teacher.py` SHA-256 `cf92b120...`):** replaces `v4`'s fenced-only `load_pool` and greedy-whitespace `answer_target` with exact single-space split after `[mem:<id>] `, verbatim document match, and trailing citation placement — verified **`1,300/1,300` exact round-trips (`168/168` leading-whitespace blocks preserved, `0` dropped, `0` bare targets, `0` protocol tags)** + analytic gradient probe `< 9.4e-10`.
- **`QSA r=64 / alpha=128` LR & checkpoint cadence calibration:** lowers peak LR `4e-5 → 2e-5` and sets `save_steps=20` (`screen_order=[60, 80, 100, 120, 40, 20]`) to eliminate `v4`'s `step 60 → 90 → 120` `git` erosion (`0.3383 → 0.1333 → 0.0524`), while expanding `1.35×` focus CE to include `git_evolution`, `swe_resolution`, `personal_update`, and `personal_missing`.
- **Retained `v4` wins:** `10` QSA layers (`13,762,560` trainable params, `80` tensors, Stage-2 `MHSP v2` compatible), `15`-prefix refusal UL (`0.80 × 1.00`), `bare_eos_prob=1.00` (`0.50`), `repeat_cite_weight=0.35`, frozen-base `96`-token plain anchor (`0.60 × 0.75`), `fla_gdn_enabled=True`.
- **Pinned updated packer:** `train_approach2_mongrel_kv_lora.py` SHA-256 `d7d3d361e6590ae0d975658373174444ac1e6eac84e5161a7f17a75ca8f48c45`.
- **`trial-db check --model qwen4_35b`:** `PASS (EXIT=0)`, `config_hash=65cb6a16c393b45870aa93814bd81e78c26838803abc54ef5108b2fb4f8a862c`.
