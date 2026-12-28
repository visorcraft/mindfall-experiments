# Cascade 3 Stage 1 text teacher v8

[`cascade3_stage1_text_teacher_v44bal7_v8`](stage1_text_teacher_v44bal7_v8.json) isolates the dataset mix against [v7](stage1_text_teacher_v44bal7_v7.md). All 3,600 rows come from `p4_approach1_sft_v44_balanced_v7_docs_train.jsonl.gz`. TimeQA and NoMIRACL each contribute zero rows. Compare corresponding checkpoints to measure the combined effect of replacing both sources.

Training starts from fresh BF16 weights. Attention uses rank 64, alpha 128 and peak LR 2.6e-5. Mamba in_proj uses rank 16, alpha 32 and peak LR 1e-5. AdamW warms up for 22 steps and decays to 10% by step 225. Each step consumes 16 examples. The 48-prompt plain anchor keeps weight 0.50, probability 0.625 and a 128-token limit. Empty-memory KL and positive-only prefix unlikelihood are unchanged. Of 3,500 positives, 1,750 receive prefix penalties, including 875 for “I cannot determine”.

## Schedule

Each 45-step interval draws 720 rows without replacement. The runner builds the block quotas in v7 order and the remaining quotas alphabetically before shuffling with the original seed. Each negative twin shares its question and interval with its positive. After reserving the pairs, blocks and missing cases, the other 404 slots per interval follow source sizes with integer rounding and at least one row per requested source.

| Group | Per interval | Total | Breakdown per interval |
|---|---:|---:|---|
| Raw blocks | 280 | 1,400 | 100 patches, 110 implementations, 70 declarations |
| Abstentions | 20 | 100 | 16 negative twins and 4 personal missing |
| W21 positives | 168 | 840 | 16 positive twins, 58 multi-session, 58 temporal, 18 knowledge updates, 18 preferences |
| Personal positives | 215 | 1,075 | 43 each for aggregate, duration, preference, sum and update |
| Step 2 | 37 | 185 | 22 user, 11 assistant, 1 preference, 2 temporal retention and 1 multi-session retention |

## Verification

CPU replay matched `expected_replay` with 100/3,600 abstentions (2.78%). The first citation had the minimum ID in 266/2,150 eight-document positives (12.37%). All 1,400 blocks matched verbatim after packing and decoding, including 1,368 multiline blocks and 300 file heads. Replay found zero truncated blocks and zero bare targets.

The Japanese README row `v7_05994` keeps its masked 12-token first line. Replay verifies the complete prefill plus continuation and the cited body. The longest supervised block uses 251 of 256 tokens including EOS.

The schedule SHA-256 is `8da07b7ace889ed61cafedf3a42ea01766c4c4bcc9218b8c7930c9a9682d0b43`. The runner checks the release manifest, compressed dataset, packer, memory protocol and native tokenizer. The tokenizer directory is a byte-for-byte copy of v7's.

The registry check passed with exit 0 and config hash `1c04dd4b435aaf33362d4fd4251a7b34a30778bd92d10bb23789f50314c66339`. GPU training and qualification are pending.

Set `RUN` to the mirrored trainer directory, `DATA_DIR` to the v44_balanced_v7 release directory, `MINDFALL_TRAIN` to the Mindfall train checkout and `CPU_PYTHON` to the c3v6-cpu interpreter.

```bash
export PYTHONPATH="$MINDFALL_TRAIN"
python3 -m py_compile "$RUN/cascade3_s1_v8.py"
"$CPU_PYTHON" "$RUN/cascade3_s1_v8.py" --cpu-replay --train-data "$DATA_DIR"
./target/release/trial-db check --model cascade3_30b --knobs-json @recipes/cascade3/stage1_text_teacher_v44bal7_v8.json
```

## Promotion

Evaluate 45, 90, 135, 180 and 225 (adapter_final). Require all gates at one checkpoint.

- Wu 2025 with HF Qwen2.5-14B requires 500 valid judgments, zero invalid, at least 255 correct, at least 12/30 correct abstentions and at most 23/470 false abstentions. Prefer 260, stretch 265, with 15 abstentions and at most 18 FA.
- GenCap at 128 tokens requires 37/40, preferably 39/40.
- Locked-120 on `prompt_text_rag` requires symbol F1 at least .280 (aim .330), answer F1 at least .315 and abstention accuracy at least .950. Require zero invalid citations, bare citations, unclosed blocks and nested blocks.
