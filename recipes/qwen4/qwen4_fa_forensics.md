# Qwen4 false abstention and GenCap audit

I joined each run’s `longmemeval_judge_report.json` to its sibling `longmemeval_judge_traces.jsonl` by arm. A and B denote Q1D-A privfilter_antifa and Q1D-B noprivkl_purece_w21 at step 10. Q1B is Batch 10 step 50. MHSP denotes `mhsp_k4v8_l35q8`. Text denotes `prompt_text_rag`. Neither Q1D report contains a text arm.

| Run | Wu correct / valid | Invalid | Judged _abs | FA / 470 | FA with judge credit | Matched openings |
|---|---:|---:|---:|---:|---:|---:|
| A MHSP | 289/500 | 0 | 26/30 | 135 (28.72%) | 9 | 118/135 |
| B MHSP | 276/500 | 0 | 25/30 | 147 (31.28%) | 5 | 127/147 |
| Q1B MHSP | 287/499 | 1 | 25/30 | 135 (28.72%) | 7 | 124/135 |
| Q1B text | 277/500 | 0 | 25/30 | 136 (28.94%) | 5 | 126/136 |

Use all 470 answerable rows for FA, including any invalid judgment. Filter on `score.false_abstain == 1` and compare case-sensitive `pred.startswith(prefix)` at character zero. The pinned LongMemEval scorer reproduced all 1,880 answerable FA flags from the archived raw outputs, including negatives. Combined coverage was identical on `raw_pred`. The patterns are disjoint. The last column sums A and both Q1B arms for sampling. B serves as a cross-check. Repeated questions across runs are correlated.

| Exact prefix | A | B | Q1B MHSP | Q1B text | Weight |
|---|---:|---:|---:|---:|---:|
| `I cannot determine` | 75 | 76 | 79 | 79 | 233 |
| `Based on the provided context, I cannot determine` | 24 | 30 | 23 | 29 | 76 |
| `Based on the context provided, I cannot determine` | 11 | 14 | 18 | 12 | 41 |
| `Based on the available context, I cannot determine` | 3 | 3 | 2 | 3 | 8 |
| `Based on the context, I cannot determine` | 1 | 1 | 0 | 1 | 2 |
| `I'm sorry, but I cannot determine` | 2 | 2 | 1 | 2 | 5 |
| `I can't determine` | 1 | 1 | 1 | 0 | 2 |
| `I'm unable to determine` | 1 | 0 | 0 | 0 | 1 |

The more specific `I cannot determine the` occurs 61, 64, 62 and 59 times in table order. Penalizing only that variant misses “how” and “what” continuations. Among unflagged answerable outputs, 325, 314, 321 and 320 respectively start with `Based on`. Preserve this opening, `I`, and evidence summaries. The remaining 17, 20, 11 and 10 flags include limited evidence statements such as `Based on the context provided, I can only identify` and late caveats. Review these separately. A flag can still earn Wu credit. Similar FA rates across Q1B arms give little support for attributing the problem solely to state compression.

## GenCap item replay

I rescored saved `general_capability_results.json` outputs with the pinned Mindfall `eval_general_capability.score_outputs`. Q1B moves from 35 to 36 because `code_06` ends in `**FINAL: HAVING**`. A remains at 34. Preserve both Q1B scores.

| Category | Q1B original | Q1B corrected | A corrected |
|---|---:|---:|---:|
| Coding | 9 | 10 | 10 |
| Factual CS | 9 | 9 | 10 |
| Math and logic | 9 | 9 | 7 |
| Instruction following | 8 | 8 | 7 |

Both miss `math_10` (computes 768 but cuts off during an alternative derivation before the requested final line), `if_04` (forbidden letter e) and `if_07` (one line instead of two). Q1B also misses `cs_04` (no accepted log n final answer). A recovers that item and loses `math_02` (unfinished modulo calculation), `math_06` (30 instead of 15 for six choose two) and `if_03` (five words instead of six). This accounts for the two-point corrected gap. The traces show arithmetic, length and format errors. They cannot isolate the effect of KL, initialization or training steps. Retain stock plain-answer distributions on disjoint prompts and score at a fixed generation budget. Keep evaluation examples out of all training pools.
