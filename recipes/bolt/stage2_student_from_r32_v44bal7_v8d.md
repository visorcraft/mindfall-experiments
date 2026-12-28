# Bolt E4B Stage 2 | stage2_student_from_r32_v44bal7_v8d

[Machine-readable recipe and preflight](stage2_student_from_r32_v44bal7_v8d.json)

## Design & controlled differences vs v8c

Warm-start both adapters from `stage1_r32_text_teacher_v44bal7_v8/checkpoint-180` with weights SHA-256 `30300c07222f3e6866ff177b7b2dd839f0b7f9a7603295cc9a40373f2c8b605f`. The parent scored 272/500 Wu, 22/30 correct abstentions and 36/40 GenCap. Its 51 false abstentions comprised 19 temporal, 15 multi-session, 12 single-session user, 3 single-session assistant and 2 knowledge updates. A relevant session survived packing for 41 of 51. A session hit alone does not establish full support.

Train rank 32, alpha 64, dropout 0.05 for 40 steps at `2e-6`. Save every 10 steps. Each step uses 12 compressed KV and 4 text RAG examples. Retain v8c's `fa_5_11_17_23` scope, 0.9 quantization probability, `23:8,5:4,11:4,17:4`, clean support KL 0.40, teacher KL 0, anchors, U-shaped packing and anti-refusal weight 0.22 with probability 0.65. The access-phrase penalty stays off.

## Data and calibration

Run `preflight_bash` on `pG4-uk2` with a fresh output directory before training. It verifies input hashes and builds both files. Seed 217 determines the draw and 410 controls the pool cap.

- `student_indirect_evidence_v1.jsonl` contains 193 temporal and 193 multi-conversation positives plus seven missing-fact twins per family. The generator found zero case-insensitive alphanumeric word 8-gram matches against LongMemEval, Locked-120 chat and six OOD files. All 400 retained eight chunks and all required citations. The longest QA plus answer including EOS used 94 tokens.
- `v8d_mix.jsonl` contains 400 new and 1,200 stratified v7 rows, including 189 verbatim code targets, 66 conflict rows and 54 updates. Conflict sampling retains double weight without duplication. The 14 twins replace part of the original abstention budget. Eight near misses and two personal missing rows bring the total to 24/1,600 (1.5%).
- `cf428.jsonl` contains 856 positive rows. The trainer adds 33 at ratio 0.020. The pre-cap and post-cap pools both have 24/1,633 abstentions (1.470%). Zero rows drop. The preflight accounts for both trainer shuffles and checks the cumulative cap on each draw.

## Simulated first 40 steps

Each step has 25% new rows, split evenly between the two families including twins. The other 75% combines v7 and CF. The preflight prints every step. The table groups identical batches by one-based step number. Abstention columns are subsets of their respective sources.

| Steps | v7 | CF | Twin abstain | v7 abstain | Total abstain |
|---|---:|---:|---:|---:|---:|
| 1–4, 6–8, 10–11, 14–16, 18–19, 22, 24, 29, 35–37, 39–40 | 75% | 0% | 0% | 0% | 0% |
| 5 | 68.75% | 6.25% | 6.25% | 0% | 6.25% |
| 9, 17, 26 | 75% | 0% | 0% | 6.25% | 6.25% |
| 12, 20, 23, 25, 27, 31–33 | 68.75% | 6.25% | 0% | 0% | 0% |
| 13, 30, 38 | 75% | 0% | 6.25% | 0% | 6.25% |
| 21 | 62.5% | 12.5% | 6.25% | 0% | 6.25% |
| 28 | 62.5% | 12.5% | 0% | 0% | 0% |
| 34 | 68.75% | 6.25% | 0% | 6.25% | 6.25% |
| **All 640** | **72.8125%** | **2.1875%** | **0.78125%** | **0.625%** | **1.40625%** |

The draw has 640 unique rows, including both sides of five pairs. Nine abstentions are the most the running cap permits. Counts assume no runtime loss failures.

## Evaluation and launch gate

Evaluate compressed `mongrel_kv_l23q8_restq4` at `checkpoint-20`, `checkpoint-30` and `adapter_final` (40). Require FA ≤23/470, correct abstentions ≥20/30, Wu ≥250/500, GenCap ≥36/40 and Locked-120 symbol and answer scores each ≥0.32. Select the highest eligible Wu score, breaking ties by fewer false abstentions. Retain the parent if none qualify.

`trial-db check --model bolt` returned **PASS** with `config_hash=66a8119af5af841fdc60dede90895cdbea59c8f2e5ff0bbe1b017b524f8b8a86`. Exact duplicate and micro-sweep flags were false. No guards fired. The database uses v8c's `stage1` SFT classification for this Stage-2 student.
