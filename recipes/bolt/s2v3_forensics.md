# Bolt E4B Stage 2 v3 | Why 56 correct answers disappeared

**Decision.** Reject step 150. Restore broad adaptation first. The strongest evidence is a large shift in where the adapter changed the model, coupled with higher training loss on both routes. V3 often emits operands or one retrieved fact without completing the requested operation. Raising the output limit would leave this behavior unaddressed.

## Paired Wu25 accounting

S is stage2_student_from_r64_v44bal4_v3, D is direct_r32_kv70_text30_v44bal4 and T is stage1_r64_text_teacher_v44bal4_v3. All are adapter_final, steps 150, 150 and 180. S and D use mixed MongrelKV. T uses prompt_text_rag. I joined longmemeval_judge_traces.jsonl to longmemeval_s_traces.jsonl by question_id, verified prediction equality and matched questions, gold, types and abstention flags across runs. Each judge report has 500 valid and zero invalid. All 500 packed_d_ids_sha256 values match per question across the three arms. The same retriever, U-shape order and 128-token ceiling apply. Each has 480 packed session hits. A session hit need not include every required fact.

S lost **92** D successes and gained **36**. Of the losses, 68 were also T successes. T won 120 against S and lost 28. D and T each succeeded alone on 24 and 52 questions respectively. All three missed 180. The 247 target needs 71 net recoveries from S or 15 from D. Copying T's behavior exactly would still miss FA and GenCap.

Loss and gain below are relative to D. The last two rows partition the same 500. Words use answer_raw_words including citations. Short means answer_word_tokens ≤3 after evaluator normalization.

| Type | N | S | D | T | Lost | Gained | Words-S/D/T | Short-S/D/T |
|---|---|---|---|---|---|---|---|---|
| knowledge-update | 78 | 32 | 37 | 44 | 13 | 8 | 7.92/18.85/21.97 | 39/10/0 |
| multi-session | 133 | 29 | 46 | 50 | 26 | 9 | 10.41/25.28/28.34 | 77/16/0 |
| single-session-assistant | 56 | 38 | 42 | 43 | 6 | 2 | 15.77/18.27/20.91 | 9/14/5 |
| single-session-preference | 30 | 6 | 14 | 14 | 8 | 0 | 30.70/40.27/48.93 | 1/0/0 |
| single-session-user | 70 | 45 | 48 | 58 | 11 | 8 | 9.93/17.84/18.19 | 35/5/1 |
| temporal-reasoning | 133 | 26 | 45 | 59 | 28 | 9 | 10.81/23.78/29.07 | 71/21/0 |
| Total | 500 | 176 | 232 | 268 | 92 | 36 | 11.88/22.95/26.52 | 232/66/6 |
| Answerable | 470 | 171 | 212 | 247 | 77 | 36 | 11.78/22.67/26.41 | 223/65/6 |
| Missing | 30 | 5 | 20 | 21 | 15 | 0 | 13.43/27.37/28.27 | 9/1/0 |

Temporal (19.55%), multi-session (21.80%) and preference (20%) explain 44 of 56 net losses. Missing-answer questions overlap those types. On answerable questions alone the losses/gains are temporal 24/9, multi 21/9, preference 8/0, update 10/8, assistant 6/2 and user 8/8. All 77 lost answerable questions have a packed hit. None are flagged false refusals. Of 92 total losses, 78 got shorter and 48 have ≤3 body words versus 7 for D on those same questions. Yet S also wins 18 times with ≤3 body words. Length alone cannot establish correctness. Among the 24 answerable temporal losses, 17 are short and 17 contain multiple citation tags. Among 21 multi-session losses, 11 are short and 10 have multiple tags. Only one of eight preference losses is short. Those tags can repeat. One S answer has zero body words (71017277, repeated citations), outside the 92. LME traces do not establish the actual stop token.

Raw totals are 5,939 / 11,475 / 13,261 words. After evaluator normalization the respective means are 9.64 / 20.13 / 23.99. The raw S deficit of 5,536 words relative to D remains 5,247 tokens after normalization.

### What the answers omit

These are paired examples, all S/D/T = 0/1/1. They illustrate failure mechanisms without assigning speculative semantic labels to all misses.

* **Combining facts.** 60036106 reports 2,000 and 10,000 separately. D gives 12,000. e831120c lists 2 and 1.5 weeks without adding them to 3.5.
* **Date arithmetic.** gpt4_4ef30696 cites 19 and 280 just like D but says 117 days. D uses consecutive January dates and gives one day. Citation overlap alone cannot establish reasoning.
* **Latest value.** 41698283 returns a 50 mm prime instead of the 70–200 mm zoom. 89941a94 says yes without the supporting road-bike fact. The latter also illustrates judge sensitivity to incomplete explanations.
* **Preference.** 505af2f5 lists seasonal flavors instead of tailoring creamer advice to milk preferences. More tokens alone cannot fix a wrong focus. S recovered no D preference errors.

### Abstention calibration

FA is 10/470 (2.13%), 49/470 (10.43%) and 33/470 (7.02%). All flagged FAs score zero. Among the other answerable rows S scores 171/460, D 212/421 and T 247/437. S converts only seven D false refusals to correct answers. The 39 fewer FAs coexist with 80 more wrong non-refusals (289 vs 209). The net answerable loss is 41.

All 15 lost missing-answer decisions go one way. S vs D gets 0/6 vs 4/6 temporal, 3/12 vs 8/12 multi, 0/6 vs 3/6 updates and 2/6 vs 5/6 user. The heuristic marks 7/18/22 abstentions on the 30 missing rows while Wu25 credits 5/20/21. On 0ddfec37_abs S discusses a related collectible before hedging about missing information. D leads with uncertainty. Judge failures include hedges as well as unsupported assertions.

## Training evidence

The pinned train_approach2_mongrel_kv_lora.py at 70fc3fb090145755c9c881dc0f1d63a71aac046c matches the inspected file. The strict parser found 12 distinct argument differences after resolving defaults. The table groups rank with alpha. Artifact locations also differ.

| Setting | S | D |
|---|---|---|
| Seed | 216 | 260 |
| CF-input | cf428 A/B | full v5, four conditions |
| Rank/alpha | 16/32 | 32/64 |
| Base-LR | 5e-6 | 5e-5 |
| Global-factor | 10 | 1 |
| L23-KV-factor | 0.25 | 1 |
| Text-mix | 0.25 (600) | 0.3125 (750) |
| Abstention-cap | 0.015 (34) | 0.030 (69) |
| Plain-base-weight | 0.1 | 0.18 |
| Teacher | T frozen | none |
| Clean-KL | 0.1 | 0 |

D draws current/override/historical/alt 71/72/70/70 vs S 133/146/0/0. This changes the counterfactual task distribution despite a shared 0.115 mix. S explicitly sets both P10b weights and Brier to zero, equivalent to D defaults. Both use fresh LoRA with alpha/r=2 and dropout 0.05, seed-specific order, 150 × 16 filled slots, AdamW, 8 warmup steps, cosine floor factor 0.1, decay 0.01, clip 1, BF16, the same FA4 bits, 2048/1024 budgets, required docs, eval packer, 0.90 U-shape, 8-block padding at 0.85 with 0.85 rank-zero probability, conflict ×2, OOD288, symbol 3.5, CF UL 0.10, no full teacher KL, base empty 0.25 and both anchor probabilities 0.35.

### Measured effective changes

For each adapter_model.safetensors pair of LoRA factors A,B I computed the combined Frobenius norm sqrt(sum 4 tr((BᵀB)(AAᵀ))) in float64 across each group. These are actual learned changes, without materializing dense matrices. Norms describe size and cannot predict a particular output.

| Group | Matrices | S-peak | D-peak | S-norm | D-norm | S/D |
|---|---|---|---|---|---|---|
| MLP | 126 | 5e-6 | 5e-5 | 0.45577 | 4.432 | 0.103 |
| Sliding | 110 | 5e-6 | 5e-5 | 0.18573 | 1.66011 | 0.112 |
| Global except L23 K/V | 20 | 5e-5 | 5e-5 | 1.7 | 0.92992 | 1.828 |
| L23 K/V | 2 | 1.25e-5 | 5e-5 | 0.06852 | 0.18264 | 0.375 |

Cumulative route means from checkpoint_summary.json and train_summary.json follow. The last-window loss can reverse the comparison at step 120.

| Step | S-KV | D-KV | S-text | D-text | S-window | D-window |
|---|---|---|---|---|---|---|
| 30 | 1.58644 | 0.83353 | 1.58456 | 0.8438 | 1.027 | 0.60569 |
| 60 | 1.0922 | 0.50689 | 1.10338 | 0.51015 | 0.41699 | 0.24606 |
| 90 | 0.86543 | 0.37758 | 0.86308 | 0.3784 | 0.47265 | 0.16604 |
| 120 | 0.72411 | 0.3067 | 0.70768 | 0.3072 | 0.18737 | 0.32228 |
| 150 | 0.64497 | 0.26188 | 0.6237 | 0.25648 | 0.37238 | 0.02836 |

The text gap persists without privileged KL on that route. CPU replay of S found 396 w21 temporal and multi-session targets totaling 11,572 whitespace words (29.22 each), none with ≤3 body words by the trainer helper. The training set did contain worked answers. Broad underlearning and weaker shared reading are more plausible than missing examples. The rank, optimizer, route, cap, seed, CF selection and auxiliary objectives changed together. These runs cannot identify a separate causal effect for any one knob.

### Trainer audit by source line

* **2558–2639, 7693–7700, 7863–65.** Layer 23 K/V enters a separate group first. The factors multiply once, 5e-6 × 10 × 0.25. The scheduler preserves each scale. The reported 44 global tensors include the scaled subset. D's zero means no special group. The much smaller ordinary rate reaches 236 of 258 matrices. No double scaling was found.
* **7410–7456, 7666–74, 8414–8496, 8640–78.** Teacher selection switches adapters under no_grad and restores the student. Only answerable KV rows with required IDs and usable clean support qualify. Raw required blocks precede fallback to pre-reorder evidence. The teacher sees gold history, not a free-running answer. S used 1,463 of 1,465 candidates, two CE fallbacks and 3,995 reported removed distractors. About 39% of kept rows never got factual KL. The teacher cannot directly transfer abstention policy or its preferred stopping behavior through this term.
* **4287–4467.** Aligned next-token KL(T‖S) at temperature 1 skips recognized leading cites and EOS targets. Row checks reject nonfinite teacher NLL, NLL above 3 or over student by more than 1. Tolerance zero masks worse teacher tokens. Symbol weights share the full CE denominator. No short-body divisor bug was found. Mean 0.373620 is a mean of step means, around 0.03736 weighted on applicable examples before accumulation. An EOS class can still receive gradient at body positions. Counting applications cannot measure retained token mass.
* **172–199, 8790–98, 9278–9331.** Weight 0.35 penalizes EOS immediately after the last leading citation when at least four stripped characters follow. Shorter tails can enter the separate 0.30 synthetic-prefix branch on answerable rows. This is a character threshold. S counted 1,794 direct plus 114 synthetic (167 draws), D 1,771 plus 109. The counter already includes synthetic applications. This can discourage citation-only stops, without rewarding completed arithmetic. It does not penalize later EOS.
* **9334–9390, 9598–9645, 9744–82, 9811–18.** Both use 0.15/0.75 refusal-prefix UL including access phrases, skipping the initial token and abstention rows. S applied it 1,794 times vs 1,755 for D. Auxiliary backward passes share final division by valid count before clipping. There is no extra 16× scaling. Separate backwards are absent from reported main loss. The lower cap dropped 198 vs 53 of 339 missing examples and runtime skipped 7 vs 10. The refusal pressure per retained missing example was roughly twice as high. Application counts measure exposure only.

## GenCap | deterministic misses

Cells show final values or word counts. Both five-word sentences from S and D read “Birds fly above green trees.” T gave “Sun shines bright today now.” All three greetings were “Hi pal”.

| Item | Required | S | D | T |
|---|---|---|---|---|
| code_01 | [4, 16] | [4] | pass | pass |
| code_03 | fdb | edcba | fedcba | fedcba |
| math_09 | 210 | pass | 190 | 190 |
| math_10 | 768 | 256 | pass | pass |
| if_03 | 6 words | 5 | 5 | 5 |
| if_04 | ≥3, no e/E | 2 | 2 | 2 |
| cs_10 | 1 | 0 | 0 | 0 |

S loses list completeness and exponent subtraction while recovering the integer sum. Four shared failures leave no spare misses at 36/40. Smaller rank and nominal LR did not preserve the prior. Global peak was unchanged and the effective non-donor global norm was larger. Plain base pressure dropped from 0.18 to 0.10 despite 849 vs 825 applications. Plain KL rose from 0.015391 to 0.034651 and empty KL from 0.078020 to 0.092599 (725 vs 695). These support drift, without proving which update caused an individual miss. Do not train on these items.

## Locked-120 | same retained IDs on every pair

Each domain has 20 queries. Symbol means exclude nulls. Raw and canonical scores agree on all rows even though citation cleanup edited five S and one D predictions. Widths are whitespace words. FP counts are false abstentions.

| Domain | Symbols | S-sym | S-ans | D-sym | D-ans | Width-S/D | FP-S/D |
|---|---|---|---|---|---|---|---|
| formal | 20 | 0.3778 | 0.3975 | 0.3097 | 0.3372 | 45.6/48.2 | 0/0 |
| git | 15 | 0.1694 | 0.2752 | 0.2383 | 0.3289 | 25.1/41.6 | 0/0 |
| longmemeval | 1 | 0.0000 | 0.1863 | 0.6667 | 0.1905 | 9.8/20.8 | 0/3 |
| memoryagentbench | 0 | NA | 0.3182 | NA | 0.2729 | 71.0/54.5 | 0/0 |
| personamem | 0 | NA | 0.1920 | NA | 0.2316 | 40.0/40.5 | 0/0 |
| swe | 20 | 0.0598 | 0.1001 | 0.0541 | 0.0921 | 25.1/20.4 | 0/0 |

S totals 0.2017/0.2449 vs D 0.2057/0.2422 (56 symbol and 120 answer scores). Formal gains are concentrated. IDs 6, 11 and 13 contribute about 1.134 of the 1.206 summed answer-F1 gain. All 20 formal prompts were truncated on both sides. Git loses both metrics alongside shorter answers. SWE remains poor despite a small gain. LME symbol zero is one observation. The supplied T headline 0.2323/0.2379 lacks paired Locked traces in its adapter_final evaluation directory.

D Suite 1 passed P5.7 on gated arms 2 and 3 with strict swaps 0.95/0.90 and 0.95/0.92 respectively (same/OOD). Arm 4 passed and unguarded arm 1 failed. No S Suite 1 result was present. Keep the gates independent of language quality.

## What would change the diagnosis

Compare v4 to D at steps 30, 60 and 90 using cumulative route means. If text loss stays near S despite restoring uniform rates, inspect the actual optimizer groups and student adapter selection before adding steps. If losses approach D but the answerable temporal and multi-session gaps persist, prioritize evidence use and arithmetic over extra EOS pressure. A teacher-specific causal claim requires a matched v4 control with the teacher removed and privileged weight zero, keeping seed, pairs, cap and routes fixed. The existing direct run cannot provide that comparison.

## Question ledger

Sorted IDs join to the original files. Bits are S/D/T Wu25 successes. Words and heuristic abstention flags follow the same order. Hit records the S packed session indicator. Raw prompts and private responses are omitted.

| ID | Type | Missing | Bits | Words | Abstained | Hit |
|---|---|---|---|---|---|---|
| 001be529 | single-session-user | 0 | 111 | 4/15/15 | 000 | 1 |
| 00ca467f | multi-session | 0 | 111 | 3/26/10 | 000 | 1 |
| 0100672e | multi-session | 0 | 011 | 6/21/18 | 000 | 1 |
| 01493427 | knowledge-update | 0 | 111 | 2/16/17 | 000 | 1 |
| 031748ae | knowledge-update | 0 | 001 | 18/40/26 | 000 | 1 |
| 031748ae_abs | knowledge-update | 1 | 000 | 18/23/23 | 000 | 1 |
| 06878be2 | single-session-preference | 0 | 000 | 24/33/62 | 000 | 1 |
| 06db6396 | knowledge-update | 0 | 110 | 3/4/21 | 000 | 1 |
| 06f04340 | single-session-preference | 0 | 000 | 34/23/55 | 000 | 1 |
| 07741c44 | knowledge-update | 0 | 000 | 12/19/30 | 000 | 1 |
| 07741c45 | knowledge-update | 0 | 000 | 5/28/13 | 010 | 1 |
| 078150f1 | multi-session | 0 | 111 | 14/26/27 | 000 | 1 |
| 07b6f563 | single-session-preference | 0 | 111 | 23/48/48 | 000 | 1 |
| 0862e8bf | single-session-user | 0 | 111 | 2/8/16 | 000 | 1 |
| 0862e8bf_abs | single-session-user | 1 | 111 | 8/23/8 | 111 | 0 |
| 08e075c7 | knowledge-update | 0 | 111 | 3/3/23 | 000 | 1 |
| 08f4fc43 | temporal-reasoning | 0 | 001 | 4/28/30 | 000 | 1 |
| 0977f2af | knowledge-update | 0 | 000 | 20/17/34 | 000 | 1 |
| 099778bb | multi-session | 0 | 000 | 44/34/41 | 011 | 1 |
| 09ba9854 | multi-session | 0 | 011 | 8/38/46 | 000 | 1 |
| 09ba9854_abs | multi-session | 1 | 000 | 2/17/31 | 000 | 1 |
| 09d032c9 | single-session-preference | 0 | 000 | 20/70/33 | 000 | 0 |
| 0a34ad58 | single-session-preference | 0 | 011 | 57/52/72 | 000 | 1 |
| 0a995998 | multi-session | 0 | 000 | 16/31/26 | 000 | 1 |
| 0bb5a684 | temporal-reasoning | 0 | 011 | 4/21/31 | 000 | 1 |
| 0bc8ad92 | temporal-reasoning | 0 | 011 | 4/22/22 | 000 | 1 |
| 0bc8ad93 | temporal-reasoning | 0 | 000 | 13/16/15 | 000 | 1 |
| 0db4c65d | temporal-reasoning | 0 | 000 | 4/18/34 | 000 | 1 |
| 0ddfec37 | knowledge-update | 0 | 110 | 15/28/30 | 000 | 1 |
| 0ddfec37_abs | knowledge-update | 1 | 011 | 30/28/34 | 101 | 1 |
| 0e4e4c46 | knowledge-update | 0 | 000 | 14/14/13 | 000 | 1 |
| 0e5e2d1a | single-session-assistant | 0 | 111 | 16/17/26 | 000 | 1 |
| 0ea62687 | multi-session | 0 | 111 | 6/40/46 | 000 | 1 |
| 0edc2aef | single-session-preference | 0 | 000 | 34/33/44 | 011 | 1 |
| 0f05491a | knowledge-update | 0 | 000 | 3/20/22 | 000 | 1 |
| 10d9b85a | multi-session | 0 | 000 | 4/19/11 | 000 | 1 |
| 10e09553 | knowledge-update | 0 | 100 | 16/41/24 | 000 | 1 |
| 118b2229 | single-session-user | 0 | 011 | 10/20/31 | 000 | 1 |
| 1192316e | multi-session | 0 | 000 | 10/31/45 | 000 | 1 |
| 129d1232 | multi-session | 0 | 000 | 4/7/26 | 000 | 1 |
| 1568498a | single-session-assistant | 0 | 100 | 5/3/15 | 000 | 1 |
| 15745da0 | single-session-user | 0 | 111 | 3/25/12 | 000 | 1 |
| 15745da0_abs | single-session-user | 1 | 010 | 28/27/22 | 000 | 1 |
| 157a136e | multi-session | 0 | 000 | 23/24/21 | 100 | 1 |
| 16c90bf4 | single-session-assistant | 0 | 011 | 12/19/22 | 000 | 1 |
| 184da446 | knowledge-update | 0 | 111 | 14/22/47 | 000 | 1 |
| 18bc8abd | knowledge-update | 0 | 111 | 6/19/6 | 000 | 1 |
| 18dcd5a5 | single-session-assistant | 0 | 111 | 14/16/16 | 000 | 1 |
| 1903aded | single-session-assistant | 0 | 011 | 5/3/18 | 000 | 1 |
| 195a1a1b | single-session-preference | 0 | 011 | 25/43/37 | 000 | 1 |
| 19b5f2b3 | single-session-user | 0 | 111 | 8/14/17 | 000 | 1 |
| 19b5f2b3_abs | single-session-user | 1 | 001 | 7/28/29 | 000 | 1 |
| 1a1907b4 | single-session-preference | 0 | 011 | 41/31/49 | 000 | 1 |
| 1a8a66a6 | multi-session | 0 | 100 | 3/24/28 | 000 | 1 |
| 1b9b7252 | single-session-assistant | 0 | 111 | 17/2/19 | 000 | 1 |
| 1c0ddc50 | single-session-preference | 0 | 000 | 21/31/33 | 000 | 0 |
| 1c549ce4 | multi-session | 0 | 101 | 3/33/20 | 010 | 1 |
| 1cea1afa | knowledge-update | 0 | 100 | 3/7/22 | 000 | 1 |
| 1d4da289 | single-session-assistant | 0 | 111 | 11/13/13 | 000 | 1 |
| 1d4e3b97 | single-session-preference | 0 | 111 | 30/34/39 | 000 | 1 |
| 1da05512 | single-session-preference | 0 | 011 | 33/65/62 | 000 | 1 |
| 1de5cff2 | single-session-assistant | 0 | 111 | 15/16/16 | 000 | 1 |
| 1e043500 | single-session-user | 0 | 100 | 9/29/27 | 011 | 1 |
| 1f2b8d4f | multi-session | 0 | 111 | 24/47/33 | 000 | 1 |
| 1faac195 | single-session-user | 0 | 000 | 14/24/21 | 011 | 0 |
| 2133c1b5 | knowledge-update | 0 | 110 | 12/14/28 | 000 | 1 |
| 2133c1b5_abs | knowledge-update | 1 | 011 | 3/24/39 | 011 | 1 |
| 21436231 | single-session-user | 0 | 111 | 13/16/16 | 000 | 1 |
| 21d02d0d | multi-session | 0 | 001 | 12/24/28 | 000 | 1 |
| 22d2cb42 | knowledge-update | 0 | 001 | 6/12/16 | 000 | 1 |
| 2311e44b | multi-session | 0 | 000 | 21/53/35 | 000 | 1 |
| 2311e44b_abs | multi-session | 1 | 111 | 44/41/31 | 111 | 1 |
| 2318644b | multi-session | 0 | 001 | 5/4/27 | 000 | 1 |
| 25e5aa4f | single-session-user | 0 | 001 | 2/30/13 | 010 | 1 |
| 2698e78f | knowledge-update | 0 | 111 | 6/13/22 | 000 | 1 |
| 2698e78f_abs | knowledge-update | 1 | 001 | 10/25/19 | 011 | 1 |
| 26bdc477 | knowledge-update | 0 | 100 | 3/24/29 | 000 | 1 |
| 27016adc | multi-session | 0 | 001 | 77/37/28 | 100 | 1 |
| 2788b940 | multi-session | 0 | 010 | 12/44/17 | 000 | 1 |
| 28bcfaac | single-session-assistant | 0 | 111 | 2/2/2 | 000 | 1 |
| 28dc39ac | multi-session | 0 | 000 | 5/5/50 | 000 | 1 |
| 29f2956b | single-session-user | 0 | 011 | 11/25/20 | 000 | 1 |
| 29f2956b_abs | single-session-user | 1 | 111 | 24/28/31 | 111 | 1 |
| 2a1811e2 | temporal-reasoning | 0 | 000 | 4/32/21 | 000 | 1 |
| 2b8f3739 | multi-session | 0 | 000 | 7/4/17 | 000 | 1 |
| 2bf43736 | single-session-assistant | 0 | 111 | 17/21/39 | 000 | 1 |
| 2c63a862 | temporal-reasoning | 0 | 000 | 4/30/30 | 000 | 1 |
| 2ce6a0f2 | multi-session | 0 | 000 | 3/34/25 | 000 | 1 |
| 2e6d26dc | multi-session | 0 | 011 | 8/39/43 | 000 | 1 |
| 2ebe6c90 | temporal-reasoning | 0 | 101 | 26/30/29 | 010 | 1 |
| 2ebe6c92 | temporal-reasoning | 0 | 010 | 7/33/27 | 000 | 1 |
| 311778f1 | single-session-user | 0 | 111 | 3/13/13 | 000 | 1 |
| 32260d93 | single-session-preference | 0 | 000 | 20/41/31 | 000 | 0 |
| 3249768e | single-session-assistant | 0 | 001 | 16/24/27 | 000 | 1 |
| 352ab8bd | single-session-assistant | 0 | 111 | 17/33/19 | 000 | 1 |
| 35a27287 | single-session-preference | 0 | 000 | 19/45/37 | 010 | 1 |
| 36580ce8 | single-session-user | 0 | 111 | 2/2/2 | 000 | 1 |
| 36b9f61e | multi-session | 0 | 000 | 3/27/26 | 000 | 1 |
| 370a8ff4 | temporal-reasoning | 0 | 010 | 4/29/31 | 000 | 1 |
| 37d43f65 | single-session-user | 0 | 111 | 2/12/9 | 000 | 1 |
| 37f165cf | multi-session | 0 | 000 | 15/36/21 | 010 | 1 |
| 38146c39 | single-session-preference | 0 | 011 | 42/37/24 | 000 | 1 |
| 3a704032 | multi-session | 0 | 000 | 4/45/49 | 000 | 1 |
| 3b6f954b | single-session-user | 0 | 011 | 4/11/16 | 000 | 1 |
| 3ba21379 | knowledge-update | 0 | 000 | 5/18/17 | 000 | 1 |
| 3c1045c8 | multi-session | 0 | 000 | 5/11/33 | 000 | 1 |
| 3d86fd0a | single-session-user | 0 | 111 | 11/16/13 | 000 | 1 |
| 3e321797 | single-session-assistant | 0 | 111 | 15/27/18 | 000 | 1 |
| 3f1e9474 | single-session-user | 0 | 111 | 2/14/11 | 000 | 1 |
| 3fdac837 | multi-session | 0 | 000 | 4/25/21 | 000 | 1 |
| 3fe836c9 | multi-session | 0 | 101 | 6/3/21 | 000 | 1 |
| 4100d0a0 | single-session-user | 0 | 111 | 7/23/17 | 000 | 1 |
| 41275add | single-session-assistant | 0 | 001 | 2/2/30 | 000 | 1 |
| 41698283 | knowledge-update | 0 | 011 | 5/15/15 | 000 | 1 |
| 42ec0761 | knowledge-update | 0 | 111 | 21/19/12 | 000 | 1 |
| 4388e9dd | single-session-assistant | 0 | 111 | 9/24/18 | 000 | 1 |
| 45dc21b6 | knowledge-update | 0 | 011 | 9/9/10 | 000 | 1 |
| 46a3abf7 | multi-session | 0 | 101 | 4/23/31 | 000 | 1 |
| 488d3006 | single-session-assistant | 0 | 111 | 19/2/2 | 000 | 1 |
| 4adc0475 | multi-session | 0 | 001 | 7/4/23 | 000 | 1 |
| 4b24c848 | knowledge-update | 0 | 101 | 10/21/29 | 000 | 1 |
| 4baee567 | single-session-assistant | 0 | 111 | 26/31/37 | 000 | 1 |
| 4bc144e2 | multi-session | 0 | 111 | 10/3/23 | 000 | 1 |
| 4c36ccef | single-session-assistant | 0 | 111 | 2/16/19 | 000 | 1 |
| 4d6b87c8 | knowledge-update | 0 | 111 | 3/12/12 | 000 | 1 |
| 4dfccbf7 | temporal-reasoning | 0 | 000 | 4/4/31 | 000 | 1 |
| 4dfccbf8 | temporal-reasoning | 0 | 000 | 21/68/52 | 111 | 0 |
| 4f54b7c9 | multi-session | 0 | 000 | 3/33/28 | 000 | 1 |
| 4fd1909e | single-session-user | 0 | 101 | 3/17/15 | 000 | 1 |
| 5025383b | multi-session | 0 | 000 | 9/3/13 | 000 | 1 |
| 505af2f5 | single-session-preference | 0 | 011 | 31/49/59 | 000 | 1 |
| 50635ada | knowledge-update | 0 | 001 | 10/29/57 | 000 | 1 |
| 51a45a95 | single-session-user | 0 | 000 | 3/15/13 | 000 | 1 |
| 51b23612 | single-session-assistant | 0 | 011 | 17/18/18 | 000 | 1 |
| 51c32626 | multi-session | 0 | 110 | 3/16/20 | 000 | 1 |
| 54026fce | single-session-preference | 0 | 111 | 21/31/92 | 000 | 1 |
| 545bd2b5 | single-session-user | 0 | 111 | 3/3/21 | 000 | 1 |
| 55241a1f | multi-session | 0 | 000 | 18/36/48 | 000 | 1 |
| 561fabcd | single-session-assistant | 0 | 000 | 12/40/48 | 000 | 1 |
| 577d4d32 | single-session-user | 0 | 000 | 63/25/45 | 010 | 0 |
| 57f827a0 | single-session-preference | 0 | 001 | 62/49/41 | 000 | 1 |
| 5809eb10 | single-session-assistant | 0 | 000 | 37/26/34 | 111 | 1 |
| 5831f84d | knowledge-update | 0 | 111 | 6/6/14 | 000 | 1 |
| 58470ed2 | single-session-assistant | 0 | 111 | 22/24/24 | 000 | 1 |
| 58bf7951 | single-session-user | 0 | 101 | 4/24/16 | 000 | 1 |
| 58ef2f1c | single-session-user | 0 | 000 | 15/37/37 | 010 | 1 |
| 59524333 | knowledge-update | 0 | 000 | 15/23/26 | 000 | 1 |
| 5a4f22c0 | knowledge-update | 0 | 000 | 2/9/9 | 000 | 1 |
| 5a7937c8 | multi-session | 0 | 010 | 4/5/34 | 000 | 1 |
| 5c40ec5b | knowledge-update | 0 | 111 | 3/11/23 | 000 | 1 |
| 5d3d2817 | single-session-user | 0 | 000 | 7/25/45 | 011 | 0 |
| 5e1b23de | temporal-reasoning | 0 | 100 | 4/24/41 | 001 | 1 |
| 60036106 | multi-session | 0 | 011 | 7/28/40 | 000 | 1 |
| 60159905 | multi-session | 0 | 000 | 3/35/18 | 010 | 1 |
| 603deb26 | knowledge-update | 0 | 110 | 4/20/43 | 000 | 1 |
| 60472f9c | multi-session | 0 | 111 | 3/24/31 | 000 | 1 |
| 6071bd76 | knowledge-update | 0 | 011 | 11/45/45 | 000 | 1 |
| 60bf93ed | multi-session | 0 | 111 | 4/4/23 | 000 | 1 |
| 60bf93ed_abs | multi-session | 1 | 010 | 3/30/23 | 011 | 1 |
| 60d45044 | single-session-user | 0 | 011 | 4/14/16 | 000 | 1 |
| 618f13b2 | knowledge-update | 0 | 100 | 4/4/17 | 000 | 1 |
| 61f8c8f8 | multi-session | 0 | 010 | 5/4/21 | 000 | 1 |
| 6222b6eb | single-session-assistant | 0 | 111 | 17/17/19 | 000 | 1 |
| 6456829e | multi-session | 0 | 000 | 4/21/16 | 000 | 1 |
| 6456829e_abs | multi-session | 1 | 001 | 7/18/20 | 001 | 1 |
| 65240037 | single-session-assistant | 0 | 111 | 26/26/17 | 000 | 1 |
| 6613b389 | temporal-reasoning | 0 | 001 | 9/4/24 | 000 | 1 |
| 66f24dbb | single-session-user | 0 | 000 | 11/20/17 | 000 | 1 |
| 67e0d0f2 | multi-session | 0 | 000 | 7/27/44 | 011 | 1 |
| 681a1674 | multi-session | 0 | 110 | 3/15/32 | 000 | 1 |
| 69fee5aa | knowledge-update | 0 | 000 | 3/9/12 | 000 | 1 |
| 6a1eabeb | knowledge-update | 0 | 000 | 3/14/14 | 000 | 1 |
| 6a27ffc2 | knowledge-update | 0 | 001 | 3/3/21 | 000 | 1 |
| 6ade9755 | single-session-user | 0 | 001 | 15/32/32 | 000 | 1 |
| 6ae235be | single-session-assistant | 0 | 000 | 13/16/21 | 000 | 1 |
| 6aeb4375 | knowledge-update | 0 | 110 | 3/8/24 | 000 | 1 |
| 6aeb4375_abs | knowledge-update | 1 | 011 | 11/40/33 | 011 | 1 |
| 6b168ec8 | single-session-user | 0 | 111 | 5/7/10 | 000 | 1 |
| 6b7dfb22 | single-session-preference | 0 | 000 | 26/37/68 | 000 | 1 |
| 6c49646a | multi-session | 0 | 000 | 18/34/14 | 000 | 1 |
| 6cb6f249 | multi-session | 0 | 000 | 15/7/10 | 000 | 1 |
| 6d550036 | multi-session | 0 | 000 | 9/37/20 | 000 | 0 |
| 6e984301 | temporal-reasoning | 0 | 000 | 4/4/39 | 000 | 1 |
| 6e984302 | temporal-reasoning | 0 | 000 | 7/24/34 | 010 | 1 |
| 6f9b354f | single-session-user | 0 | 001 | 3/12/18 | 000 | 1 |
| 7024f17c | multi-session | 0 | 000 | 18/33/20 | 110 | 1 |
| 70b3e69b | single-session-assistant | 0 | 111 | 3/33/3 | 000 | 1 |
| 71017276 | temporal-reasoning | 0 | 011 | 4/26/26 | 000 | 1 |
| 71017277 | temporal-reasoning | 0 | 000 | 19/27/36 | 011 | 0 |
| 71315a70 | knowledge-update | 0 | 101 | 4/12/13 | 000 | 1 |
| 7161e7e2 | single-session-assistant | 0 | 111 | 14/14/27 | 000 | 1 |
| 71a3fd6b | single-session-assistant | 0 | 101 | 10/17/22 | 000 | 1 |
| 720133ac | multi-session | 0 | 111 | 3/3/31 | 000 | 1 |
| 726462e0 | single-session-user | 0 | 111 | 17/19/19 | 000 | 1 |
| 72e3ee87 | knowledge-update | 0 | 111 | 3/12/12 | 000 | 1 |
| 73d42213 | multi-session | 0 | 000 | 44/29/38 | 011 | 1 |
| 7401057b | knowledge-update | 0 | 000 | 21/46/26 | 010 | 1 |
| 7405e8b1 | multi-session | 0 | 111 | 3/23/39 | 000 | 1 |
| 7527f7e2 | single-session-user | 0 | 111 | 2/10/14 | 000 | 1 |
| 75499fd8 | single-session-user | 0 | 000 | 13/18/27 | 111 | 1 |
| 75832dbd | single-session-preference | 0 | 000 | 27/26/51 | 010 | 0 |
| 75f70248 | single-session-preference | 0 | 000 | 21/34/37 | 000 | 1 |
| 76d63226 | single-session-user | 0 | 101 | 7/23/13 | 000 | 1 |
| 778164c6 | single-session-assistant | 0 | 000 | 30/36/3 | 010 | 1 |
| 77eafa52 | multi-session | 0 | 010 | 22/27/36 | 000 | 1 |
| 7a87bd0c | knowledge-update | 0 | 111 | 3/17/20 | 000 | 1 |
| 7a8d0b71 | single-session-assistant | 0 | 111 | 7/18/18 | 000 | 1 |
| 7e00a6cb | single-session-assistant | 0 | 111 | 4/4/19 | 000 | 1 |
| 7e974930 | knowledge-update | 0 | 001 | 2/18/17 | 000 | 1 |
| 8077ef71 | temporal-reasoning | 0 | 001 | 4/23/18 | 000 | 1 |
| 80ec1f4f | multi-session | 0 | 000 | 4/32/23 | 000 | 1 |
| 80ec1f4f_abs | multi-session | 1 | 011 | 4/35/33 | 001 | 1 |
| 81507db6 | multi-session | 0 | 000 | 11/11/33 | 000 | 1 |
| 830ce83f | knowledge-update | 0 | 000 | 2/7/7 | 000 | 1 |
| 8464fc84 | single-session-assistant | 0 | 011 | 4/2/15 | 000 | 1 |
| 852ce960 | knowledge-update | 0 | 111 | 2/11/15 | 000 | 1 |
| 853b0a1d | single-session-user | 0 | 101 | 80/27/22 | 000 | 1 |
| 8550ddae | single-session-user | 0 | 111 | 5/11/17 | 000 | 1 |
| 85fa3a3f | multi-session | 0 | 011 | 2/37/43 | 000 | 1 |
| 86b68151 | single-session-user | 0 | 111 | 2/9/10 | 000 | 1 |
| 86f00804 | single-session-user | 0 | 000 | 13/21/19 | 011 | 1 |
| 8752c811 | single-session-assistant | 0 | 000 | 9/18/14 | 000 | 1 |
| 87f22b4a | multi-session | 0 | 011 | 10/18/23 | 000 | 1 |
| 88432d0a | multi-session | 0 | 000 | 4/23/59 | 000 | 1 |
| 88432d0a_abs | multi-session | 1 | 111 | 36/41/51 | 111 | 1 |
| 89527b6b | single-session-assistant | 0 | 000 | 8/24/27 | 011 | 1 |
| 8979f9ec | multi-session | 0 | 111 | 7/23/23 | 000 | 1 |
| 89941a93 | knowledge-update | 0 | 011 | 6/24/27 | 000 | 1 |
| 89941a94 | knowledge-update | 0 | 011 | 2/8/23 | 000 | 1 |
| 8a137a7f | single-session-user | 0 | 011 | 4/21/14 | 000 | 1 |
| 8a2466db | single-session-preference | 0 | 001 | 21/47/67 | 000 | 1 |
| 8aef76bc | single-session-assistant | 0 | 111 | 16/14/17 | 000 | 1 |
| 8b9d4367 | single-session-assistant | 0 | 111 | 3/3/18 | 000 | 1 |
| 8c18457d | temporal-reasoning | 0 | 001 | 4/4/31 | 000 | 1 |
| 8cf4d046 | multi-session | 0 | 001 | 13/3/25 | 000 | 1 |
| 8cf51dda | single-session-assistant | 0 | 111 | 59/59/72 | 000 | 1 |
| 8e91e7d9 | multi-session | 0 | 000 | 11/26/8 | 011 | 0 |
| 8e9d538c | single-session-user | 0 | 111 | 3/11/11 | 000 | 1 |
| 8ebdbe50 | single-session-user | 0 | 100 | 15/28/26 | 011 | 1 |
| 8fb83627 | knowledge-update | 0 | 001 | 9/32/18 | 000 | 1 |
| 91b15a6e | multi-session | 0 | 001 | 2/3/33 | 000 | 1 |
| 92a0aa75 | multi-session | 0 | 000 | 4/22/26 | 010 | 0 |
| 945e3d21 | knowledge-update | 0 | 010 | 8/19/18 | 000 | 1 |
| 94f70d80 | single-session-user | 0 | 111 | 3/10/13 | 000 | 1 |
| 95228167 | single-session-preference | 0 | 110 | 64/39/60 | 000 | 1 |
| 95bcc1c8 | single-session-user | 0 | 111 | 4/14/14 | 000 | 1 |
| 982b5123 | temporal-reasoning | 0 | 000 | 87/18/23 | 000 | 1 |
| 982b5123_abs | temporal-reasoning | 1 | 011 | 5/20/21 | 011 | 1 |
| 993da5e2 | temporal-reasoning | 0 | 000 | 4/4/32 | 000 | 1 |
| 9a707b81 | temporal-reasoning | 0 | 000 | 4/35/32 | 000 | 1 |
| 9a707b82 | temporal-reasoning | 0 | 000 | 22/19/30 | 000 | 1 |
| 9aaed6a3 | multi-session | 0 | 011 | 2/28/34 | 000 | 1 |
| 9bbe84a2 | knowledge-update | 0 | 111 | 17/14/14 | 000 | 1 |
| 9d25d4e0 | multi-session | 0 | 000 | 4/43/41 | 000 | 1 |
| 9ea5eabc | knowledge-update | 0 | 000 | 7/13/13 | 000 | 1 |
| 9ee3ecd6 | multi-session | 0 | 010 | 3/26/15 | 000 | 1 |
| a06e4cfe | single-session-user | 0 | 111 | 31/24/19 | 000 | 1 |
| a08a253f | multi-session | 0 | 000 | 3/25/20 | 000 | 1 |
| a11281a2 | multi-session | 0 | 000 | 37/19/21 | 000 | 1 |
| a1cc6108 | multi-session | 0 | 000 | 6/25/26 | 001 | 1 |
| a1eacc2a | knowledge-update | 0 | 111 | 10/17/22 | 000 | 1 |
| a2f3aa27 | knowledge-update | 0 | 000 | 3/3/19 | 000 | 1 |
| a3045048 | temporal-reasoning | 0 | 000 | 4/34/30 | 000 | 1 |
| a3332713 | multi-session | 0 | 011 | 2/25/25 | 000 | 1 |
| a346bb18 | multi-session | 0 | 011 | 30/27/31 | 000 | 1 |
| a3838d2b | temporal-reasoning | 0 | 000 | 3/66/40 | 000 | 1 |
| a40e080f | single-session-assistant | 0 | 000 | 16/28/22 | 000 | 1 |
| a4996e51 | multi-session | 0 | 111 | 9/21/33 | 000 | 1 |
| a82c026e | single-session-user | 0 | 000 | 4/27/22 | 011 | 1 |
| a89d7624 | single-session-preference | 0 | 000 | 19/32/49 | 000 | 1 |
| a96c20ee | multi-session | 0 | 100 | 3/25/28 | 000 | 1 |
| a96c20ee_abs | multi-session | 1 | 011 | 4/29/32 | 001 | 1 |
| a9f6b44c | multi-session | 0 | 010 | 4/30/30 | 000 | 1 |
| aae3761f | multi-session | 0 | 000 | 5/33/36 | 000 | 1 |
| ac031881 | single-session-assistant | 0 | 010 | 27/33/32 | 000 | 1 |
| ad7109d1 | single-session-user | 0 | 111 | 3/11/14 | 000 | 1 |
| af082822 | temporal-reasoning | 0 | 000 | 4/26/28 | 000 | 1 |
| af8d2e46 | single-session-user | 0 | 001 | 8/31/14 | 000 | 1 |
| afdc33df | single-session-preference | 0 | 001 | 46/52/40 | 000 | 1 |
| affe2881 | knowledge-update | 0 | 000 | 3/15/15 | 000 | 1 |
| b01defab | knowledge-update | 0 | 000 | 3/57/31 | 000 | 1 |
| b0479f84 | single-session-preference | 0 | 010 | 19/27/46 | 000 | 1 |
| b29f3365 | temporal-reasoning | 0 | 011 | 4/36/40 | 000 | 1 |
| b320f3f8 | single-session-user | 0 | 111 | 7/19/17 | 000 | 1 |
| b3c15d39 | multi-session | 0 | 001 | 4/4/22 | 000 | 1 |
| b46e15ed | temporal-reasoning | 0 | 000 | 4/34/28 | 000 | 1 |
| b46e15ee | temporal-reasoning | 0 | 010 | 25/30/17 | 000 | 1 |
| b5ef892d | multi-session | 0 | 000 | 4/27/24 | 000 | 1 |
| b6019101 | knowledge-update | 0 | 111 | 4/13/21 | 000 | 1 |
| b6025781 | single-session-preference | 0 | 111 | 15/40/53 | 000 | 1 |
| b759caee | single-session-assistant | 0 | 000 | 24/24/32 | 011 | 1 |
| b86304ba | single-session-user | 0 | 101 | 13/32/53 | 010 | 1 |
| b9cfe692 | temporal-reasoning | 0 | 001 | 4/37/41 | 000 | 1 |
| ba358f49 | multi-session | 0 | 000 | 29/22/24 | 000 | 1 |
| ba358f49_abs | multi-session | 1 | 110 | 14/28/22 | 111 | 1 |
| ba61f0b9 | knowledge-update | 0 | 000 | 3/13/17 | 000 | 1 |
| bb7c3b45 | multi-session | 0 | 011 | 2/19/23 | 000 | 1 |
| bbf86515 | temporal-reasoning | 0 | 000 | 4/43/29 | 001 | 1 |
| bc149d6b | multi-session | 0 | 000 | 41/45/30 | 010 | 1 |
| bc8a6e93 | single-session-user | 0 | 011 | 6/18/13 | 000 | 1 |
| bc8a6e93_abs | single-session-user | 1 | 011 | 30/49/36 | 011 | 1 |
| bcbe585f | temporal-reasoning | 0 | 011 | 4/29/23 | 000 | 1 |
| bf659f65 | multi-session | 0 | 000 | 3/25/21 | 000 | 1 |
| c14c00dd | single-session-user | 0 | 011 | 3/12/13 | 000 | 1 |
| c18a7dc8 | multi-session | 0 | 000 | 37/25/21 | 110 | 1 |
| c19f7a0b | single-session-user | 0 | 111 | 12/3/21 | 000 | 1 |
| c2ac3c61 | multi-session | 0 | 000 | 3/21/19 | 000 | 1 |
| c4a1ceb8 | multi-session | 0 | 110 | 3/24/35 | 000 | 1 |
| c4ea545c | knowledge-update | 0 | 101 | 14/41/34 | 000 | 1 |
| c4f10528 | single-session-assistant | 0 | 111 | 5/12/16 | 000 | 1 |
| c5e8278d | single-session-user | 0 | 111 | 9/9/9 | 000 | 1 |
| c6853660 | knowledge-update | 0 | 011 | 8/50/38 | 000 | 1 |
| c7cf7dfd | single-session-assistant | 0 | 111 | 2/2/17 | 000 | 1 |
| c7dc5443 | knowledge-update | 0 | 011 | 15/45/21 | 000 | 1 |
| c8090214 | temporal-reasoning | 0 | 110 | 4/37/17 | 000 | 1 |
| c8090214_abs | temporal-reasoning | 1 | 011 | 4/5/25 | 001 | 1 |
| c8c3f81d | single-session-user | 0 | 111 | 2/16/10 | 000 | 1 |
| c8f1aeed | single-session-assistant | 0 | 111 | 23/2/25 | 000 | 1 |
| c960da58 | single-session-user | 0 | 101 | 3/6/9 | 000 | 1 |
| c9f37c46 | temporal-reasoning | 0 | 000 | 4/31/33 | 000 | 1 |
| caf03d32 | single-session-preference | 0 | 010 | 19/42/30 | 000 | 1 |
| caf9ead2 | single-session-user | 0 | 111 | 3/3/13 | 000 | 1 |
| cc06de0d | multi-session | 0 | 101 | 7/26/27 | 000 | 1 |
| cc539528 | single-session-assistant | 0 | 000 | 39/42/14 | 110 | 1 |
| cc5ded98 | knowledge-update | 0 | 000 | 12/13/19 | 000 | 1 |
| cc6d1ec1 | temporal-reasoning | 0 | 000 | 17/39/18 | 000 | 1 |
| ccb36322 | single-session-user | 0 | 111 | 2/2/14 | 000 | 1 |
| ce6d2d27 | knowledge-update | 0 | 111 | 2/4/14 | 000 | 1 |
| ceb54acb | single-session-assistant | 0 | 111 | 14/22/20 | 000 | 1 |
| cf22b7bf | knowledge-update | 0 | 101 | 17/4/18 | 000 | 1 |
| d01c6aa8 | temporal-reasoning | 0 | 000 | 15/29/30 | 010 | 1 |
| d23cf73b | multi-session | 0 | 010 | 4/34/47 | 000 | 1 |
| d24813b1 | single-session-preference | 0 | 000 | 11/36/31 | 000 | 1 |
| d3ab962e | multi-session | 0 | 000 | 39/50/28 | 101 | 1 |
| d52b4f67 | single-session-user | 0 | 111 | 3/17/14 | 000 | 1 |
| d596882b | single-session-assistant | 0 | 111 | 23/23/13 | 000 | 1 |
| d6062bb9 | multi-session | 0 | 010 | 4/10/34 | 000 | 1 |
| d6233ab6 | single-session-preference | 0 | 000 | 21/46/72 | 000 | 0 |
| d682f1a2 | multi-session | 0 | 000 | 3/20/20 | 000 | 1 |
| d7c942c3 | knowledge-update | 0 | 011 | 13/2/18 | 000 | 1 |
| d851d5ba | multi-session | 0 | 000 | 3/15/14 | 000 | 1 |
| d905b33f | multi-session | 0 | 011 | 3/24/26 | 000 | 1 |
| dad224aa | knowledge-update | 0 | 000 | 12/21/25 | 000 | 1 |
| db467c8c | knowledge-update | 0 | 011 | 3/27/16 | 000 | 1 |
| dc439ea3 | single-session-assistant | 0 | 111 | 20/3/3 | 000 | 1 |
| dccbc061 | single-session-user | 0 | 111 | 9/11/11 | 000 | 1 |
| dcfa8644 | temporal-reasoning | 0 | 001 | 4/4/37 | 000 | 1 |
| dd2973ad | multi-session | 0 | 000 | 75/23/31 | 000 | 1 |
| dfde3500 | knowledge-update | 0 | 111 | 2/13/14 | 000 | 1 |
| e01b8e2f | single-session-user | 0 | 111 | 2/12/15 | 000 | 1 |
| e25c3b8d | multi-session | 0 | 101 | 2/37/17 | 010 | 1 |
| e3038f8c | multi-session | 0 | 000 | 5/13/40 | 000 | 1 |
| e3fc4d6e | single-session-assistant | 0 | 111 | 13/15/19 | 000 | 1 |
| e47becba | single-session-user | 0 | 111 | 3/11/11 | 000 | 1 |
| e48988bc | single-session-assistant | 0 | 111 | 18/2/34 | 000 | 1 |
| e493bb7c | knowledge-update | 0 | 110 | 14/15/33 | 000 | 1 |
| e4e14d04 | temporal-reasoning | 0 | 000 | 3/4/29 | 000 | 1 |
| e56a43b9 | multi-session | 0 | 110 | 4/22/25 | 000 | 1 |
| e5ba910e_abs | multi-session | 1 | 011 | 7/30/28 | 011 | 1 |
| e6041065 | multi-session | 0 | 001 | 70/23/17 | 100 | 1 |
| e61a7584 | knowledge-update | 0 | 111 | 3/4/11 | 000 | 1 |
| e66b632c | knowledge-update | 0 | 000 | 6/19/19 | 000 | 1 |
| e831120c | multi-session | 0 | 011 | 7/28/40 | 000 | 1 |
| e8a79c70 | single-session-assistant | 0 | 111 | 12/12/12 | 000 | 1 |
| e9327a54 | single-session-assistant | 0 | 111 | 25/22/16 | 000 | 1 |
| e982271f | single-session-assistant | 0 | 010 | 4/3/21 | 000 | 1 |
| eac54adc | temporal-reasoning | 0 | 001 | 5/4/27 | 000 | 1 |
| eac54add | temporal-reasoning | 0 | 000 | 5/30/41 | 000 | 0 |
| eaca4986 | single-session-assistant | 0 | 000 | 41/38/26 | 001 | 1 |
| eace081b | knowledge-update | 0 | 001 | 3/27/37 | 010 | 1 |
| ec81a493 | single-session-user | 0 | 011 | 3/19/16 | 000 | 1 |
| ed4ddc30 | knowledge-update | 0 | 001 | 4/13/20 | 000 | 1 |
| edced276 | multi-session | 0 | 000 | 13/22/22 | 000 | 1 |
| edced276_abs | multi-session | 1 | 010 | 4/35/24 | 010 | 1 |
| eeda8a6d | multi-session | 0 | 101 | 14/3/35 | 000 | 1 |
| eeda8a6d_abs | multi-session | 1 | 000 | 15/37/34 | 011 | 1 |
| ef66a6e5 | multi-session | 0 | 100 | 4/29/20 | 000 | 1 |
| ef9cf60a | multi-session | 0 | 000 | 3/57/16 | 000 | 1 |
| efc3f7c2 | multi-session | 0 | 011 | 3/32/38 | 000 | 1 |
| f0853d11 | temporal-reasoning | 0 | 000 | 4/26/26 | 000 | 1 |
| f0e564bc | multi-session | 0 | 111 | 7/11/21 | 000 | 1 |
| f35224e0 | multi-session | 0 | 000 | 3/35/30 | 000 | 1 |
| f4f1d8a4 | single-session-user | 0 | 111 | 2/9/15 | 000 | 1 |
| f4f1d8a4_abs | single-session-user | 1 | 011 | 18/25/23 | 011 | 0 |
| f523d9fe | single-session-assistant | 0 | 111 | 16/17/21 | 000 | 1 |
| f685340e | knowledge-update | 0 | 000 | 11/42/21 | 000 | 1 |
| f685340e_abs | knowledge-update | 1 | 000 | 10/19/12 | 000 | 1 |
| f8c5f88b | single-session-user | 0 | 111 | 5/14/14 | 000 | 1 |
| f9e8c073 | knowledge-update | 0 | 001 | 4/4/25 | 000 | 1 |
| faba32e5 | single-session-user | 0 | 111 | 36/13/14 | 000 | 1 |
| fca70973 | single-session-preference | 0 | 111 | 75/35/46 | 000 | 1 |
| fca762bc | single-session-assistant | 0 | 111 | 19/21/19 | 000 | 1 |
| fea54f57 | single-session-assistant | 0 | 111 | 11/22/17 | 000 | 1 |
| gpt4_0a05b494 | temporal-reasoning | 0 | 111 | 15/11/36 | 000 | 1 |
| gpt4_0b2f1d21 | temporal-reasoning | 0 | 011 | 7/26/29 | 000 | 1 |
| gpt4_15e38248 | multi-session | 0 | 001 | 5/76/45 | 000 | 1 |
| gpt4_18c2b244 | temporal-reasoning | 0 | 001 | 37/39/40 | 000 | 1 |
| gpt4_1916e0ea | temporal-reasoning | 0 | 000 | 4/34/34 | 000 | 1 |
| gpt4_194be4b3 | multi-session | 0 | 000 | 5/32/30 | 001 | 1 |
| gpt4_1a1dc16d | temporal-reasoning | 0 | 000 | 10/8/24 | 000 | 1 |
| gpt4_1d4ab0c9 | temporal-reasoning | 0 | 001 | 4/4/32 | 000 | 1 |
| gpt4_1d80365e | temporal-reasoning | 0 | 000 | 3/27/16 | 000 | 1 |
| gpt4_1e4a8aeb | temporal-reasoning | 0 | 011 | 4/32/26 | 000 | 1 |
| gpt4_1e4a8aec | temporal-reasoning | 0 | 000 | 18/19/28 | 000 | 1 |
| gpt4_213fd887 | temporal-reasoning | 0 | 000 | 13/21/21 | 000 | 1 |
| gpt4_21adecb5 | temporal-reasoning | 0 | 000 | 4/29/21 | 000 | 1 |
| gpt4_2312f94c | temporal-reasoning | 0 | 111 | 9/27/30 | 000 | 1 |
| gpt4_2487a7cb | temporal-reasoning | 0 | 100 | 20/34/36 | 000 | 1 |
| gpt4_2655b836 | temporal-reasoning | 0 | 101 | 32/36/21 | 010 | 1 |
| gpt4_2ba83207 | multi-session | 0 | 001 | 4/29/21 | 000 | 1 |
| gpt4_2c50253f | temporal-reasoning | 0 | 010 | 11/24/22 | 000 | 1 |
| gpt4_2d58bcd6 | temporal-reasoning | 0 | 111 | 6/33/30 | 000 | 1 |
| gpt4_2f56ae70 | temporal-reasoning | 0 | 000 | 10/27/21 | 000 | 1 |
| gpt4_2f584639 | temporal-reasoning | 0 | 001 | 6/13/29 | 000 | 1 |
| gpt4_2f8be40d | multi-session | 0 | 000 | 3/31/9 | 000 | 1 |
| gpt4_2f91af09 | multi-session | 0 | 001 | 7/7/26 | 000 | 1 |
| gpt4_31ff4165 | multi-session | 0 | 000 | 3/33/32 | 000 | 1 |
| gpt4_372c3eed | multi-session | 0 | 000 | 3/26/39 | 000 | 1 |
| gpt4_372c3eed_abs | multi-session | 1 | 001 | 4/4/62 | 000 | 1 |
| gpt4_385a5000 | temporal-reasoning | 0 | 011 | 3/23/29 | 000 | 1 |
| gpt4_45189cb4 | temporal-reasoning | 0 | 000 | 8/5/17 | 001 | 1 |
| gpt4_468eb063 | temporal-reasoning | 0 | 000 | 26/30/19 | 001 | 0 |
| gpt4_468eb064 | temporal-reasoning | 0 | 000 | 23/26/27 | 011 | 0 |
| gpt4_483dd43c | temporal-reasoning | 0 | 000 | 4/4/24 | 000 | 1 |
| gpt4_4929293a | temporal-reasoning | 0 | 111 | 8/25/25 | 000 | 1 |
| gpt4_4929293b | temporal-reasoning | 0 | 000 | 24/23/20 | 000 | 1 |
| gpt4_4cd9eba1 | temporal-reasoning | 0 | 100 | 4/4/37 | 000 | 1 |
| gpt4_4edbafa2 | temporal-reasoning | 0 | 111 | 3/14/16 | 000 | 1 |
| gpt4_4ef30696 | temporal-reasoning | 0 | 011 | 4/37/28 | 000 | 1 |
| gpt4_4fc4f797 | temporal-reasoning | 0 | 011 | 4/29/33 | 000 | 1 |
| gpt4_5438fa52 | temporal-reasoning | 0 | 000 | 16/31/29 | 011 | 1 |
| gpt4_5501fe77 | multi-session | 0 | 111 | 2/27/48 | 000 | 1 |
| gpt4_59149c77 | temporal-reasoning | 0 | 001 | 4/4/38 | 000 | 1 |
| gpt4_59149c78 | temporal-reasoning | 0 | 000 | 4/14/60 | 000 | 1 |
| gpt4_59c863d7 | multi-session | 0 | 000 | 6/30/36 | 000 | 1 |
| gpt4_5dcc0aab | temporal-reasoning | 0 | 111 | 4/16/16 | 000 | 1 |
| gpt4_61e13b3c | temporal-reasoning | 0 | 001 | 4/4/21 | 000 | 1 |
| gpt4_65aabe59 | temporal-reasoning | 0 | 101 | 9/27/17 | 000 | 1 |
| gpt4_68e94287 | temporal-reasoning | 0 | 001 | 5/24/33 | 000 | 1 |
| gpt4_68e94288 | temporal-reasoning | 0 | 010 | 10/17/18 | 000 | 1 |
| gpt4_6dc9b45b | temporal-reasoning | 0 | 111 | 24/17/24 | 000 | 1 |
| gpt4_6ed717ea | temporal-reasoning | 0 | 111 | 6/12/37 | 000 | 1 |
| gpt4_70e84552 | temporal-reasoning | 0 | 011 | 6/24/30 | 000 | 1 |
| gpt4_70e84552_abs | temporal-reasoning | 1 | 010 | 8/29/25 | 010 | 1 |
| gpt4_731e37d7 | multi-session | 0 | 000 | 9/37/33 | 000 | 1 |
| gpt4_74aed68e | temporal-reasoning | 0 | 011 | 4/37/32 | 000 | 1 |
| gpt4_76048e76 | temporal-reasoning | 0 | 101 | 6/19/24 | 000 | 1 |
| gpt4_78cf46a3 | temporal-reasoning | 0 | 101 | 11/8/22 | 000 | 1 |
| gpt4_7a0daae1 | temporal-reasoning | 0 | 000 | 4/29/25 | 000 | 1 |
| gpt4_7abb270c | temporal-reasoning | 0 | 000 | 37/39/56 | 000 | 1 |
| gpt4_7bc6cf22 | temporal-reasoning | 0 | 000 | 4/17/16 | 000 | 1 |
| gpt4_7ca326fa | temporal-reasoning | 0 | 000 | 11/18/38 | 000 | 1 |
| gpt4_7ddcf75f | temporal-reasoning | 0 | 111 | 27/27/27 | 000 | 1 |
| gpt4_7de946e7 | temporal-reasoning | 0 | 011 | 6/4/32 | 000 | 1 |
| gpt4_7f6b06db | temporal-reasoning | 0 | 000 | 26/21/39 | 000 | 1 |
| gpt4_7fce9456 | multi-session | 0 | 000 | 4/36/21 | 000 | 1 |
| gpt4_8279ba02 | temporal-reasoning | 0 | 000 | 10/30/20 | 011 | 1 |
| gpt4_8279ba03 | temporal-reasoning | 0 | 000 | 11/45/44 | 011 | 0 |
| gpt4_85da3956 | temporal-reasoning | 0 | 110 | 40/23/39 | 000 | 1 |
| gpt4_88806d6e | temporal-reasoning | 0 | 111 | 3/12/24 | 000 | 1 |
| gpt4_8c8961ae | temporal-reasoning | 0 | 001 | 47/16/46 | 000 | 1 |
| gpt4_8e165409 | temporal-reasoning | 0 | 111 | 4/4/27 | 000 | 1 |
| gpt4_93159ced | temporal-reasoning | 0 | 000 | 6/24/30 | 000 | 1 |
| gpt4_93159ced_abs | temporal-reasoning | 1 | 011 | 32/29/29 | 111 | 1 |
| gpt4_93f6379c | temporal-reasoning | 0 | 101 | 4/48/24 | 000 | 1 |
| gpt4_98f46fc6 | temporal-reasoning | 0 | 000 | 6/22/31 | 001 | 1 |
| gpt4_9a159967 | temporal-reasoning | 0 | 001 | 4/41/71 | 000 | 1 |
| gpt4_a1b77f9c | temporal-reasoning | 0 | 000 | 5/45/33 | 000 | 1 |
| gpt4_a2d1d1f6 | temporal-reasoning | 0 | 011 | 21/25/30 | 000 | 1 |
| gpt4_a56e767c | multi-session | 0 | 000 | 5/17/20 | 000 | 1 |
| gpt4_ab202e7f | multi-session | 0 | 000 | 5/33/21 | 000 | 1 |
| gpt4_af6db32f | temporal-reasoning | 0 | 011 | 4/22/16 | 000 | 1 |
| gpt4_b0863698 | temporal-reasoning | 0 | 011 | 3/23/23 | 000 | 1 |
| gpt4_b4a80587 | temporal-reasoning | 0 | 000 | 20/23/25 | 000 | 1 |
| gpt4_b5700ca0 | temporal-reasoning | 0 | 111 | 12/15/21 | 000 | 1 |
| gpt4_b5700ca9 | temporal-reasoning | 0 | 000 | 5/27/17 | 000 | 1 |
| gpt4_c27434e8 | temporal-reasoning | 0 | 000 | 6/23/36 | 000 | 1 |
| gpt4_c27434e8_abs | temporal-reasoning | 1 | 001 | 6/23/31 | 011 | 1 |
| gpt4_cd90e484 | temporal-reasoning | 0 | 000 | 4/4/46 | 000 | 1 |
| gpt4_d12ceb0e | multi-session | 0 | 000 | 14/6/32 | 000 | 1 |
| gpt4_d31cdae3 | temporal-reasoning | 0 | 111 | 14/14/29 | 000 | 1 |
| gpt4_d6585ce8 | temporal-reasoning | 0 | 000 | 54/22/55 | 000 | 1 |
| gpt4_d6585ce9 | temporal-reasoning | 0 | 000 | 15/25/21 | 010 | 1 |
| gpt4_d84a3211 | multi-session | 0 | 000 | 2/14/31 | 000 | 1 |
| gpt4_d9af6064 | temporal-reasoning | 0 | 001 | 4/5/28 | 000 | 1 |
| gpt4_e05b82a6 | multi-session | 0 | 000 | 4/4/20 | 000 | 1 |
| gpt4_e061b84f | temporal-reasoning | 0 | 000 | 21/65/24 | 010 | 1 |
| gpt4_e061b84g | temporal-reasoning | 0 | 000 | 12/29/20 | 010 | 0 |
| gpt4_e072b769 | temporal-reasoning | 0 | 110 | 25/24/25 | 001 | 1 |
| gpt4_e414231e | temporal-reasoning | 0 | 011 | 4/32/27 | 000 | 1 |
| gpt4_e414231f | temporal-reasoning | 0 | 000 | 3/13/16 | 000 | 1 |
| gpt4_ec93e27f | temporal-reasoning | 0 | 001 | 3/3/16 | 000 | 1 |
| gpt4_f2262a51 | multi-session | 0 | 000 | 3/62/19 | 001 | 1 |
| gpt4_f420262c | temporal-reasoning | 0 | 000 | 10/8/39 | 000 | 1 |
| gpt4_f420262d | temporal-reasoning | 0 | 000 | 2/23/67 | 011 | 1 |
| gpt4_f49edff3 | temporal-reasoning | 0 | 010 | 29/64/17 | 000 | 1 |
| gpt4_fa19884c | temporal-reasoning | 0 | 010 | 5/40/32 | 000 | 1 |
| gpt4_fa19884d | temporal-reasoning | 0 | 000 | 13/25/17 | 010 | 1 |
| gpt4_fe651585 | temporal-reasoning | 0 | 111 | 7/7/24 | 000 | 1 |
| gpt4_fe651585_abs | temporal-reasoning | 1 | 001 | 7/31/17 | 001 | 1 |

