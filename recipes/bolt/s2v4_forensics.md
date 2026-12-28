# Bolt E4B Stage-2 Student v4 (`s2v4`) Forensic Audit

Quantitative trace, training-telemetry, and comparator audit of `stage2_student_from_r64_v44bal4_v4` (`r=32`, uniform `lr=5e-5`, cold-started from unrotated BF16 Bolt E4B with `--privileged-clean-support-kl-weight 0.05` off the `268/500` Stage-1 v3 teacher `adapter_final`).

## 1. Executive Summary

`s2v4` resolved `s2v3`'s 10× MLP LR starvation (`176 -> 231/500`, `+55` Wu 2025 questions), cleared `GenCap >= 36/40` across every evaluated checkpoint (`90`, `120`, `150`), passed `Unseen OOD 50/50` (`25/25` BF16 + `25/25` `l23q8_restq4`, `0` leaks), passed full 12-condition `Suite 1` (`0/1,200` front-gated leaks), and reached `HP500 KV 0.3785` (`FA 0.40%`). However, `s2v4` stalled `16` questions below the `247/500` Wu 2025 champion gate, remained `3` questions above the `<= 5.0%` false-abstention gate (`5.53% = 26/470`), and degraded monotonically on canonical `Locked-120` (`0.1832 -> 0.1635 -> 0.1595` symbol F1).

Four measurable root causes account for both gaps:

1. **Negligible teacher signal on cold-started `r=32` (`2.7%` of CE loss):** `s2v4` applied `privileged_clean_support_kl` on `1,320` KV microbatches (`1` CE fallback), but `mean_privileged_clean_support_kl = 0.155421` scaled by `0.05` contributed only **`0.00777`** against `mean_kv_loss = 0.280301` (`mean_text_rag_loss = 0.253329`). Consequently, `s2v4_s120` (`231/500`) behaved almost identically to zero-teacher `direct_r32_kv70_text30_v44bal4` (`232/500`), leaving a `-37` question gap to its `268/500` `r=64` Stage-1 v3 text teacher.
2. **Verbatim supporting code excerpts disappeared (`0/20` formal, `0/20` git at step 150):** On canonical `Locked-120`, `w21_direct_mixed_kv75_text25_r16_s150` reached `0.3089 symF1 / 0.2895 ansF1` by emitting fenced supporting excerpts on `20/20` `formal`, `19/20` `git`, and `17/20` `swe` prompts. Because `v44_balanced_v4` code targets are terse 1–4 word answers without verbatim code blocks, `s2v4` emitted `0/20` fenced `formal` blocks at every checkpoint and dropped `git` fenced blocks from `6/20 -> 0/20` (`git symF1 0.1330 -> 0.0538`).
3. **Abstention dosage (`51/2,400 = 2.13%`) kept FA `3–4` questions above the `5.0%` gate:** `s2v4_s120` recorded `FA = 5.53% (26/470)` and `s2v4_s90` recorded `FA = 5.74% (27/470)`, rising to `8.72%` at `s150` while `_abs` remained well above the `9/30` floor (`14/30` at `s90/s120`, `18/30` at `s150`).
4. **Numeric `[mem:<id>]` shortcut in 8-chunk packs:** Unremapped training rows allow a `min_id` bias across 8-chunk packs unless block IDs are randomly remapped per example.

## 2. Per-Question Wu 2025 Diff (`Stage-1 v3 adapter_final` vs Comparators)

All runs evaluated on identical `500/500` packed inputs (`inv=0`, local HF `Qwen/Qwen2.5-14B-Instruct` judge):

| Run | Overall | Both OK | Teacher-Win / Run-Loss (FA) | Run-Win / Teacher-Loss | Net vs Teacher |
|---|---:|---:|---:|---:|---:|
| `stage1_v3 adapter_final` (text teacher) | `268/500 (53.60%)` | `268` | `0` | `0` | `0` |
| `s2v4_s90` (`l23q8_restq4`) | `230/500 (46.00%)` | `191` | `77` (`FA=3`) | `39` | `-38` |
| `s2v4_s120` (`l23q8_restq4`) | `231/500 (46.20%)` | `199` | `69` (`FA=4`) | `32` | `-37` |
| `s2v4_s150` (`l23q8_restq4`) | `226/500 (45.20%)` | `194` | `74` (`FA=7`) | `32` | `-42` |
| `direct_r32_v44bal4 s150` (zero-teacher) | `232/500 (46.40%)` | `193` | `75` (`FA=7`) | `39` | `-36` |

### Category Breakdown of `s2v4_s120` vs Stage-1 v3 (`69` Lost vs `32` Won, Net `-37`)

| Category | Teacher-Win / `s2v4_s120`-Loss | `s2v4_s120`-Win / Teacher-Loss | Net |
|---|---:|---:|---:|
| `knowledge-update` | `18` | `8` | `-10` |
| `temporal-reasoning` | `17` | `9` | `-8` |
| `multi-session` | `15` | `9` | `-6` |
| `single-session-user` | `6` | `0` | `-6` |
| `*_abs` (unanswerables) | `9` | `2` | `-7` |
| `single-session-preference` | `3` | `2` | `-1` |
| `single-session-assistant` | `1` | `2` | `+1` |

Only `4/69` losses on `s2v4_s120` (`3/77` on `s2v4_s90`) were false abstentions. The dominant gap is multi-document reasoning and synthesis (`knowledge-update`, `temporal-reasoning`, `multi-session`, `single-session-user`) that the cold-started `r=32` student failed to inherit under `0.05` clean-support KL.

## 3. Canonical `Locked-120` Per-Domain & Fenced-Excerpt Diff

| Run | `symF1` | `ansF1` | `abs` | Avg Words | Fenced (`formal` / `git` / `swe`) | `formal` sym/ans | `git` sym/ans | `swe` sym/ans |
|---|---:|---:|---:|---:|---|---:|---:|---:|
| `w21_direct_mixed s150` | `0.3089` | `0.2895` | `0.9833` | `55.3` | `20/20` · `19/20` · `17/20` | `0.4123 / 0.3957` | `0.2989 / 0.3735` | `0.1950 / 0.3326` |
| `stage1_v3 adapter_final` | `0.2323` | `0.2379` | `0.9833` | `37.4` | `0/20` · `2/20` · `0/20` | `0.3033 / 0.3817` | `0.2599 / 0.2344` | `0.1189 / 0.1124` |
| `direct_r32_v44bal4 s150` | `0.2057` | `0.2422` | `0.9750` | `37.7` | `0/20` · `6/20` · `4/20` | `0.3097 / 0.3372` | `0.2383 / 0.3289` | `0.0541 / 0.0921` |
| `s2v3 s150` | `0.2017` | `0.2449` | `0.9917` | `36.1` | `0/20` · `3/20` · `2/20` | `0.3778 / 0.3975` | `0.1694 / 0.2752` | `0.0598 / 0.1001` |
| `s2v4 s90` | `0.1832` | `0.2257` | `0.9500` | `33.5` | `0/20` · `4/20` · `0/20` | `0.3072 / 0.2962` | `0.1330 / 0.1650` | `0.1061 / 0.1338` |
| `s2v4 s120` | `0.1635` | `0.2074` | `0.9500` | `34.4` | `0/20` · `6/20` · `0/20` | `0.2791 / 0.2494` | `0.0968 / 0.1790` | `0.1061 / 0.1403` |
| `s2v4 s150` | `0.1595` | `0.1994` | `0.9333` | `31.6` | `0/20` · `0/20` · `1/20` | `0.2669 / 0.2333` | `0.0538 / 0.1213` | `0.1061 / 0.1383` |

`s2v4` held `swe` (`0.1061/0.1403`) at `~2×` `direct_r32_v44bal4`, proving the drop from `s90 -> s150` came specifically from `git` (`0.1330 -> 0.0538`) and `formal` (`0.3072 -> 0.2669`) as `stop_reason=max_new_tokens` shrank (`11 -> 10 -> 4` vs `21` on `w21_s150`) and fenced supporting excerpts vanished.

## 4. `GenCap` & Retired-Hypothesis Compliance

- `stage1_v3 adapter_final`: `35/40` (`misses=['code_03', 'math_09', 'if_03', 'if_04', 'cs_10']`; passes `code_01`).
- `s2v4` (`s90`, `s120`, `s150`): `36/40` (`misses=['code_03', 'if_03', 'if_04', 'cs_10']`; passes `code_01` and `math_09`).
- Per retired rule `HYP-013`, frozen Base Bolt fails `code_01` by `-4.75` logits; on warm-started continuation, `--plain-anchor-teacher adapter` keeps plain-assistant anchor rollouts aligned to the `code_01`-passing adapter while `--empty-anchor-base-teacher` anchors empty-memory grounding.
- Unlike retired `HYP-027` (`b5_ckpt30` `211/500` warm-start with `10×` global-attn LR or `p10b` attn distillation against weak `216/500` `W20`), `s2v5` warm-starts directly from the `268/500` `r=64` Stage-1 v3 text teacher at uniform gentle `lr=4e-6` (`global_attn_lr_mult=1`, `l23_kv_lr_scale=1`, `p10b=0`) with matched `v44_balanced_v4` data.

## 5. Causal Interventions Carried Into `s2v5`

1. **Warm continuation of Stage-1 v3 (`--init-adapter $TEACHER`, `r=64/128`, uniform `lr=4e-6`) + `2×` clean-support KL (`0.10`, `1,347` candidates):** Preserve the teacher's `268/500` reasoning/synthesis representations directly while adapting to `fa_5_11_17_23` (`23:8, 5:4, 11:4, 17:4`, `90%` QAT, `11 KV / 5 text`).
2. **Training-only grounded code excerpts (`+447` rows) + commercial-clean multi-word prose (`+31` rows) + `--symbol-loss-weight 3.5`:** Derived strictly from existing commercial-clean training rows (`mix.jsonl`, `7,931` rows; `123` fenced excerpt draws across 150 steps), directly restoring `formal`/`git`/`swe` verbatim symbol extraction without touching any held-out benchmark.
3. **Random 5-digit `[mem:<id>]` remapping (`seed=516`):** Eliminates numeric `min_id` shortcuts across `mix.jsonl` and `conflict.jsonl` (`94/818 = 11.49%` vs uniform `12.5%`).
4. **Calibrated abstention & refusal suppression (`max_abstain_frac=0.01`, `21/2,400`, `anti_refusal=0.15 × 0.75` + access phrases, `anti_bare_cite_eos=0.35`, `cf_prob=0.30`):** Pulls FA below `<= 5.0%` while preserving `_abs >= 9/30` and zero bare-citation regressions.
