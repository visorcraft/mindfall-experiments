# Qwen4-35B-A3B Stage 1 text teacher v8

[Machine recipe](stage1_text_teacher_v44bal7_v8.json) · [v7 results](stage1_text_teacher_v44bal7_v7.md)

This candidate targets false abstentions and code answers that spend their generation budget on prose. The v7 audit found 16 literal mid-answer occurrences of “I cannot determine” among 44 false abstentions at step 160. At step 100, none of 20 SWE answers opened with the reference diff header after citation removal. CPU verification does not establish benchmark performance.

## Training

The commercial-clean pool combines v44 balanced v7, OOD overrides and two copies of the multidocument conflict set. Three copies of each of 36 PersonaMem examples enter the seeded shuffle. The 0.025 cap removes 122 of 339 negatives from 8,803 rows. The final 8,681 rows include 217 negatives (195 near misses and 22 personal missing cases). The committed stream contains 22 PersonaMem exposures across 15 distinct questions, with at most three per question.

The positive memory CE multiplier is 1.2 for `personal_sum`, `personal_aggregate`, `personal_duration`, `personal_preference`, `personamem_dev`, `step2_retention_multisession_qa`, `step2_retention_temporal_qa`, `w21_multisession_agg` and `w21_temporal_reasoning`. Positive w21 answers use the conclusion, recommendation or requested value followed by every original citation in order. Negative answers remain intact. The target counts are 8,341 trailing, 123 inline, 217 negative and zero subject.

Seed 57 controls prompt variation independently of packing. All 150 issue and 125 PR descriptions lose the explicit patch instruction and retain their own file and revision. Of these 275/500 patch prompts, 52 end early at 899 to 988 characters after trimming. Among 550 implementation prompts, 91 identify an implementation and 111 request a raw reference chunk. Time and commit constraints stay intact on other rows. All 477 transformed prompts yielded 13,433 distinct case-folded eight-word sequences using Unicode word characters. Comparing against every string value in the 120 Locked and 500 LongMemEval records yielded zero matches in each manifest.

Block CE uses 1.35, copied symbols use 4.0 and the first eight tokens receive a 1.5 multiplier. All 1,400 block bodies round-tripped exactly, including 149 with leading whitespace. Replay found zero dropped blocks, bare targets, protocol tags or closing-memory leaks.

Training uses QSA LoRA rank 64 and alpha 128 on layers 3 through 39 at intervals of four. Peak LR is 2e-5 with eight warmup steps, 16 microbatches per step and saves every 20 steps through 160. Packing uses `u_shape`, eight blocks and gold rank-zero probability 0.125. Frozen-base anchors use probability 0.85, weight 0.6 and 96 tokens. Bare EOS uses probability 1.0 and weight 0.5. Repeat-citation UL uses 0.35.

## Production tokenizer

Revision `c93e56b88723044caa5fb44d752795e41f7a0cc8` uses EOS 248046. Refusal UL has weight 0.80. Training startup and tokenizer replay check exact token IDs, complete decoding and both sides of each split. Offsets are half-open character ranges. The symbol ␠ denotes a leading space.

| Points | Conditioning | Penalized suffix | First rejected | Token IDs | Offsets |
|---:|---|---|---|---|---|
| 30 | `I` | `␠cannot determine` | `␠cannot` | 40, 4021, 7995 | 0–1, 1–8, 8–18 |
| 3 | `Based on the provided context, I` | `␠cannot determine` | `␠cannot` | 27775, 383, 279, 3766, 2193, 11, 353, 4021, 7995 | 0–5, 5–8, 8–12, 12–21, 21–29, 29–30, 30–32, 32–39, 39–49 |
| 3 | `However, I` | `␠cannot determine` | `␠cannot` | 10883, 11, 353, 4021, 7995 | 0–7, 7–8, 8–10, 10–17, 17–27 |
| 15 | `I can` | `␠only confirm` | `␠only` | 40, 628, 1132, 7440 | 0–1, 1–5, 5–10, 10–18 |
| 12 | `I can` | `␠only partially answer` | `␠only` | 40, 628, 1132, 24443, 4087 | 0–1, 1–5, 5–10, 10–20, 20–27 |
| 8 | `I can` | `␠only partially address` | `␠only` | 40, 628, 1132, 24443, 2534 | 0–1, 1–5, 5–10, 10–20, 20–28 |
| 6 | `I` | `␠cannot fully answer` | `␠cannot` | 40, 4021, 6999, 4087 | 0–1, 1–8, 8–14, 14–21 |
| 5 | `I can` | `␠only see` | `␠only` | 40, 628, 1132, 1436 | 0–1, 1–5, 5–10, 10–14 |
| 3 | `I can` | `'t find` | `'t` | 40, 628, 914, 1423 | 0–1, 1–5, 5–7, 7–12 |
| 3 | `I` | `␠don't have` | `␠don` | 40, 1459, 914, 599 | 0–1, 1–5, 5–7, 7–12 |
| 3 | `I` | `␠cannot find` | `␠cannot` | 40, 4021, 1423 | 0–1, 1–8, 8–13 |
| 4 | `I` | `␠cannot answer` | `␠cannot` | 40, 4021, 4087 | 0–1, 1–8, 8–15 |
| 5 | `I can` | `’t determine` | `’t` | 40, 628, 1357, 7995 | 0–1, 1–5, 5–7, 7–17 |

## Committed stream

The production tokenizer, `prepare()` and `StepWindowCommitTracker` yielded the following cumulative counts. The longest query plus answer and EOS occupied 555 of 1,024 tokens.

| Step | Total | Negatives | Personal missing | PersonaMem | Patch | Implementation | Declaration | Cap skips | Unfit |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 60 | 960 | 23 | 3 | 7 | 54 | 82 | 37 | 13 | 0 |
| 80 | 1280 | 29 | 4 | 10 | 69 | 96 | 49 | 15 | 0 |
| 100 | 1600 | 35 | 4 | 13 | 89 | 110 | 65 | 18 | 0 |
| 120 | 1920 | 41 | 6 | 16 | 115 | 129 | 75 | 18 | 0 |
| 140 | 2240 | 44 | 7 | 20 | 142 | 148 | 96 | 18 | 0 |
| 160 | 2560 | 50 | 8 | 22 | 163 | 166 | 111 | 18 | 0 |

## Verification and promotion

Both scripts compiled. Both CPU modes passed. The miniature model verified CE, block CE, memory CE, refusal UL, anchor KL, bare EOS and repeat-citation gradients with maximum absolute error `1.4901161193847656e-08` and UL gradient ratio `3366.999267578125`. A startup test used the real tokenizer with mocked model loading and stopped before GPU kernels. Training logs separate weighted block and memory CE contributions within total CE and raw repeat-citation UL alongside its count.

The v7 evaluator retains its generation and scoring settings. Locked, HotpotQA and LongMemEval traces include citation metadata, unauthorized ID counts, invalid citation flags, open fences, raw and normalized citation-only answers and memory control leaks. Per-arm totals appear in `locked120_report.json` and `longmemeval_telemetry.json`. The Cascade-only imports run only on Cascade paths.

Require one checkpoint to reach Wu ≥275/500, true abstentions ≥15/30, false abstentions ≤23/470, zero invalid judgments, GenCap-192 ≥38/40, Locked symbol and answer F1 each ≥0.320 and abstention accuracy ≥0.5667. Require zero invalid Locked citations, unclosed fences and bare citations before promotion. Screen steps 100, 80, 120, 140, 160, 60, 40 and 20 in that order.

The trial database check passed with exit 0, no exact duplicate, no micro-sweep block and no retired violations.

- `config_hash=111cb1db511872a91bc927df2d6cae9074fe7d35f9b2822193aaba0322f3914f`
- `teacher.py` SHA-256 is `7a25e04bc29ecee485606e3d285e2726006d846f3c60ed5c1a7db9abd2f0b969`.
- `suite.py` SHA-256 is `57733d67fa9d5b5f00f78602e727c36b82c43b4d986c5572138644baa60392fc`.
- The v7 evaluator SHA-256 is `651797012a39b4546f2c8e38db7ae15dff3b093ebb3a7442da076236a70727d3`.

Use the pinned train modules on the Python path. GPU training and evaluation also require the pinned Qwen4 runtime.

```bash
python3 -m py_compile "$RUN_DIR/teacher.py" "$RUN_DIR/suite.py"
"$PYTHON" "$RUN_DIR/teacher.py" --data "$DATA_DIR/v44_balanced_v7" --cpu-replay
"$PYTHON" "$RUN_DIR/teacher.py" --data "$DATA_DIR/v44_balanced_v7" --cpu-replay --tokenizer-path "$TOKENIZER_DIR"
R=recipes/qwen4/stage1_text_teacher_v44bal7_v8.json
./target/release/trial-db check --model qwen4_35b --format json --knobs-json "$(python3 -c 'import json,sys; print(json.dumps(json.load(open(sys.argv[1]))["knobs"]))' "$R")"
```
