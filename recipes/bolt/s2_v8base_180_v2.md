# Bolt E4B | s2_v8base_180_v2

The [machine-readable recipe](s2_v8base_180_v2.json) runs a 30-step text RAG polish on `pG4-uk4`. It targets the parent’s 23 temporal and 17 multi-session false abstentions. Initialize from `stage1_r32_text_teacher_v44bal7_v8base/checkpoint-180` at rank 32 and alpha 64. Stock Bolt supplies the plain anchor at weight 0.60, probability 0.60 and 96 tokens. CF mixing and teacher KL are off.

## Data and preflight

Run `preflight_bash` before training. It verifies the input hashes and builds `$OUT/v180_v2_mix.jsonl` with replay seed 18002. The mix contains 600 synthetic examples and 1,800 v7 examples, all commercial clean.

- The 576 positives split equally across dates and ordering, counting and combining, and paraphrase bridges. Each family contributes eight additional missing-fact twins using the v7 `personal_missing` target.
- Each synthetic document has eight distinct five-digit IDs. Support counts by position were 145, 143, 162, 148, 152, 140, 151 and 143. The smallest ID supported the answer in 147/576 rows against an expectation of 148. All 600 passed extraction, packing and citation retention. The longest complete sequence used 855 tokens including EOS. Each of seven held-out corpora had zero matching word eight-grams.
- The 1,752 replay positives use proportional sampling without replacement. Double weighting gives 287 examples apiece for W21 multi-session aggregation and temporal reasoning. The single-weight conflict share has 42 remapped examples. All 104 OOD rows retain the trainer’s native raw QA format. The update distractor supplement contributes zero rows.
- The remaining 48 replay examples contain 42 near-miss abstentions and six personal missing answers. The pool cap kept 72/2,400 abstentions and dropped zero. All 252 code blocks survived packing verbatim, including indentation, with no fences and at most 232 answer tokens including EOS.

## Schedule and screening

Use the pinned training arguments with learning rate `5e-6`, 16 examples per update and two warmup steps. Seed 1954 was selected for representative batch proportions. With cap seed 2147, the trainer’s two shuffles and running cap yielded 118 synthetic and 362 replay examples over 480 draws, including 14 abstentions (2.9167%). There were no duplicates or cap skips.

Screen `checkpoint-10`, `checkpoint-20` and `adapter_final` in order. Apply the parent’s promotion gates at one checkpoint across LME-500 prompt text RAG and judge, GenCap with 192 output tokens, and Locked-120 RAG and zero-shot BF16 KV.

## Reproducibility

| Artifact | SHA-256 |
| --- | --- |
| Builder | `60c3400ecc5c5a89ba1b87fb72a9a3bbe68fcb0c0936f62ad3766449c71c356b` |
| Synthetic JSONL | `3a052311b48b02e7e7611f1ac93d4cc2dabf0ac9e06631b6ff7aedb3b22e4fd8` |
| Training mix | `43adbeb3550b4f77df7f511e51736a2eb9ac096092df6db74f3d8aa652fd49d2` |

The Bolt registry returned `config_hash=fcaf055f0730e70463c20b9a70a95f232e99d9c9a66657bb3744db3fb32c9d48`, `exact_duplicate=false` and `micro_sweep_blocked=false`. Its sole violation was `HYP-009` for `plain_anchor_teacher=base`. The user explicitly authorized this override. The raw registry result remains `passed=false`.
