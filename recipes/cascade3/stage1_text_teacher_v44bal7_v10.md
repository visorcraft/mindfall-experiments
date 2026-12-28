# Cascade 3 Stage 1 text teacher v10

The [recipe](stage1_text_teacher_v44bal7_v10.json) tests whether raw code targets reduce unclosed fences and whether more matched negatives with lighter refusal penalties improve abstention. At 15/30 abstentions, reaching 255/500 Wu requires 240 correct answerable responses, seven more than v9 step 135. A single checkpoint must also achieve at most 18 false abstentions out of 470, GenCap ≥37/40, Locked-120 answer F1 ≥0.315, symbol F1 ≥0.28 and zero unclosed fences.

## Training schedule

Train fresh BF16 adapters for 225 steps with 16 rows per step. Peak learning rates remain 3.0e-5 for attention and 1.2e-5 for Mamba. Each column gives counts per 45 steps.

| Source | Intervals 1 to 3 | Intervals 4 and 5 |
|---|---:|---:|
| Raw patch, implementation, declaration | 100 / 80 / 70 | 100 / 80 / 70 |
| W21 multi-session, temporal, preference, update | 133 / 110 / 45 / 45 | 132 / 109 / 45 / 45 |
| Single-session user and assistant | 32 / 16 | 32 / 16 |
| Indirect temporal and multi-session | 20 / 20 | 20 / 20 |
| Conflict latest, temporal, override | 7 / 7 / 7 | 7 / 7 / 7 |
| Negative and positive twins | 14 / 14 | 15 / 15 |
| Total | 720 | 720 |

Code targets end with a newline and citation. Padding uses gold_rank0_prob=0.50. The post-padding permutation covers questions, documents, answers and required IDs. Prefix UL selects positions 1, 4 and 7 of each ten positives. The trainer logs wrapped MLP layers, mean plain KL (pkl) and loss_total including both weighted KL terms.

## Verification

All 386 positive rows in student_indirect_evidence_v1.jsonl were commercial_clean. Each citation set matched the required IDs and was present in the documents. The audit compared 51,604 distinct case-folded word 8-grams from questions, documents and answers against JSON string values and GenCap source text. Each suite had zero matches (LongMemEval S cleaned, Locked-120, OOD288 v7, Step 2.1 W20 unseen templates, v5 CF OOD format and GenCap).

Compilation and pinned CPU replay passed with exit 0 (V10_CPU_REPLAY_VERIFIED). All 1,250 raw blocks matched the original code after packing and decoding, including 1,218 multiline blocks and 222 file heads. The longest used 238 of 256 tokens including EOS. Fenced targets, truncations, bare targets and prefills were all zero. The first citation had the minimum ID in 414 of 3,170 eight-document positives (13.06%).

The 3,600 unique rows include 3,295 main rows, 105 conflicts and 200 indirect positives. The 72 abstentions meet the 2.00% HYP-035 ceiling. Prefix UL at weight 0.15 applied to 1,059 of 3,528 positives, including 530 canonical refusals (7.36 per negative).

The trial-db guard passed with exit 0, exact_dup=false and micro_sweep=false using an in-memory database rebuilt from the read-only ledger. The config_hash is `930711924a3548623e8a4d29b57fb78b96fb5a4c75a3465148fecb46799eabea`.

| SHA-256 | Digest |
|---|---|
| Draw | `fc53e846e899607a99f697158a8da772973503eddfbe1b644aed98345a860411` |
| Schedule | `c96418ee35829dac08fd5e013a48349613a0fcde1cc6382306b7a6016060cc1a` |
| Trainer | `4cede9ef6905fbb46e9a7a924bdc696884712e9d8e4ed18185081fc2be4ca05c` |
| Indirect data | `e567c78616e3f3a6cae313848e8c4966f4adfa9f2a63c850dfab2354d8775ed1` |

## Launch on pH200-n6

Set RUN to the mirrored directory, DATA_DIR to the release containing all three data files, MINDFALL_TRAIN to the train checkout and CPU_PYTHON to the replay interpreter. Run from the directory containing models.

```bash
export PYTHONPATH="$MINDFALL_TRAIN"
"$CPU_PYTHON" "$RUN/cascade3_s1_v10.py" --cpu-replay --train-data "$DATA_DIR" &&
python3 "$RUN/cascade3_s1_v10.py" --model-path models/cascade3_30b_a3b --train-data "$DATA_DIR"
```
