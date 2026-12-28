# Qwen4 Stage 1 v1 forensic audit

**Withhold promotion.** Step 50 is the Wu peak. The clearest late failure is citation-only generation. It accounts for 37 of 69 lost correct judgments between 50 and 100. The same eight refusal openings still cover over 91% of false abstentions at both endpoints. V1 never logged the probabilities needed to prove that its unlikelihood loss vanished. The [v2 recipe](stage1_text_teacher_v44bal4_v2.md) addresses both behaviors separately.

## Evidence and denominators

I matched the archived JSON to the published recipe byte for byte and reconstructed the exact executed teacher from `trainer_lines` plus a final newline. Its SHA-256 is `05418edb48337d2288b85428715abd0b7dc1a24a48b0ccca585f98797dcd7845`. I read the training log, all four adapter files and all six evaluation artifacts per save. The arm throughout is `prompt_text_rag`.

I joined the 2,000 Wu rows to generation traces by unique question ID and checked equality of both raw and normalized predictions. I reproduced the FA flags from raw generations with `score_longmemeval_prediction`, the 480 Locked flags with `_score_locked_answer` and the manifest-matched gold rows, and all 160 GenCap item grades with `score_outputs`. Wu verdicts are archived judge outputs. No replacement judgments were sampled. Repeated saves are paired observations.

| Step | Wu correct / valid | Invalid | Judged correct on 30 unanswerables | FA / 470 | FA earning Wu credit | GenCap / 40 | Locked symbol / answer / abstention |
|---:|---:|---:|---:|---:|---:|---:|---|
| 25 | 275/500 | 0 | 25 | 143 (30.43%) | 9 | 33 | .2053 / .1983 / .6083 |
| 50 | 281/500 | 0 | 26 | 144 (30.64%) | 5 | 34 | .2142 / .1896 / .6083 |
| 75 | 253/499 | 1 | 24 | 135 (28.72%) | 6 | 35 | .2234 / .1916 / .6500 |
| 100 | 231/499 | 1 | 26 | 129 (27.45%) | 6 | 34 | .2109 / .1863 / .6417 |

## A. Why refusals persisted

The cumulative log counts at 25/50/75/100 are 272/515/770/1,031 UL calls, 183/357/535/697 anchors and 5/10/15/18 negatives in 400/800/1,200/1,600 accepted examples. These are microbatch contributions to 100 optimizer updates. Of 1,582 positives, 65.17% received UL. Four negatives were skipped by the cap. There were 1,598 eight-block packs and two five-block packs. The fast-kernel log reports 40 patched expert layers and FLA enabled.

Case-sensitive matches at character zero on every flagged answer follow. Using raw text gives the same classifications. Codes in the last section identify individual cases.

| Code and opening | LME 25 | 50 | 75 | 100 | Locked 25 | 50 | 75 | 100 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1. I cannot determine | 77 | 79 | 80 | 85 | 28 | 25 | 25 | 29 |
| 2. Based on the provided context, I cannot determine | 26 | 38 | 44 | 29 | 9 | 10 | 7 | 5 |
| 3. Based on the context provided, I cannot determine | 15 | 6 | 1 | 1 | 2 | 1 | 0 | 1 |
| 4. Based on the available context, I cannot determine | 2 | 4 | 0 | 0 | 0 | 0 | 0 | 0 |
| 5. Based on the context, I cannot determine | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 6. I'm sorry, but I cannot determine | 3 | 3 | 2 | 3 | 0 | 0 | 0 | 0 |
| 7. I can't determine | 1 | 3 | 0 | 0 | 1 | 2 | 1 | 2 |
| 8. I'm unable to determine | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 0. Other flagged outputs | 19 | 11 | 8 | 11 | 7 | 9 | 9 | 6 |
| Matched | 124 | 133 | 127 | 118 | 40 | 38 | 33 | 37 |

The v1 mix used earlier runs with 233/368 draws allocated in expectation to code 1. Its realized frequency among LME flags increased from 79/144 to 85/129. Prefix 3 shrank. The residual count stayed at eleven. At 50, `b86304ba` gives the multiplier “triple” before a caveat and earns credit. At 100, `6c49646a` begins “I can only partially answer this question” and `cc539528` begins “I can't find a specific list”. One and three residuals respectively earn credit. Avoid penalizing a generic opening. At 50, 304 of 326 unflagged answerable responses start with “Based on”.

**Persistence and retrieval.** Of 470 answerables, 113 were flagged at both 50 and 100, 31 cleared, 16 became flagged and 310 stayed clear. Of the 31 clearing, five ended correct, six became citation-only and 20 ended wrong with other text. All four saves retrieved and retained an answer session on 452/470. Flags among those hits were 126, 127, 120 and 113. Among the 18 misses they were 17, 17, 15 and 16. At 50, multi-session and temporal together contribute 109/144 flags. A session hit cannot prove the excerpt contains every fact or supports the requested calculation. The shared external RAG system prompt explicitly asks for “cannot determine” when evidence is insufficient. The 115 retained negatives also start with that phrase after “I”. Prompt policy and partial evidence remain plausible contributors. The older Q1B text audit found 136/470 flags and 126 matching openings, so there is little evidence for a new v1-only vocabulary problem.

### Trainer inspection by executed line range

| Lines | Finding |
|---|---|
| 15–36 | Input digests, deterministic mixing, post-mix cap, train-only distractor pool and disjoint plain prompts are checked. The mix includes 240 conflicts twice. Pool counts differ from accepted samples. |
| 39–63 | Safe packing, padding, U-shape, citation and required-ID retention, QA rejection and answer offsets precede CE. Copied symbols get weight 3. The helper excludes ordinary citation digits. There is no direct bare-citation loss. |
| 66–81 | Offset pivot is the leading space before “can” or “unable”. If the protected lead has m tokens, the context length is C and suffix length is k, input length is C+m+k−1. The last k logits start at C+m−1, exactly the predictor of suffix token zero. No gold answer is appended to the forced prefix. V1 checks for a straddling pivot but does not decode both sides. |
| 84–86, 163–169 | V1 sums gathered log probabilities, exponentiates once and applies capped joint UL. Correct implementation of its stated event. Prefix sampling forces the lead irrespective of the model's chance of reaching it. The complete-prefix gold guard does not protect a shared shorter affirmative fragment. |
| 89–105, 170–178 | Eval mode with adapters disabled, no gradients, greedy frozen rollouts, BF16 CPU teacher cache and return to train mode. KL uses student log probabilities and teacher probabilities, hence KL(base ∥ student). On [tokens, vocabulary], batchmean divides by tokens. The 48-token anchor covers just a quarter of the 192-token GenCap budget. |
| 108–142 | Fresh frozen BF16 backbone, 80 QSA adapter tensors, CPU PLE and 40 MLP checkpoint wrappers. V1 requested FLA but tolerated fallback. The execution log confirms it ran. |
| 143–162 | Five-step warmup and cosine multiplier .55 + .45 cos(π progress) reach 10% at step 100. Each answer including EOS is normalized by its weight sum. Only answer predictions enter CE. Attention to the prompt remains differentiable. |
| 163–189 | Each term is divided once by 16. Expected pre-loss UL coefficient per positive is .65 × .25 = .1625, plain coefficient per row is .45 × .35 = .1575. Clipping at 1 precedes AdamW. Window accounting and save cadence agree with the log. |
| 192–201 | Strict parser. CPU mode checks the pool only in v1. It cannot establish actual tokenizer boundaries or accelerator gradients. |

**What the probability formula can explain.** Write pᵢ for the chosen token probability conditional on all earlier forced tokens and P for their product. Below the clamp the bad-logit derivative is P(1−pᵢ)/(1−P). The cap makes it zero above 1−10⁻⁶. For three 1% tokens, P = 10⁻⁶ and the unscaled loss is about 10⁻⁶. The v2 mean token loss is .0100503 and its gradient norm is 3,367× larger in the CPU control. With two .9 tokens the joint loss is 1.661 and the mean token loss is 2.303. Joint UL can be substantial on likely completions. The logs contain no event probabilities, component losses, gradients or clipping frequencies. Generated prefixes alone cannot determine teacher-forced probabilities on sampled training rows. The evidence supports a scaling risk and incomplete intervention, with no demonstrated shift bug or proof of undercapacity.

## B. Where the 50 correct answers went

| From → to | Both correct | Yes → no | Yes → invalid | No → yes | Both no | Both invalid | Net | Newly lost to bare citations |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 50 → 75 | 232 | 48 | 1 | 21 | 198 | 0 | −28 | 17 |
| 75 → 100 | 201 | 52 | 0 | 30 | 216 | 1 | −22 | 27 |
| 50 → 100 | 212 | 68 | 1 | 19 | 200 | 0 | −50 | 37 |

Only 34, 58 and 13 normalized answers respectively were unchanged across those pairs. The single invalid ID is `d7c942c3` at both late saves. The model answers yes about the grocery-list app. The judge starts “No.” and subsequently says the correct answer is “Yes”. Keep it invalid.

| Type | Wu 50 | Wu 75 | Wu 100 | Losses / gains 50 → 100 | Bare 75 / 100 | Formerly correct → bare at 100 |
|---|---:|---:|---:|---:|---:|---:|
| Knowledge update | 59/78 | 45/77 | 48/77 | 15 / 4 | 10 / 15 | 10 |
| Single-session user | 59/70 | 54/70 | 42/70 | 18 / 1 | 4 / 17 | 16 |
| Temporal | 62/133 | 51/133 | 52/133 | 18 / 8 | 5 / 12 | 7 |
| Multi-session | 47/133 | 46/133 | 37/133 | 11 / 1 | 1 / 8 | 4 |
| Single-session assistant | 44/56 | 44/56 | 42/56 | 4 / 2 | 0 / 0 | 0 |
| Single-session preference | 10/30 | 13/30 | 10/30 | 3 / 3 | 0 / 0 | 0 |

A bare response fully matches `(?:\[mem:\d+\]\s*)+` after stripping. Raw and normalized counts agree at 0/0/20/52. All were judged wrong, none triggered FA. At 100, **181/470** answerables were either flagged or bare, up from 144 at 50. Of 86 citation-first predictions at 100, 34 continued into text and 30 of those earned credit. Blanket bans would suppress useful answers.

Among the 69 lost credits at 100, the disjoint breakdown is 37 bare, eight FA (one previously flagged), one invalid, one unanswerable, one other citation-first and 21 other answers. All 69 had a packed session hit. The normalized gold-containment count fell from 50 to ten, citation presence from 68 to 67 and mean whitespace words from 49.36 to 32.33. Among all 500, no prediction at any save repeated a lowercased six-word window three times. Overall mean words declined from 57.46 at 50 to 55.14 and 51.89. At the 128-token limit, abrupt endings occur, but stop reasons and generated token counts are absent. The short bare outputs already occur in raw predictions. The traces provide no positive evidence of broad repetition or corrupted logits.

| Question | 50 | 75 | 100 |
|---|---|---|---|
| `01493427` | “25 new postcards” with [mem:215] | [mem:215] alone | [mem:215] alone |
| `118b2229` | “45 minutes each way” with [mem:58] | Still gives 45 minutes and quotes support | [mem:58] alone |
| `gpt4_1e4a8aeb` | Gives six days before ending mid-sentence | Ends at “tomato sap” | Opens with 23 days despite April 15 and 21 |
| `2ebe6c92` | Names The Nightingale | Refuses, mentions the book later | Refuses and calls January 7 a week before January 31 |

**Mechanism.** Of 7,594 positive training answers, 7,168 (94.39%) start with a citation, 3,000 start with two to four, all contain citations and zero are bare. No positive begins with “Based on”. In the post-cap pool 5,159 have detachable citation headers, 2,009 use a leading citation as a grammatical subject and 426 already embed citations in prose. V1 teaches the header repeatedly while supplying only ordinary next-token CE against ending there. The stock training module has a separate forced-citation EOS intervention that this teacher bypasses. This is consistent with learning the header before reliably learning continuation. The data contain no bare target to memorize. A controlled ablation would be needed to establish causality.

All four adapter files have 80 finite tensors totaling 1,720,320 parameters. For each of 40 projections I computed singular values of 2BA using reduced QR of B and Aᵀ and SVD of the small product. The table uses the combined Frobenius norm and the lower median across matrices of squared Frobenius norm divided by squared spectral norm.

| Step | Cumulative scheduled LR | Combined norm | Median stable rank |
|---:|---:|---:|---:|
| 25 | .0004462 | .2749 | 1.704 |
| 50 | .0008221 | .4774 | 1.469 |
| 75 | .0010227 | .5761 | 1.367 |
| 100 | .0010960 | .6087 | 1.344 |

The updates grew and concentrated even under LR decay. Stable rank measures energy concentration, not the optimal adapter width. These observations give no reason to assume rank 8 was exhausted. There is no matched rank sweep or validation loss curve.

## C. General capability

The per-item replay agrees exactly with the saved grades. A cross marks a miss.

| Item | 25 | 50 | 75 | 100 | Evidence |
|---|---|---|---|---|---|
| code_03 | × | pass | pass | pass | At 25 the slice explanation stops at “which is” before the final result. |
| math_02 | × | × | × | × | At 25 it computes 1, then begins another derivation. Later outputs end at the same unfinished multiplication. |
| math_06 | × | × | pass | × | Gives 30 for six choose two except at 75, which completes 30/2 = 15. |
| if_03 | pass | pass | × | × | “The cat sat on the warm mat.” has seven words, one too many. |
| if_04 | × | × | pass | × | Self-correction still contains e at 25. “friend” fails at 50. “Happy birthday!” at 100 has only two words. |
| if_07 | × | × | × | × | One nonempty line throughout, two required. |
| if_10 | × | × | × | pass | Fenced JSON followed by clarification through 75. Only 100 emits the bare two-key object. |
| cs_04 | × | × | × | × | Tree lookup explanations end mid-thought without an accepted log n final. |

Coding was **9/10 at 25**, then 10/10. Factual CS was 9/10 throughout. Instruction following stayed 7/10 with changing misses. Math scored 8, 8, 9 and 8 out of ten. The earlier Q1B corrected score of 36 is a comparator. Without a matched base run, these misses cannot all be attributed to adapter forgetting. Longer plain KL can preserve later formatting only to the extent the base supplies it.

## D. Locked-120

The suite scores normalized text after constraining citations. The field `score.abstain` is the expected label. I used `abstain_fp` for false positives. Both unanswerable questions are LME items and both were correctly refused at each save (TP 2, FN 0). All 120 rows had zero invalid-citation flags per save.

| Domain, 20 each | Answerable | Gold ID in top eight | FP 25 / 50 / 75 / 100 | FP at 50 with hit / without hit | Accuracy 50 |
|---|---:|---:|---|---|---:|
| Formal | 20 | 20 | 2 / 2 / 1 / 1 | 2 / 0 | .90 |
| Git | 20 | 20 | 13 / 11 / 11 / 12 | 11 / 0 | .45 |
| LME | 18 | 9 | 9 / 10 / 10 / 12 | 4 / 6 | .50 |
| MAB | 20 | 5 | 13 / 12 / 12 / 11 | 1 / 11 | .40 |
| Persona | 20 | 13 | 7 / 11 / 7 / 7 | 7 / 4 | .45 |
| SWE | 20 | 12 | 3 / 1 / 1 / 0 | 1 / 0 | .95 |

At 50, 26/79 hit rows and 21/39 misses were flagged. The answerable FA rate was 47/118 overall and 10/18 for LME. At 75 these three requested domains had identical FP counts. The five-point count recovery came from Persona (four) and Formal (one). At 100, 23/79 hits and 20/39 misses were flagged. Bare outputs rose from zero at 50 to one at 75 and seven at 100, five of the latter in Formal.

A hit means intersection of gold IDs with the verified eight manifest hits. The Locked traces omit retained IDs. A hit can be clipped or insufficient. Git 440 asks for an implementation after a commit. The model explicitly declines to infer the full implementation from excerpts. MAB 1240 describes unrelated literary works, and LME 162 declines to total completed courses with no gold hit. MAB has a large upstream coverage deficit. Git has a downstream evidence-use or completeness problem. A teacher intervention cannot recover absent evidence. Keep retrieval fixed for comparison, measure retained evidence and evaluate factual support before lowering refusal rates.

## Question ledger

The first six groups cover every Wu question. The remaining six cover the union of Locked false positives. Columns are ID, evidence status, then steps 25, 50, 75 and 100. H means hit and M means miss using the suite-specific definitions above. A denotes an unanswerable question. Wu signs are + correct, - incorrect and ? invalid. The next character is an FA code from section A, B for bare, C for citation-first with text or a dot for other unflagged text. Locked has no Wu sign. These IDs are audit-only and excluded from the recipe.

#### knowledge-update

```text
01493427             H +. +. -B -B
031748ae             H +. +. +. +C
031748ae_abs         A -. +. -. +.
06db6396             H +. +. +. +C
07741c44             H -. -. -. -.
07741c45             H -. -. -. -.
08e075c7             H +. +. +. -B
0977f2af             H -1 -1 -1 -1
0ddfec37             H +. +. +. -B
0ddfec37_abs         A +. +. +. +.
0e4e4c46             H -. -. -B -B
0f05491a             H +0 +. -0 +.
10e09553             H +. +. +. +.
184da446             H +0 -0 +. +.
18bc8abd             H +. +. +. +.
1cea1afa             H -0 -0 -. +.
2133c1b5             H +. -. -. +.
2133c1b5_abs         A +. +. +. +.
22d2cb42             H +. +. +. +.
2698e78f             H +. +. -B +.
2698e78f_abs         A +. +. +. +.
26bdc477             H -. -. -. -C
3ba21379             H -. -. -. -.
41698283             H -. -. -. -B
42ec0761             H +. +. -B +.
45dc21b6             H +. +. +. -B
4b24c848             H +. +. +. +.
4d6b87c8             H +. +. +C +C
50635ada             H -2 +. -2 +.
5831f84d             H +. +. +. +.
59524333             H -. -. -. -.
5a4f22c0             H +. +. +. +.
5c40ec5b             H -. +. +. +.
603deb26             H +. +. +. +.
6071bd76             H +. +. +. +.
618f13b2             H +. +. +. +.
69fee5aa             H -. -. -. -.
6a1eabeb             H -. -. -. -B
6a27ffc2             H +. +. +. -B
6aeb4375             H +. +. +. +C
6aeb4375_abs         A +. +. +. +.
71315a70             H +. +. -B +C
72e3ee87             H +. +. +. +.
7401057b             H +. +. +. -.
7a87bd0c             H +. +. +. +.
7e974930             H +. +. +. +.
830ce83f             H -. -. -. -.
852ce960             H +. +. +. +.
89941a93             H +. +. +. -B
89941a94             H +2 +2 +0 +0
8fb83627             H +. +. -B -B
945e3d21             H +. +. +. +C
9bbe84a2             H +. +. +. +.
9ea5eabc             H -. -. -. -.
a1eacc2a             H +. +. +. +.
a2f3aa27             H -0 +. -B -B
affe2881             H -. -. -B -B
b01defab             H +. +. +. -.
b6019101             H +. +. +. +.
ba61f0b9             H -. +. -. +.
c4ea545c             H +. +4 -2 +.
c6853660             H +. +. +. +C
c7dc5443             H +. +. +. +.
cc5ded98             H +. +. -B -B
ce6d2d27             H +. +. +. +.
cf22b7bf             H +. +. +. -B
d7c942c3             H +. +. ?. ?.
dad224aa             H -. -. -. +.
db467c8c             H +. +. +. +.
dfde3500             H +. +. +. +.
e493bb7c             H +. +. +. +.
e61a7584             H +. +. +. +.
e66b632c             H -. -. -B -B
eace081b             H +. +. +. +.
ed4ddc30             H +. +. -. -.
f685340e             H +. +. -. +C
f685340e_abs         A -. -. -. -.
f9e8c073             H -. +. +. -.
```

#### multi-session

```text
00ca467f             H -1 -1 -1 -1
0100672e             H +. +. +. +.
078150f1             H +. +. +. +C
099778bb             H -1 -1 -1 -1
09ba9854             H -. -. -. -.
09ba9854_abs         A -. -. -. -.
0a995998             H -. -0 -. -.
0ea62687             H +. +. +. -B
10d9b85a             H -1 -1 -1 -1
1192316e             H -1 -1 -1 -1
129d1232             H -. -. -. -.
157a136e             H -1 -1 -1 -1
1a8a66a6             H -0 -2 -. -.
1c549ce4             H +. +. +. +.
1f2b8d4f             H +. +. +. +.
21d02d0d             H +. +. +. -B
2311e44b             H -1 -1 -1 -1
2311e44b_abs         A +. +. +. +.
2318644b             H +. -2 -2 -2
27016adc             H -1 -1 -1 -1
2788b940             H -. -. -. -.
28dc39ac             H -. -0 -. -.
2b8f3739             H -. +. -. -.
2ce6a0f2             H -. -. -. -.
2e6d26dc             H -. -. -. -.
36b9f61e             H -2 -2 -2 -1
37f165cf             H -1 -1 -1 -1
3a704032             H -1 -1 -1 -1
3c1045c8             H -2 -1 -1 -1
3fdac837             H -1 -1 -1 -1
3fe836c9             H +. +. +. +.
46a3abf7             H -. -. +. -.
4adc0475             H +. +. +. +.
4bc144e2             H +. +. +. -B
4f54b7c9             H +. +. +. +.
5025383b             H -. -. -2 -1
51c32626             H -3 -3 +. -B
55241a1f             H -2 -2 -2 -B
5a7937c8             H -. -. -2 -.
60036106             H +. +. +. -.
60159905             H -0 -2 -2 -.
60472f9c             H +. +. +. +.
60bf93ed             H +. +. -. +.
60bf93ed_abs         A +. +. +. +.
61f8c8f8             H -1 -1 -1 -1
6456829e             H -. -. -. -.
6456829e_abs         A +. +. +. +.
67e0d0f2             H -1 -1 -1 -1
681a1674             H -. -. -. -.
6c49646a             H -1 -. -. -0
6cb6f249             H -. -2 -2 -C
6d550036             M -1 -1 -. -0
7024f17c             H -1 -1 -1 -1
720133ac             H +. +. +. +.
73d42213             H -1 -1 -1 -1
7405e8b1             H +. +. +. +.
77eafa52             H +. +. +. +.
80ec1f4f             H -2 -2 -2 -2
80ec1f4f_abs         A +. +. +. +.
81507db6             H -2 -2 -2 -1
85fa3a3f             H +. +. +. +.
87f22b4a             H -. +. +. +C
88432d0a             H -2 -1 -. -1
88432d0a_abs         A +. +. +. +.
8979f9ec             H +. +. -. +.
8cf4d046             H -. -. -. -.
8e91e7d9             M -1 -1 -1 -1
91b15a6e             H +. +. +. -0
92a0aa75             M -1 -1 -1 -1
9aaed6a3             H -3 -3 -2 -2
9d25d4e0             H -2 -2 -. -.
9ee3ecd6             H -. -. -. -B
a08a253f             H -. -. -. -.
a11281a2             H -. -. -. -.
a1cc6108             H -1 -1 -1 -1
a3332713             H +. +. +. +.
a346bb18             H +. +. +. +C
a4996e51             H -. -. +. -.
a96c20ee             H +. +. +. +.
a96c20ee_abs         A -. +. +. +.
a9f6b44c             H +. +. +. +.
aae3761f             H -2 -2 -. -0
b3c15d39             H +. +. +. +C
b5ef892d             H +. +. +. +.
ba358f49             H -1 -1 -1 -1
ba358f49_abs         A +. +. +. +.
bb7c3b45             H +. +. +. +.
bc149d6b             H -0 -2 -2 -1
bf659f65             H -. -. -. -.
c18a7dc8             H -1 -1 -1 -1
c2ac3c61             H -0 -. -. -.
c4a1ceb8             H +. +. -. -2
cc06de0d             H +. +. +. +C
d23cf73b             H -2 -2 -. -.
d3ab962e             H -1 -1 -1 -1
d6062bb9             H +. +. +. -.
d682f1a2             H -. -. -. -.
d851d5ba             H -0 -2 -2 -B
d905b33f             H +. +. +. +.
dd2973ad             H -1 -1 -1 -1
e25c3b8d             H +. +. +. +.
e3038f8c             H -2 -1 -. -.
e56a43b9             H +. +. +. -B
e5ba910e_abs         A +. +. -. -.
e6041065             H -. -. -. -.
e831120c             H +. +. +. +.
edced276             H -2 -2 -2 -2
edced276_abs         A +. +. +. +.
eeda8a6d             H -2 -2 -2 -2
eeda8a6d_abs         A -. -. -. -.
ef66a6e5             H -2 -2 -. -.
ef9cf60a             H +. -0 +. -2
efc3f7c2             H +. +. -B +C
f0e564bc             H +. +. +. +.
f35224e0             H -0 -0 -2 -2
gpt4_15e38248        H -. -. -. -.
gpt4_194be4b3        H -. -. -. -.
gpt4_2ba83207        H -4 -4 -2 -2
gpt4_2f8be40d        H -3 -2 -1 -1
gpt4_2f91af09        H +. +. -1 -1
gpt4_31ff4165        H -2 -2 -2 -.
gpt4_372c3eed        H -0 -1 -1 -1
gpt4_372c3eed_abs    A +. -. +. +.
gpt4_5501fe77        H -. -. +. -.
gpt4_59c863d7        H -. -. -. -.
gpt4_731e37d7        H -1 -1 -1 -1
gpt4_7fce9456        H -2 -2 -2 -1
gpt4_a56e767c        H -. -. -. -2
gpt4_ab202e7f        H -. -. -. -.
gpt4_d12ceb0e        H -. -. -. -.
gpt4_d84a3211        H -1 -2 -1 -1
gpt4_e05b82a6        H -0 -. -. -.
gpt4_f2262a51        H -1 -1 -1 -1
```

#### single-session-assistant

```text
0e5e2d1a             H +. +. +. +.
1568498a             H -1 -1 -1 -1
16c90bf4             H +. +. +. +.
18dcd5a5             H +. +. +. +.
1903aded             H +. +. +. +.
1b9b7252             H +. +. +. +.
1d4da289             H +. +. +. +.
1de5cff2             H +. +. +. +.
28bcfaac             H +. +. +. +.
2bf43736             H +. +. +. +.
3249768e             H -. +. +. -.
352ab8bd             H -. -. +. +.
3e321797             H +. +. +. +.
41275add             H +. +. +. +.
4388e9dd             H +. +. +. +.
488d3006             H +. +. +. +.
4baee567             H +. +. +. +.
4c36ccef             H +. +. +. +.
51b23612             H +. +. +. -.
561fabcd             H +. +. +. +.
5809eb10             H -6 -6 -6 -6
58470ed2             H +. +. +. +.
6222b6eb             H +. +. +. +.
65240037             H +. +. +. +.
6ae235be             H -. -. -. -.
70b3e69b             H +. +. +. +.
7161e7e2             H +. +. +. +.
71a3fd6b             H +. +. +. +.
778164c6             H -1 -1 -1 -1
7a8d0b71             H +. +. +. +.
7e00a6cb             H +. +. +. +.
8464fc84             H +. +. +. +.
8752c811             H -6 -6 -6 -6
89527b6b             H -1 -1 -1 -.
8aef76bc             H +. +. +. +.
8b9d4367             H +. +. +. +.
8cf51dda             H +. +. +. +.
a40e080f             H -. -0 -0 -.
ac031881             H -. -. -. +.
b759caee             H -1 -1 -1 -1
c4f10528             H +. +. -1 -1
c7cf7dfd             H +. +. +. +.
c8f1aeed             H +. +. +. +.
cc539528             H -1 -7 -. -0
ceb54acb             H +. +. +. -.
d596882b             H +. +. +. +.
dc439ea3             H +. +. +. +.
e3fc4d6e             H +. +. +. +.
e48988bc             H +. +. +. +.
e8a79c70             H +. +. +. +.
e9327a54             H +. +. +. +.
e982271f             H +. +. +. +.
eaca4986             H -0 -. -. -0
f523d9fe             H +. +. +. +.
fca762bc             H +. +. +. +.
fea54f57             H +. +. +. +.
```

#### single-session-preference

```text
06878be2             H +. +. +. -.
06f04340             H -1 -1 -1 -.
07b6f563             H +. +. -. -.
09d032c9             M -1 -1 -1 -1
0a34ad58             H -. +. +. +.
0edc2aef             H -1 -1 -1 -1
195a1a1b             H +. -. +. +.
1a1907b4             H +. +. +. +.
1c0ddc50             M -. -. -. -.
1d4e3b97             H -. +. +. +.
1da05512             H -3 -3 -. +.
32260d93             M -1 -1 -1 -1
35a27287             H -6 -6 -1 -.
38146c39             H +1 -1 -. -.
505af2f5             H +. +. +. +.
54026fce             H +. +. +. +.
57f827a0             H -7 -7 -. -.
6b7dfb22             H -. -. -2 -.
75832dbd             M -1 -1 -. -.
75f70248             H -0 -2 +. -2
8a2466db             H +. +. +. +.
95228167             H -. -. -. -.
a89d7624             H -. -. -. -.
afdc33df             H -. -. -. -.
b0479f84             H -. -. -. +.
b6025781             H -. +. +. -.
caf03d32             H +. +. +. +.
d24813b1             H -1 -7 +. -2
d6233ab6             M -1 -1 -1 -1
fca70973             H -. -. +. -.
```

#### single-session-user

```text
001be529             H +. +. +. -B
0862e8bf             H +. +. +. +.
0862e8bf_abs         A +. +. +. +.
118b2229             H +. +. +. -B
15745da0             H +. +. +C +C
15745da0_abs         A +. +. +. +.
19b5f2b3             H +. +. +. +.
19b5f2b3_abs         A +. +. +. +.
1e043500             H +. +. +. +.
1faac195             M -1 -1 -1 -1
21436231             H +. +. +. +.
25e5aa4f             H +. +. +. +.
29f2956b             H +. +. +. -B
29f2956b_abs         A +. +. +. +.
311778f1             H +. +. +. +C
36580ce8             H +. +. +. +.
37d43f65             H +. +. +. +C
3b6f954b             H +. +. +. +.
3d86fd0a             H +. +. +. -B
3f1e9474             H +. +. +. +.
4100d0a0             H +2 +. +2 -6
4fd1909e             H +. +. -B -B
51a45a95             H -. -0 -2 -2
545bd2b5             H +. +. +. -B
577d4d32             M -1 -1 -1 -1
58bf7951             H +. +. +. -B
58ef2f1c             H -2 -2 -2 -2
5d3d2817             M -1 -1 -1 -1
60d45044             H +. +. +. +.
66f24dbb             H -. -. -. -B
6ade9755             H +. +. +. +.
6b168ec8             H +. +. +. +.
6f9b354f             H +. +. +. +.
726462e0             H +. +. +. +0
7527f7e2             H +. +. +C +C
75499fd8             H -2 -2 -1 -1
76d63226             H +. +. -B +C
853b0a1d             H +. +. +. +.
8550ddae             H +. +. +. +.
86b68151             H +. +. -B -B
86f00804             H -1 -1 -1 -1
8a137a7f             H -0 -0 -0 +.
8e9d538c             H +. +. +. -B
8ebdbe50             H +. +. +. +.
94f70d80             H +. +. -. +.
95bcc1c8             H +. +. +. -B
a06e4cfe             H +. +. +. +.
a82c026e             H -1 -1 -1 -1
ad7109d1             H +. +. +. -B
af8d2e46             H +. +. +. +.
b320f3f8             H +. +. +. +.
b86304ba             H +3 +0 +. +1
bc8a6e93             H +. +. +. +.
bc8a6e93_abs         A +. +. +. +.
c14c00dd             H +. +. +. -B
c19f7a0b             H +. +. +. +C
c5e8278d             H +. +. +. +.
c8c3f81d             H +. +. +. +.
c960da58             H +. +. +C +C
caf9ead2             H +. +. +. +C
ccb36322             H +. +. +. +.
d52b4f67             H +. +. -B -B
dccbc061             H +. +. +. +.
e01b8e2f             H +. +. +. +.
e47becba             H +. +. +. -B
ec81a493             H -. -. +. -.
f4f1d8a4             H +. +. +. -B
f4f1d8a4_abs         A +. +. +. +.
f8c5f88b             H +. +. +. -B
faba32e5             H +. +. -. -.
```

#### temporal-reasoning

```text
08f4fc43             H +. +. +. +.
0bb5a684             H +. +. -B +C
0bc8ad92             H -0 -2 -2 -2
0bc8ad93             H -. -2 -2 -2
0db4c65d             H +. +. +. +.
2a1811e2             H -1 -1 -1 -1
2c63a862             H -1 -1 -1 -1
2ebe6c90             H -1 +1 +1 +1
2ebe6c92             H +. +. -2 -2
370a8ff4             H -. +. -C -C
4dfccbf7             H -. -. -. -C
4dfccbf8             M -1 -1 -1 -1
5e1b23de             H -1 -1 -1 -1
6613b389             H +. +. +. +.
6e984301             H -. +. +C +C
6e984302             H -3 -2 -2 -0
71017276             H +. +. -. -B
71017277             M -1 -1 -1 -1
8077ef71             H +2 +. +2 +2
8c18457d             H -. +. -. -.
982b5123             H +. -0 -0 -B
982b5123_abs         A +. +. +. +.
993da5e2             H -1 -1 -1 -1
9a707b81             H -3 -2 -2 -2
9a707b82             H -2 -1 -1 -1
a3045048             H -0 -2 -. -2
a3838d2b             H -2 -2 -2 -1
af082822             H +. -2 +. -.
b29f3365             H -. -. -. -.
b46e15ed             H -1 -1 -1 -1
b46e15ee             H +. +. +. -.
b9cfe692             H +. +. +. +.
bbf86515             H -1 -1 -1 -1
bcbe585f             H +. +. -B -B
c8090214             H -3 -3 -2 -B
c8090214_abs         A +. +. +. +.
c9f37c46             H +. -. +. +.
cc6d1ec1             H -3 -3 -3 -3
d01c6aa8             H -1 -1 -1 -1
dcfa8644             H +. +. +. +.
e4e14d04             H -3 -3 -0 -.
eac54adc             H -2 -2 -2 -2
eac54add             M -1 -1 -1 -1
f0853d11             H +. +. +C +C
gpt4_0a05b494        H -. +. -. -.
gpt4_0b2f1d21        H +. +. +. +.
gpt4_18c2b244        H +. +. +. +.
gpt4_1916e0ea        H -1 -1 -1 -1
gpt4_1a1dc16d        H -. -2 -. -2
gpt4_1d4ab0c9        H +. +. +. +C
gpt4_1d80365e        H -3 -2 -2 -.
gpt4_1e4a8aeb        H -. +. +. -.
gpt4_1e4a8aec        H -. -2 -1 -2
gpt4_213fd887        H +. +. +. +.
gpt4_21adecb5        H -1 -1 -1 -1
gpt4_2312f94c        H -. -. +. +.
gpt4_2487a7cb        H -1 -1 -1 -1
gpt4_2655b836        H +. +. -2 +.
gpt4_2c50253f        H -1 -1 -1 -1
gpt4_2d58bcd6        H +. +. +. +.
gpt4_2f56ae70        H -3 -2 -2 -2
gpt4_2f584639        H +. +. -. +.
gpt4_385a5000        H -2 -. -. -B
gpt4_45189cb4        H -1 -1 -1 -1
gpt4_468eb063        M -1 -1 -1 -1
gpt4_468eb064        M -1 -1 -1 -1
gpt4_483dd43c        H -. -. -. -.
gpt4_4929293a        H +. -. +. +.
gpt4_4929293b        H -. -. -. -.
gpt4_4cd9eba1        H +. -. +. -B
gpt4_4edbafa2        H +. +. +. +.
gpt4_4ef30696        H +. +. +. +.
gpt4_4fc4f797        H -1 -1 -1 -1
gpt4_5438fa52        H -1 -1 -1 -1
gpt4_59149c77        H +. +. +. -.
gpt4_59149c78        H -1 -1 -1 -1
gpt4_5dcc0aab        H +. +. -B -B
gpt4_61e13b3c        H -2 +. -. +C
gpt4_65aabe59        H -. -4 -2 -2
gpt4_68e94287        H +. +. +. +.
gpt4_68e94288        H +. -2 -2 -2
gpt4_6dc9b45b        H +. +. +. +.
gpt4_6ed717ea        H +. +. +. +.
gpt4_70e84552        H -. -. -. +.
gpt4_70e84552_abs    A +. +. +. +.
gpt4_74aed68e        H -. +. -2 +C
gpt4_76048e76        H +. +. +. +.
gpt4_78cf46a3        H +. +. +. +.
gpt4_7a0daae1        H -1 -1 -1 -1
gpt4_7abb270c        H -1 -1 -1 -1
gpt4_7bc6cf22        H +. +. +. +.
gpt4_7ca326fa        H +. -. +. +.
gpt4_7ddcf75f        H +. +. +. -B
gpt4_7de946e7        H +. +. +. +.
gpt4_7f6b06db        H -1 -1 -1 -1
gpt4_8279ba02        H -1 -1 -1 -1
gpt4_8279ba03        M -1 -1 -1 -1
gpt4_85da3956        H +. -. -. +0
gpt4_88806d6e        H +. +. +. +.
gpt4_8c8961ae        H +. +. +. +.
gpt4_8e165409        H +. +. +C +C
gpt4_93159ced        H -1 -1 -1 -1
gpt4_93159ced_abs    A +. +. +. +.
gpt4_93f6379c        H +. +. +. +.
gpt4_98f46fc6        H -3 -1 -2 -1
gpt4_9a159967        H +4 -4 -1 -1
gpt4_a1b77f9c        H -1 -1 -0 -0
gpt4_a2d1d1f6        H +. +. -B -B
gpt4_af6db32f        H +. +. +. -B
gpt4_b0863698        H +. +. +. +.
gpt4_b4a80587        H -. -. -. -.
gpt4_b5700ca0        H +. +. -2 -2
gpt4_b5700ca9        H -. +. -B -B
gpt4_c27434e8        H +. +. +. +.
gpt4_c27434e8_abs    A +. +. -. +.
gpt4_cd90e484        H -3 -2 -2 -B
gpt4_d31cdae3        H +. -. +. +.
gpt4_d6585ce8        H -3 -. -2 -2
gpt4_d6585ce9        H -0 -. -2 -2
gpt4_d9af6064        H +. +. +. +.
gpt4_e061b84f        H -1 -1 -1 -1
gpt4_e061b84g        M -1 -1 -1 -1
gpt4_e072b769        H +1 +1 +1 -1
gpt4_e414231e        H +. +. +C +C
gpt4_e414231f        H -. -. -. -.
gpt4_ec93e27f        H +. +. +. +.
gpt4_f420262c        H -. -. -. -.
gpt4_f420262d        H -1 -1 -1 -1
gpt4_f49edff3        H +. +. -. -.
gpt4_fa19884c        H +. +. -. -.
gpt4_fa19884d        H -0 -. +0 +.
gpt4_fe651585        H -. +. -. +.
gpt4_fe651585_abs    A +. +. +. +.
```

#### formal papers 2023

```text
1383                 H 2 2 . .
1338                 H 0 0 0 0
```

#### git evolution

```text
529                  H 1 0 0 0
409                  H 1 2 2 2
460                  H 1 1 0 1
406                  H 2 2 1 1
586                  H 1 1 1 1
445                  H 2 . . .
451                  H 1 0 1 1
532                  H 2 2 2 1
571                  H 1 1 1 1
573                  H 0 . . 0
440                  H 1 1 1 1
499                  H 1 1 1 1
538                  H 0 1 1 1
```

#### longmemeval s

```text
162                  M 1 1 1 1
108                  M 1 1 . 1
285                  M 1 1 1 1
192                  H 0 0 0 0
196                  M . 0 0 .
64                   M 1 1 1 1
140                  H 0 . . 0
131                  H . . 1 3
228                  H 0 0 0 0
207                  H 1 1 1 1
99                   M 2 3 . 1
391                  H . 0 0 .
12                   M . . . 1
238                  M . . 1 1
```

#### memoryagentbench

```text
1240                 M 1 1 1 1
1178                 M 1 1 1 1
1307                 H 1 2 2 .
1256                 M 1 1 1 1
1308                 M 1 1 1 1
1168                 M 1 1 1 1
1136                 M 2 2 2 B
1272                 M 1 1 1 1
1182                 M 2 . . 2
1255                 M 1 1 1 1
1250                 M 1 1 1 1
1232                 M 1 1 1 1
1224                 M 1 1 1 1
```

#### personamem

```text
983                  H 1 1 7 7
1038                 M 3 1 2 2
1047                 H 1 1 1 1
850                  H 3 0 0 2
870                  H 1 7 . 7
943                  H . 2 . .
1066                 H . 2 . .
1079                 H 1 1 1 1
1022                 M . 2 2 2
1005                 M 7 7 2 .
1012                 M . 0 . .
```

#### swe

```text
809                  M 2 . . .
776                  H 2 2 . .
831                  M 0 . 0 .
```
