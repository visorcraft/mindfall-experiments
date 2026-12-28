# Cascade 3 Stage 1 text teacher v11

[Recipe #2384](stage1_text_teacher_v44bal7_v11.json) keeps raw code and v10 loss weights, restores direct QA and gold-first padding, and diversifies incomplete evidence. Train fresh BF16 adapters for `nvidia/Nemotron-Labs-Cascade-3-30B-A3B`. Use one checkpoint for all promotion gates in the JSON.

## Schedule

Each interval contains 45 optimizer steps of 16 single-row microbatches. Save at 45, 90, 135, 180 and 225. Use seed 6245 and remap seed 516. Attention uses four projections on six layers at rank 64, alpha 128 and peak LR 3e-5. Mamba uses 23 `in_proj` modules at rank 16, alpha 32 and peak LR 1.2e-5.

| Source | Each of intervals 1 to 3 | Interval 4 | Interval 5 | Total |
|---|---:|---:|---:|---:|
| Patch / implementation / declaration | 100 / 80 / 70 | 100 / 80 / 70 | 100 / 80 / 70 | 1,250 |
| W21 multi-session | 151 | 150 | 151 | 754 |
| W21 temporal | 126 | 126 | 125 | 629 |
| Preference / update | 45 / 45 | 45 / 45 | 45 / 45 | 450 |
| Single-session user / assistant | 40 / 20 | 40 / 20 | 40 / 20 | 300 |
| Conflict latest / temporal / override | 7 / 7 / 7 | 7 / 7 / 7 | 7 / 7 / 7 | 105 |
| Positive / negative twins | 8 / 8 | 8 / 8 | 8 / 8 | 80 |
| Incomplete temporal | 3 | 3 | 4 | 16 |
| Incomplete personal aggregate | 3 | 4 | 3 | 16 |
| Total | 720 | 720 | 720 | 3,600 |

The 72 negatives (2.00%) split 14, 14, 14, 15 and 15. Each negative twin has a matching positive in the same interval. From unused shuffled rows, drop the first cited support and retain every other required block through packing. Personal aggregate contributes zero positives. Temporal positives and incomplete examples share zero source IDs and zero questions.

Code targets preserve the body verbatim and append a newline and citation. Padding uses `gold_rank0_prob=0.80`. Permute IDs in questions, documents, answers and required IDs after padding. Prefix UL at weight 0.15 selects offsets 0, 3 and 6 per ten positives, alternating the canonical prefix with 22 others.

## CPU verification

The pinned replay uses 3,495 main rows and 105 conflict rows. All 1,250 sampled blocks matched after packing and decoding, including 1,218 multiline blocks and 222 file heads. The maximum was 238 tokens including EOS. Fenced, unclosed, bare, truncated and prefilled blocks were all zero. The first citation had the minimum ID in 393 of 3,163 eight-document positives. Prefix UL covered 1,059 of 3,528 positives, including 530 canonical prefixes.

The independent corpus check verified verbatim formatting for all 500 patches, 550 implementations and 350 declarations. **Only 1,399 of 1,400 fit the 256-token cap.** Implementation `v7_05994` requires 262 tokens including citation and EOS. It remains excluded from training without truncation.

The pinned manifest reports zero evaluation question and 8-gram hits. No fresh evaluation corpus scan was run. Its packer field predates the scrub, so the trainer verifies the current packer digest separately.

## 96 GB VRAM budget and launch

Use one non-preemptible `npG4-uk10` RTX PRO 6000 Blackwell. Budget 96,000,000,000 bytes (89.41 GiB) conservatively. Allocate 60 GB for nominal 30B BF16 weights, 196,034,560 bytes for 12,252,160 FP32 adapter parameters, gradients and two AdamW moments, and 35,803,965,440 bytes for weight size variance, activations, logits, workspaces, CUDA and allocator overhead. These are planning allowances. The v10 log peaked at 64.81 GiB allocated. Verify actual v11 usage on the target GPU.

The trainer requires 23 checkpointed MoE layers and Mamba chunk scan checkpointing. Every forward limits logits, including anchor generation and both KL paths. AdamW uses `foreach=False`. The document budget is 2,048 tokens and QA is capped at 1,024. Check `peak_gb` (GiB allocated) and device memory during launch.

Set `$RUN` to the mirrored trainer directory, `$DATA_DIR` to the release with the manifest and both data files, `$MINDFALL_TRAIN` to the pinned training sources and `$CPU_PYTHON` to the replay interpreter. Dereference the local tokenizer vocabulary link when mirroring so the GPU copy is self-contained. Start from the directory containing the model and use a fresh output directory.

```bash
export PYTHONPATH="$MINDFALL_TRAIN"
"$CPU_PYTHON" "$RUN/cascade3_s1_v11.py" --cpu-replay --train-data "$DATA_DIR" &&
python3 "$RUN/cascade3_s1_v11.py" --model-path models/cascade3_30b_a3b --train-data "$DATA_DIR"
```

## SHA-256 pins

| Artifact | Digest |
|---|---|
| `trainer_sha256` | `6e6ecb01365c8434fed0b90fc0085a60a312357883f3f0ee523230c14778ba00` |
| `draw_sha256` | `f961c64371b5d3e55a74f08b34d8a9673d88454dfaaccec6a8ca67c56d1dcddf` |
| `schedule_sha256` | `16a4e05cb9c694aba3e8800af7ad8800725112696978b8af10c1c0fdf7331ee1` |
| `tokenizer_sha256` | `cdd5334c95a0e160459c3e2bdd4ec85200ba56751906510f4afcf4713e52b5f4` |
| `packer_sha256` | `97db863318284c5dbf6a937a922ff11952f6b33a80128f7288bd4b35c011571a` |
| `memory_protocol_sha256` | `61d8b09eb6d4dfd4ab3f11be4b82f5e8caeddd4433e3140e92c1f6d653bf5f97` |
| `manifest_sha256` | `3af12fcf4756f4f1208e3fa6b870d4f72ae8a679393946c20983a4883f0809c2` |
| `multidoc_conflict_sft_v3.jsonl` | `56086f2068b8e84d4e3520162ff0dbdf415ae252f85f5567f99270e8e7f0288c` |
| `p4_approach1_sft_v44_balanced_v7_docs_train.jsonl.gz` | `39ae5ad63e7289429954137c4e60edca686286d9d883c039abd5c9a6853ddfe8` |
