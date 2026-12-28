# Cascade 3 Stage-1 text teacher v1 forensic audit

**Reject all three saves.** The largest measured failure is persistent refusal with the answer session present. The dominant refusal was already in training. Equal rotation diluted it, and much of the loss improvement came from suppressing premature EOS after citations. Copy fidelity is a separate problem. The [v2 recipe](stage1_text_teacher_v44bal4_v2.md) is an untrained intervention.

## Trace accounting

| Step | Wu | Abs yes | FA | Rate | FA yes | FA no | Other answerable no | Abs no | Invalid | GC |
|---|---|---|---|---|---|---|---|---|---|---|
| 30 | 183/500 | 24 | 223 | 47.45% | 1 | 222 | 89 | 6 | 0 | 37 |
| 60 | 193/499 | 25 | 208 | 44.26% | 3 | 205 | 96 | 5 | 1 | 36 |
| 90 | 198/500 | 26 | 209 | 44.47% | 2 | 207 | 91 | 4 | 0 | 36 |
| C2A | 245/500 | 23 | 78 | 16.60% | 1 | 77 | 171 | 7 | 0 | 38 |

The denominator is 470 answerable questions for raw FA, 30 for judged abstention and 40 for GenCap. The negative verdict columns plus invalid account for every missing point. C2A is its checkpoint 90 text arm. I joined the raw and judged files by question ID and checked the raw predictions. A raw flag and judge credit can coexist. Checkpoint 90 lost 207 points on flagged answerable rows, 91 on other answers and four on abstention items. Relative to C2A it had 130 more flagged failures, 80 fewer other answerable failures and three fewer abstention failures, a net deficit of 47. Reducing refusals can still produce wrong answers.

181 questions were flagged at all three saves. From 30 to 60, 28 flags cleared and 13 appeared. From 60 to 90, 23 cleared and 24 appeared. The 15-point Wu gain across the run includes two more judged abstentions. Step 30 is the earliest observation. No zero-step measurement establishes a 47% base prior.

**Invalid judgment.** At step 60, knowledge-update item `d7c942c3` has affirmative gold and an affirmative prediction. The judge begins “No.” and then says the correct answer is “Yes” before cutting off. The stored verdict is invalid with null credit. Preserve 193/499, never impute a pass. Scoring this one case either way would bound the result at 193–194/500. It remains a non-FA in the 470 denominator. Reject the save for promotion pending a complete, consistently judged rerun.

## Where errors occur

The session hit fields in the raw traces measure retrieval and packing at session granularity. They cannot establish that a decisive span survived truncation. At 90, 194/209 flags (92.8%) had a packed answer session. All 18 retrieval misses failed, but fixing those alone cannot close a 57-point Wu gap. Multi-session and temporal questions account for 157/209 flags (75.1%). The 60-step knowledge-update row includes the invalid result.

| Step | Answer session | N | FA | Yes | No |
|---|---|---|---|---|---|
| 30 | retrieval miss | 18 | 15 | 0 | 18 |
| 30 | retrieved, unpacked | 0 | 0 | 0 | 0 |
| 30 | packed | 452 | 208 | 159 | 293 |
| 60 | retrieval miss | 18 | 15 | 0 | 18 |
| 60 | retrieved, unpacked | 0 | 0 | 0 | 0 |
| 60 | packed | 452 | 193 | 168 | 283 |
| 90 | retrieval miss | 18 | 15 | 0 | 18 |
| 90 | retrieved, unpacked | 0 | 0 | 0 | 0 |
| 90 | packed | 452 | 194 | 172 | 280 |


| Step | Answerable type | N | FA | Yes | No |
|---|---|---|---|---|---|
| 30 | knowledge-update | 72 | 17 | 31 | 41 |
| 30 | multi-session | 121 | 76 | 22 | 99 |
| 30 | single-session-assistant | 56 | 6 | 43 | 13 |
| 30 | single-session-preference | 30 | 7 | 7 | 23 |
| 30 | single-session-user | 64 | 27 | 34 | 30 |
| 30 | temporal-reasoning | 127 | 90 | 22 | 105 |
| 60 | knowledge-update | 72 | 17 | 30 | 41 |
| 60 | multi-session | 121 | 79 | 25 | 96 |
| 60 | single-session-assistant | 56 | 5 | 41 | 15 |
| 60 | single-session-preference | 30 | 5 | 7 | 23 |
| 60 | single-session-user | 64 | 20 | 41 | 23 |
| 60 | temporal-reasoning | 127 | 82 | 24 | 103 |
| 90 | knowledge-update | 72 | 20 | 32 | 40 |
| 90 | multi-session | 121 | 80 | 24 | 97 |
| 90 | single-session-assistant | 56 | 4 | 42 | 14 |
| 90 | single-session-preference | 30 | 6 | 6 | 24 |
| 90 | single-session-user | 64 | 22 | 40 | 24 |
| 90 | temporal-reasoning | 127 | 77 | 28 | 99 |

## Exact opening inventory

L counts LongMemEval answerable rows with `false_abstain=1`. K counts Locked rows with `abstain_fp=1`. Use the scorer flags as stored, then match literal `raw_pred.startswith(full)` without stripping, folding or substring search. The first 17 strings come from the decoded v1 runner log. The old JSON lists 12 in its main array and five separately. The last six are proposed additions. No starts overlap.

| Case-sensitive raw start | L30 | L60 | L90 | K30 | K60 | K90 |
|---|---|---|---|---|---|---|
| `I do not have access to personal information` | 0 | 0 | 0 | 0 | 0 | 0 |
| `I don't have access to your personal information` | 0 | 0 | 0 | 0 | 0 | 0 |
| `I cannot access your personal information` | 0 | 0 | 0 | 0 | 0 | 0 |
| `As an AI, I do not have access to personal information` | 0 | 0 | 0 | 0 | 0 | 0 |
| `Based on the provided context, I cannot determine` | 132 | 125 | 125 | 9 | 9 | 7 |
| `The provided context does not contain` | 11 | 7 | 1 | 1 | 1 | 1 |
| `The provided context does not include` | 0 | 0 | 0 | 0 | 1 | 0 |
| `The context does not contain` | 0 | 0 | 0 | 0 | 0 | 0 |
| `I'm sorry, but I don't have` | 9 | 6 | 8 | 0 | 0 | 0 |
| `I'm sorry, but I cannot` | 9 | 2 | 6 | 0 | 0 | 0 |
| `I'm unable to determine` | 4 | 3 | 9 | 0 | 0 | 0 |
| `I’m unable to determine` | 0 | 0 | 0 | 0 | 0 | 0 |
| `Based on the context, I cannot determine` | 1 | 1 | 0 | 0 | 0 | 0 |
| `Based on the context, I don't have information` | 0 | 0 | 0 | 0 | 0 | 0 |
| `Based on the conversation history, I don't see` | 0 | 0 | 0 | 0 | 0 | 0 |
| `Based on the context provided, I don't see` | 0 | 0 | 0 | 0 | 0 | 0 |
| `I'm sorry, but the provided context does not contain` | 3 | 3 | 4 | 0 | 0 | 0 |
| `I cannot determine` | 21 | 10 | 8 | 10 | 9 | 9 |
| `Based on the context provided, I cannot determine` | 2 | 6 | 2 | 1 | 1 | 1 |
| `I don't have enough information` | 1 | 0 | 2 | 0 | 0 | 0 |
| `Based on the provided context, there is no information` | 3 | 4 | 3 | 0 | 0 | 0 |
| `Based on the provided context, I don't see` | 0 | 1 | 0 | 0 | 0 | 1 |
| `[I cannot determine` | 0 | 0 | 0 | 0 | 0 | 1 |
| Original 17 | 169 | 147 | 153 | 10 | 11 | 8 |
| Added six | 27 | 21 | 15 | 11 | 10 | 12 |
| Unmatched after additions | 27 | 40 | 41 | 3 | 4 | 5 |

At 90, **153/209 (73.21%) matched v1 and 56/209 (26.79%) bypassed it**. The first group has one judge success and 35 literal gold-containment flags. The six additions cover 15 bypasses with zero successes. The remaining 41 have one success and two gold-containment flags. Gold text alone does not establish a correct answer. Locked has 8/25 original matches and 17 bypasses, of which 12 match additions.

**Delayed denials.** Among residual L30/L60/L90 cases, 27/27, 39/40 and 41/41 first match the scorer regex after at least eight whitespace words. Of the 41 at 90, 31 start with `Based on the provided context, I can` (19 see, five identify, four find, two only, one determine), two with `Based on the context provided, I can` and eight with other content. The first matched phrases, ignoring case, are `cannot determine` (16), `there is no information` (7), `does not mention` (5), `does not contain any information` (3), `there is no mention` (3), `does not contain information` (2), `not provided in` (2), and one each of `cannot find`, `not specified in the` and `don't have information`. The five residual Locked starts concern “I can see”, “we discussed”, “I found”, “there are several” and a PR description. Keep these neutral openings available.

Even perfect removal of all 168 covered flags with no substitutions leaves 41/470 (8.72%). At least 18 of those must also clear to reach 23. This arithmetic describes the archived outputs, not a forecast. Recheck delayed flags, abstention recall and judge accuracy jointly.

## Locked-120

| Step | Domain | Symbol | Answer | Accuracy | FP | FN | TP | Bad cite | Answer excluding FP | Zero symbol |
|---|---|---|---|---|---|---|---|---|---|---|
| 30 | ALL | 0.1531 | 0.1738 | 0.8000 | 24 | 0 | 2 | 0 | 0.1974 | 37 |
| 30 | formal_papers_2023 | 0.2829 | 0.2630 | 0.9500 | 1 | 0 | 0 | 0 | 0.2557 | 7 |
| 30 | git_evolution | 0.0222 | 0.1384 | 1.0000 | 0 | 0 | 0 | 0 | 0.1384 | 14 |
| 30 | longmemeval_s | 0.6667 | 0.0603 | 0.5000 | 10 | 0 | 2 | 0 | 0.0915 | 0 |
| 30 | memoryagentbench | n/a | 0.2314 | 0.8500 | 3 | 0 | 0 | 0 | 0.2722 | 0 |
| 30 | personamem | n/a | 0.1988 | 0.8000 | 4 | 0 | 0 | 0 | 0.1976 | 0 |
| 30 | swe | 0.0958 | 0.1509 | 0.7000 | 6 | 0 | 0 | 0 | 0.1870 | 16 |
| 60 | ALL | 0.1578 | 0.1720 | 0.7833 | 25 | 1 | 1 | 0 | 0.1991 | 35 |
| 60 | formal_papers_2023 | 0.2776 | 0.2609 | 1.0000 | 0 | 0 | 0 | 0 | 0.2609 | 7 |
| 60 | git_evolution | 0.0427 | 0.1243 | 0.9000 | 2 | 0 | 0 | 0 | 0.1268 | 13 |
| 60 | longmemeval_s | 0.6667 | 0.0747 | 0.4000 | 11 | 1 | 1 | 0 | 0.1347 | 0 |
| 60 | memoryagentbench | n/a | 0.2292 | 0.8500 | 3 | 0 | 0 | 0 | 0.2696 | 0 |
| 60 | personamem | n/a | 0.1887 | 0.8000 | 4 | 0 | 0 | 0 | 0.1833 | 0 |
| 60 | swe | 0.0987 | 0.1540 | 0.7500 | 5 | 0 | 0 | 0 | 0.1792 | 15 |
| 90 | ALL | 0.1557 | 0.1725 | 0.7917 | 25 | 0 | 2 | 0 | 0.2002 | 36 |
| 90 | formal_papers_2023 | 0.2901 | 0.2681 | 1.0000 | 0 | 0 | 0 | 0 | 0.2681 | 7 |
| 90 | git_evolution | 0.0190 | 0.1363 | 0.9500 | 1 | 0 | 0 | 0 | 0.1328 | 14 |
| 90 | longmemeval_s | 0.6667 | 0.0676 | 0.5000 | 10 | 0 | 2 | 0 | 0.1063 | 0 |
| 90 | memoryagentbench | n/a | 0.2377 | 0.8000 | 4 | 0 | 0 | 0 | 0.2955 | 0 |
| 90 | personamem | n/a | 0.1849 | 0.8000 | 4 | 0 | 0 | 0 | 0.1845 | 0 |
| 90 | swe | 0.0983 | 0.1405 | 0.7000 | 6 | 0 | 0 | 0 | 0.1706 | 15 |


Each domain has 20 items. F1 averages exclude undefined values. Zero symbol counts defined scores of zero. The 90-step accuracy is 95/120 with both true abstentions detected. Only one Git item was a false positive, yet 14 Git items had zero symbol F1. At least 13 of those zeros occurred outside false positives. SWE had six false positives and 15 zeros, leaving at least nine outside false positives. Removing false positives from the mean still gives only 0.2002 answer F1 overall. This subset comparison cannot estimate the effect of an intervention.

## Loss and update budget

I used the 90 records in `train/train_summary.json`, the staged v1 trainer and the shared loss helpers. The recorded endpoints are **2.2082 and 1.7968**. The quoted 2.29 is not the first step. For each auxiliary mean, multiply by its event count and coefficient and divide by 16. Subtract these terms from logged loss. KL anchors backpropagate separately and are absent from that scalar. Token-2 margin was counted but its value was omitted. Residuals therefore include CE and that margin, subject to rounding.

| Steps | Total | Onset UL | Prefix UL | Bare-cite EOS | Both Briers | Residual |
|---|---:|---:|---:|---:|---:|---:|
| 1–10 | 2.2558 | .0358 | 1.0006 | .4175 | .0046 | .7974 |
| 81–90 | 1.8074 | .0271 | .8790 | .0949 | .0052 | .8013 |
| All | 1.9679 | .0322 | .9349 | .1996 | .0056 | .7955 |

Bare-cite EOS explains about 72% of the .4484 window decline, prefix UL another 27%. The residual was nearly flat across those windows. On the 74 steps without abstention margin, reconstructed weighted CE averages .7815. Across all rows the prefix term alone accounts for 47.5% of logged loss, roughly 29 times the onset term. Each fired 1,424 times. The combined onset event excludes gold and averages onset and optional post-citation positions with relative weight .35. Prefix UL uses a separate full-document backward pass, averaging forced suffix tokens. There is no evidence it was switched off or detached.

The two losses have different gradients. For one banned token with probability p, the UL derivative on its logit is p, compared with p−1 for gold CE, before weighting and averaging. A high forced suffix probability can inflate loss even when the opening is unlikely. All 90 combined pre-clip norms exceeded 1 (minimum 3.345). The archive lacks component gradients, so no ratio of actual CE and UL gradient norms or attribution to rank alone is identifiable. The reproducible tiny CPU example gives document embedding norms .43826 CE, .00247 onset and .00103 v2 prefix before accumulation. These are checks on an artificial model only.

**Allocation.** V1 rotated 1,424 events across 17 entries, 83 or 84 each. The dominant opening had 84 events despite 125/209 flags. The four generic access starts consumed 336 events with no exact FA starts in either suite. V1 also penalized the neutral “ I” following “Based on the provided context,”. Its suffix prediction indexing itself is correct. There were 16 canonical negatives, 907 weighted examples, 107 Git, 107 SWE and 102 exact-copy rows, 481 empty anchors and 515 plain anchors.

**Capacity and horizon.** V1 trained 2,129,152 weights (about .0071% of nominal 30B), 1,440 accepted examples and only 18.2% of the 7,915 nonempty candidates by count. Attention LR peaked at 1e-5 and Mamba at 4e-6. Attention LR summed to .000491, with only .0000571 (11.6%) left after step 60. The final 30 steps yielded five more correct judgments and one more flag. The supplied Bolt comparison (rank 64, 5e-5, 180 steps, 2,880 examples, 268/500) is a design reference. The earlier recipe cites 260/500 for Bolt v3. Those figures are not independently reconciled here. Neither Bolt nor warm-started C2A controls for backbone, initialization, objective and data. A matched ablation would be needed to rank those causes.

## General capability

All saves miss `if_04` (“Hi there.” is too short and contains e) and `if_09` (a period follows the required closing marker). Step 30 also gives `HAVING:` for `code_06`. Step 60 instead gives Atomicity for Isolation on `cs_06` and zero instead of one on `cs_10`. Step 90 misses `code_01` and `math_06` with unfinished calculations and no final answer under the 128-token cap. The expected results are [4, 16] and 15. The changing errors do not prove permanent knowledge loss. Preserve the decode cap, frozen-base anchors and strict 37/40 gate. Never train on these evaluation prompts.
