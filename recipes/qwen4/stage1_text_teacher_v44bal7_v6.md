# Qwen4 Stage 1 text teacher v6

[`qwen4_stage1_text_teacher_v44bal7_v6`](stage1_text_teacher_v44bal7_v6.json) passed CPU replay and the trial-db pre-launch check. GPU scores remain unmeasured.

## Decision

Train fresh from the pinned BF16 base at **2e-5 for 160 steps** with 16 examples per update, eight warmup steps, cosine decay to 2e-6 and saves every 20 steps. Screen steps 80, 100, 120, 140, 160, 60, 40 and 20. The longer schedule gives the new mix 2,560 accepted examples and keeps the peak that recovered GenCap in v5. Its slower decay means step 80 receives more cumulative learning rate than in v5. The optimum across 2e-5 to 2.5e-5 and 140 to 180 steps remains an empirical question.

The [Qwen4 ledger](../../ledger/qwen4/leaderboard.csv), [forensics](../champion_forensics.md) and archived evaluations support this choice.

* v3 at 120 reached 282/500 Wu with 21/30 abstentions correct and 7.23% false abstentions. GenCap slipped from 38 to 37 after step 90.
* v4 at 90 reached 266/470 answerable, 276/500 overall, 5.74% false abstentions, 38/40 GenCap and 0.6995 HP500 F1. Git symbol F1 fell from 0.3383 at 60 to 0.1333 at 90 and 0.0524 at 120. The data and learning rate changed together across runs, so these results cannot isolate either effect.
* In the v5 archive, GenCap-192 rose from 33/40 at 60 (truncated `code_01` and `code_03`) to 39/40 at 80. Coding, factual CS and math each scored 10/10 and instructions scored 9/10. Checkpoint 120 was present. Locked-120 and Wu reports were unavailable at review. Step 80 is the comparison parent only. No adapter is merged or resumed.

## Training and data

Keep the Stage-2 MHSP v2 geometry from v5. The checkpoint-120 adapter contains 80 tensors and 13,762,560 parameters. The trainer enforces those counts for QSA q/k/v/o on layers 3 through 39 every fourth layer, rank 64, alpha 128 and zero dropout. PLE stays frozen on CPU. GPU startup requires FLA GDN and 40 patched experts. Keep MLP checkpointing, refusal and citation unlikelihood losses and the 96-token frozen-base anchor from v5.

Use `$DATA_DIR/v44_balanced_v7/`. The JSON pins the release manifest, each input, the trainer and source files. The two packer dependencies are hash-checked at load time.

| Post-cap group | Rows | Share | Abstentions |
|---|---:|---:|---:|
| v7 main, OOD and conflict | 8,557 | 70.09% | 165 |
| TimeQA | 1,825 | 14.95% | 0 |
| NoMIRACL | 1,826 | 14.96% | 201 |

To reproduce [Bolt v7](../bolt/stage1_r32_text_teacher_v44bal7_v7.md) exactly, include its 576 `ood288_v7.jsonl` rows alongside 7,675 main rows and 240 conflict rows twice. Assign each plain OOD example a deterministic matching document and citation ID. TimeQA uses exact offsets and verified query periods. NoMIRACL combines 1,625 English human-qrel positives with screened negatives. Pool seed 57 and cap seed 250 reduce 739 abstentions in 12,581 rows to 366 in 12,208 (2.9980%). Training seed stays 55.

Unit example weights and an empty focus list preserve these nominal CE shares. Actual gradient norms and sampled proportions can vary with packing, the online cap and auxiliary losses. Gold rank zero probability is 0.125 before U-shaped reordering, uniform for eight successfully padded blocks. Short or unpadded contexts can differ.

Only predicate-led w21 targets gain `Memory `. Retention, TimeQA and NoMIRACL positives put citations last in source order. Negative answers stay unchanged. The trainer checks complete cited evidence and rejects packed code drift.

## Verification

* Python compilation and CPU replay passed. All 1,400 blocks round-tripped, including 149 with leading whitespace. There were zero dropped blocks, bare targets, invalid citation IDs, protocol tags or closing memory leaks.
* The small CPU Qwen4 probe used reference PyTorch kernels. Maximum absolute analytic logit gradient error across CE, refusal UL, KL and EOS UL was `9.313225746154785e-10`.
* A separate 2,048-token eval-packer check using the locally available Bolt checkpoint-90 tokenizer preserved 1,400/1,400 cited bodies, 480/480 conflict timestamp sets and 576/576 OOD citations. Full Qwen4 tokenizer packing and GPU kernels remain unverified.
* `trial-db check` returned **PASS (EXIT=0)** with `config_hash=6691f4585849e1dbd19a84ac6a936790d98289e3db862a3f0ee0d53231e38599`. Use the embedded `knobs` object for reproducibility.

```bash
# Run from the mindfall-experiments repo root with DATA_DIR, RUN_DIR, MINDFALL_TRAIN, and PYTHON set
R=recipes/qwen4/stage1_text_teacher_v44bal7_v6.json
python3 -m py_compile "$RUN_DIR/teacher.py"
PYTHONPATH="$MINDFALL_TRAIN" "$PYTHON" "$RUN_DIR/teacher.py" --data "$DATA_DIR/v44_balanced_v7" --cpu-replay
./target/release/trial-db check --model qwen4_35b --knobs-json "$(python3 -c 'import json,sys; print(json.dumps(json.load(open(sys.argv[1]))["knobs"]))' "$R")"
```

For GPU training add `$QWEN4_RUNTIME` (`g4_1_code_b10`) after the train directory on `PYTHONPATH` for the pinned Qwen4 runtime. Supply `--data`, `--model-path`, and a new `--output-dir` in place of `--cpu-replay`.

## Promotion criteria

Require a single checkpoint to reach Wu 2025 ≥300/500 with ≤23/470 false abstentions and ≥12/30 correct abstentions, GenCap-192 ≥39/40, Locked-120 symbol and answer F1 each ≥0.32, and zero bare or invalid citations on every suite. A 38/40 checkpoint is diagnostic only. CPU checks do not establish these outcomes.
