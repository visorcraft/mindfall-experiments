# Cascade 3 Stage 1 text teacher v7

[Recipe and replay counts](stage1_text_teacher_v44bal7_v7.json) for `cascade3_stage1_text_teacher_v44bal7_v7`. CPU replay and the registry check passed. GPU training and qualification are pending.

## Why change the mix and learning rate?

| Run and step | Wu 2025 | Correct abstentions | False abstentions | GenCap | Locked symbol / answer F1 |
|---|---:|---:|---:|---:|---:|
| v5 90 | 241/500 | 12/30 | 18/470 | 36/40 | .1437 / .2036 |
| v5 180 | 249/500 | 15/30 | 24/470 | 36/40 | .1598 / .1860 |
| v6 90 | 230/500 | 9/30 | 8/470 | 37/40 | .2964 / .2693 |
| v6 135 | pending | pending | pending | 39/40 | .3301 / .2725 |
| v6 225 | pending | pending | pending | 36/40 | .3256 / .2766 |

The [Cascade ledger](../../ledger/cascade3/leaderboard.csv) supplies v5 and v6 step 135. The local v6 judge report supplies step 90 Wu, and the final GenCap and Locked reports supply step 225. No later v6 Wu judgments were available locally.

At step 90, the v5 and v6 judge traces show why lower FA alone was insufficient. Among answerable multi-session items, refusals fell from 12 to 6 while other errors rose from 71 to 78. Temporal refusals fell from 5 to 1 while other errors rose from 66 to 77. Preference had zero refusals in both runs and correct answers fell from 10 to 8. V6 scored 30.83% multi-session, 36.84% temporal, 26.67% preference and 48.72% knowledge update including abstention items.

V6 paired eight missing-evidence questions with positives per interval and concentrated half the prefix penalties on the canonical refusal. Its lower attention peak (2.1e-5 versus 3e-5), longer schedule and low negative share plausibly limited refusal learning. Temporal and preference quotas dropped from 150 and 60 to 87 and 25. Multi-session increased to 200 but included shorter variants. These changes confound any LR attribution. The jump in Locked scores also coincided with the switch from fenced to raw code and a changed domain mix.

V7 tests a 2.6e-5 attention peak to increase adaptation while keeping Mamba at 1e-5. Start from fresh BF16 weights with attention rank 64 and Mamba in_proj rank 16. Use AdamW, 22 warmup steps and cosine decay to 10% over 225 steps with 16 examples per step. Keep the v6 chat-matched plain anchor (48 prompts, weight .50, probability .625, 128 tokens), empty-memory KL and positive-only prefix penalties. The final v6 GenCap decline, including the truncated code_09, warrants checking intermediate saves.

## Schedule

Each of five shuffled 45-step intervals draws without replacement from the three manifest-pinned files. The optional conflict file is omitted to preserve multi-session coverage.

| Pool | Per interval | Total | Composition per interval |
|---|---:|---:|---|
| v44_balanced_v7 | 504 | 2,520 | 100 patches, 110 implementations, 70 declarations, 120 multi-session, 32 temporal, 24 W21 preference, 6 personal preference, 24 updates, 8 twin pairs and 2 personal missing |
| TimeQA | 108 | 540 | 84 train hard and 24 human hard |
| NoMIRACL | 108 | 540 | 98 relevant and 10 non-relevant English |

TimeQA adds exact-offset, period-verified support for date selection. Its 540 examples plus 160 W21 temporal rows exceed v6's 435 temporal rows. Transfer to personal timelines is uncertain. Human-qrel positives contrast with screened unanswerables. The 40 negative twins, 10 personal missing and 50 NoMIRACL negatives give 100/3,600 (2.78%) against a 3% ceiling. Each negative twin shares its question and interval with its positive. Of 3,500 positives, 1,750 receive prefix unlikelihood and 875 target “I cannot determine”. Watch for FA regressions and for lost multi-session accuracy with 600 unique examples. The retired Git and SWE quotas are absent. Raw patches and time-specific file heads carry the copying task.

## Replay and verification

Set `RUN` to the mirrored trainer directory, `DATA_DIR` to the v44_balanced_v7 release directory, `MINDFALL_TRAIN` to the Mindfall train checkout and `CPU_PYTHON` to the c3v6-cpu interpreter. The checked manifest pins all three compressed files and both Python packer modules. The local module hashes in the recipe identify the exact code beyond the recorded Mindfall revision. Both paths use the bundled native tokenizer.

```bash
export PYTHONPATH="$MINDFALL_TRAIN"
python3 -m py_compile "$RUN/cascade3_s1_v7.py"
"$CPU_PYTHON" "$RUN/cascade3_s1_v7.py" --cpu-replay --train-data "$DATA_DIR"
./target/release/trial-db check --model cascade3_30b --knobs-json @recipes/cascade3/stage1_text_teacher_v44bal7_v7.json
```

The schedule SHA-256 is `800547dee60a919339589f6ff3728325d434462fe82cd59bca2301fe200f3e29`. Grouped citations retain their order. After eval packing, padding, reordering and decoding, all 1,400 cited bodies matched verbatim, including 1,368 multiline blocks and 300 file heads. Zero bare targets and zero truncated blocks. The first citation had the minimum ID in 372/2,936 eight-document positives (12.67%, expected 12.5%). Remapping controls ID bias separately from the .125 rank-zero padding probability.

**Tokenizer exception.** The Japanese README head `v7_05994` needs 262 Cascade tokens with citation and EOS. The release's 232-token bound uses Bolt. For this one row the trainer masks the first line as a 12-token assistant prefill. The model learns to continue that title and receives no loss on the title itself. Replay checks the concatenated prefill and continuation against the full answer and independently verifies the entire cited document body. The longest supervised block including EOS uses 251 of 256 tokens.

The registry check exited 0 with config hash `1fc1e7fb6375bb92b71ab81fdb0774ce0ee91247231f3689efb6a402c4e3c761`. To train in the CUDA environment, use `python3 "$RUN/cascade3_s1_v7.py" --model-path models/cascade3_30b_a3b --train-data "$DATA_DIR"`.

## Promotion

Evaluate 45, 90, 135, 180 and 225 (adapter_final). Require all gates at one checkpoint.

- Wu 2025 with HF Qwen2.5-14B requires 500 valid judgments, zero invalid, at least 255 correct, at least 12/30 correct abstentions and at most 23/470 false abstentions. Prefer 260, stretch 265, with 15 abstentions and at most 18 FA.
- GenCap at 128 tokens requires 37/40, preferably 39/40.
- Locked-120 on `prompt_text_rag` requires symbol F1 at least .280 (aim .330), answer F1 at least .315 and abstention accuracy at least .950. Require zero invalid citations, bare citations, unclosed blocks and nested blocks.
