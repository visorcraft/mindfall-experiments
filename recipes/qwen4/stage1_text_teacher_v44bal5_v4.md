# Qwen4 Stage-1 Plain-Text Teacher v4 (`qwen4_stage1_text_teacher_v44bal5_v4`)

Machine-readable recipe: [stage1_text_teacher_v44bal5_v4.json](stage1_text_teacher_v44bal5_v4.json)

## Key Upgrades Over `v3` (`eval-120`: Wu 282/500, FA 7.23%, GenCap 37/40, L120 0.2770/0.2856; `eval-90`: GenCap 38/40, L120 0.2678/0.2860)
- **Native `v44_balanced_v5` + verbatim code preservation (`1,192` complete bounded source blocks: `448` unified patches, `394` Rust/Python impls, `350` `rustc`-compiled decls):** preserves exact Python/Rust indentation & diff context, excludes `8` embedded-protocol code rows and `4` incorrect elapsed-day `step2_retention_temporal_qa` rows without altering the immutable `v5` archive (`8,180` post-cap pool, `122` abstentions, `0` eval overlap across `14/14` suites).
- **User-approved `QSA r=64 / alpha=128` capacity bump** across all `10` QSA attention layers (`13,762,560` trainable params = `0.039%` of 35B, `80` tensors, Stage-2 `MHSP v2` compatible, uniform `r=64/128` across Bolt/Cascade3/Qwen4).
- **Expanded 15-prefix refusal UL (`0.80 x 1.00`):** adds `9` narrowly scoped refusal phrases covering `18/34` remaining `v3` FAs and `0/261` correct answers.
- **Citation-loop & bare-output elimination:** `bare_eos_prob=1.00` (`0.50` weight) + `repeat_cite_weight=0.35` UL against `\n[mem` after forced citation-only prefixes (`3/4` `v3` bare outputs were citation loops), plus `step2_retention_` grammatical-subject citation transform.
- **Source-focused `1.35x` positive CE weighting** on dominant Wu error buckets (`multi-session`, `temporal`, `preference`, `personal_*`) and all 3 `v44_balanced_v5` code blocks (`block_patch`, `block_implementation`, `block_declaration`), retaining `v3`'s frozen-base `96`-token plain anchor (`0.60 x 0.75`), `120` steps, `lr=4e-5`, `save=30`.
- **Trainer SHA-256:** `6128faf92e833ed63e849dcdd6703c3eaa742232ff9f802217a207e3f4a52f68`
