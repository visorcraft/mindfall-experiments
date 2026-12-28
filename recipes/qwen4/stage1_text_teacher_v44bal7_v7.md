# Qwen4-35B-A3B Stage 1 text teacher v7

[`qwen4_stage1_text_teacher_v44bal7_v7`](stage1_text_teacher_v44bal7_v7.json) is the **100% `v44_balanced_v7` A/B control** for [Qwen4 v6](stage1_text_teacher_v44bal7_v6.md). The only experimental change is the training mix. Compare corresponding checkpoints to measure the combined effect of removing TimeQA and NoMIRACL. This comparison cannot separate their individual effects.

## Dataset

The inputs under `data/v44_balanced_v7` match [Bolt v8](../bolt/stage1_r32_text_teacher_v44bal7_v8.md). TimeQA and NoMIRACL each contribute zero rows.

| Input | Rows | Copies | Total |
|---|---:|---:|---:|
| `p4_approach1_sft_v44_balanced_v7_docs_train.jsonl.gz` | 7,675 | 1 | 7,675 |
| `ood288_v7.jsonl` | 576 | 1 | 576 |
| `multidoc_conflict_sft_v3.jsonl` | 240 | 2 | 480 |

With pool seed 57 and cap seed 250, the 3% abstention cap removed 80 of 339 abstentions from 8,731 rows. The resulting **8,651 rows** include **259 abstentions (2.99%)**, comprising 226 `w21_nearmiss_abs_twin` and 33 `personal_missing` examples.

## Fixed v6 settings

Start fresh from the pinned BF16 base with seed 55. Train QSA q/k/v/o LoRA on ten layers (3 through 39, stride 4) at rank 64, alpha 128 and zero dropout. Keep PLE frozen on CPU, MLP checkpointing and `fla_gdn_enabled=true`. The trainer checks the pinned hashes of `train_approach2_mongrel_kv_lora.py` and `memory_protocol.py` before loading data.

Run 160 steps with 16 examples per update, eight warmup steps, peak learning rate 2e-5 and cosine decay to 2e-6. Save every 20 steps and screen in order 80, 100, 120, 140, 160, 60, 40, 20. Keep unit example weights, empty focus, gold rank-zero probability 0.125 before `u_shape` ordering, the v6 refusal and citation losses, and the 96-token frozen-base plain anchor.

## Verification

Python compilation and full CPU replay passed. All 1,400/1,400 cited blocks round-tripped exactly, including 149 with leading whitespace. The replay found zero dropped blocks, bare targets, invalid citations, protocol tags or closing memory leaks. The small Qwen4 CPU probe used reference PyTorch kernels. Maximum absolute logit gradient error across CE, refusal UL, KL and EOS UL was `9.313225746154785e-10`. Full-model tokenizer packing, GPU kernels and evaluation scores remain unverified.

`trial-db check --model qwen4_35b` returned **PASS (EXIT=0)** for the embedded `knobs` object.

`config_hash=f74c8a8311fb3ce5cf3c50920bdf5e029d7c1f988d05a50bd2047bb9431387f1`

```bash
# Run from the mindfall-experiments repo root with DATA_DIR, RUN_DIR, MINDFALL_TRAIN, and PYTHON set
R=recipes/qwen4/stage1_text_teacher_v44bal7_v7.json
python3 -m py_compile "$RUN_DIR/teacher.py"
PYTHONPATH="$MINDFALL_TRAIN" "$PYTHON" "$RUN_DIR/teacher.py" --data "$DATA_DIR/v44_balanced_v7" --cpu-replay
./target/release/trial-db check --model qwen4_35b --knobs-json "$(python3 -c 'import json,sys; print(json.dumps(json.load(open(sys.argv[1]))["knobs"]))' "$R")"
```

For GPU training add `$QWEN4_RUNTIME` (`g4_1_code_b10`) after the train directory on `PYTHONPATH` for the pinned Qwen4 runtime. Supply `--data`, `--model-path`, and a new `--output-dir` in place of `--cpu-replay`.

## Promotion criteria

Require a single checkpoint to reach Wu 2025 ≥300/500 with ≤23/470 false abstentions and ≥12/30 correct abstentions, GenCap-192 ≥39/40, Locked-120 symbol and answer F1 each ≥0.32, and zero bare or invalid citations on every suite. A 38/40 checkpoint is diagnostic only. CPU checks do not establish these outcomes.
