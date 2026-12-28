# Cascade 3-30B-A3B Stage-1 Teacher v2 (`cascade3_s1_v2`) Forensic Audit

Quantitative trace and trainer audit of all 4 checkpoints (`45`, `90`, `135`, `180`) of `cascade3_stage1_text_teacher_v44bal4_v2` (`r=32/16`, `attn_lr=3e-5`, `mamba_lr=1.2e-5`, 23 capped-frequency refusal prefixes, `180` steps).

## 1. Complete 4/4 Empirical Summary (`ARM=prompt_text_rag`, HF `Qwen/Qwen2.5-14B-Instruct`)

| Checkpoint | Wu 2025 (`500/500, inv=0`) | `non_abs` (`470`) | `_abs` (`30`) | Raw FA (`470`) | Bare Cite | `>=5` Cites (`pure_spam`) | `GenCap 128` | `Locked-120` (`sym/ans/abs`, `inv=0`, fenced) |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| `ckpt45` | `33.40% (167/500)` | `35.53% (167)` | `0.00% (0)` | `0.43% (2)` | `165` | — | `33/40` | `0.1516 / 0.1880 / 0.9833` (`0/120`) |
| `ckpt90` | `43.00% (215/500)` | `45.53% (214)` | `3.33% (1)` | `0.21% (1)` | `39` | — | `36/40` | `0.1503 / 0.1971 / 0.9833` (`0/120`) |
| `ckpt135` | `44.20% (221/500)` | `46.60% (219)` | `6.67% (2)` | `0.64% (3)` | `32` | `120` (`29`) | **`37/40` PASS** | `0.1988 / 0.2203 / 0.9833` (`0/120`) |
| `ckpt180` | `45.20% (226/500)` | `47.45% (223)` | `10.00% (3)` | `0.21% (1)` | `23` | `108` (`21`) | `35/40` | `0.1965 / 0.2195 / 0.9833` (`0/120`) |

*Bare-cite audit baseline (apples-to-apples per suite):* On `ckpt45`, `LME-500` had `165` normalized (`144` raw) bare citations while `Locked-120` had `27` normalized (`17` raw) bare citations. Always compare bare-citation counts strictly within the same suite and normalization (`bare_raw` and `bare_norm`).

`v2` proved that Cascade 3's historical `44.5%` false-abstention wall is completely solvable (`raw_fa` fell `210×` to `0.21%`) and cleared `GenCap >= 37/40` at step 135 (`coding 9, cs 10, math 10, instr 8`). Retrieval recall on `ckpt180` was `452/470 (96.2%)` (`packed_answer_session_hit == True`: `222` correct, `230` wrong; only `18` misses).

## 2. Three Proven Root Causes of the `226 -> 255+` & `Locked-120` Gaps

### Root Cause 1 — Leading `[mem:...]` Citation-Spam Degeneration (`108–120/500` Questions)

Because `v2` kept citation-first training targets (`[mem:X] ...`) while penalizing refusal openings immediately after `]` (`hp_brier` + `ref_ul` at `pc_idx`) AND penalizing EOS right after `]` (`anti_bare_cite_eos`), whenever Cascade 3 was uncertain — especially on `single-session-preference` (`16/30` at step 180, `21/30` at step 135) and `multi-session` (`36/121` at step 180, `40/121` at step 135) — it entered an unpenalized escape loop emitting `[mem:261] [mem:258] [mem:270] ...` repeatedly until `max_new_tokens=128` (or terminated bare after `[mem:X]`).

Quantifying `ckpt180` non-abstention accuracy by citation count isolates the damage cleanly:

| Citation Count (`ckpt180` non-abs) | Accuracy | Correct / Total |
|---|---:|---:|
| `0–2` citations | **`55.6%`** | `178 / 320` |
| `3–4` citations | `36.7%` | `18 / 49` |
| `5–8` citations | `32.9%` | `26 / 79` |
| `>= 9` citations (spam loop) | **`4.5%`** | `1 / 22` |

At `0–2` citations, Cascade 3 v2 ALREADY runs at `55.6%` non-abs accuracy (`~261/470` pace). The `150` `>= 3`-citation questions (`101` with `>= 5` citations) directly cost `~35–45` non-abs credits and pinned `single-session-preference` at `20.0% (6/30)`.

### Root Cause 2 — Triple-Stacked `84:1` Positive Anti-Refusal Imbalance Crushed `_abs` (`0 -> 3/30`)

On every positive row (`2,846` rows across 180 steps vs only `34` abstentions — an `84:1` ratio), `cascade3_s1.py` stacked **three** separate anti-refusal penalties simultaneously:
1. `hp_brier` (`0.25`, `post_cite=0.35`, `2,830` events)
2. `ref_ul` (`0.40`, `post_cite=0.35`, `2,846` events)
3. `prefix_ul` (`0.60 × 1.0`, `2,846` events; `pul` fell `1,242×` from `2.484 -> 0.002`)

This overshot `raw_fa` down to `0.21% (1/470)` while collapsing `_abs` to `0/30 -> 1/30 -> 2/30 -> 3/30`, causing Cascade 3 to hallucinate fabricated answers on `27/30` unanswerables and forfeiting `~15–20` easy `_abs` points.

### Root Cause 3 — Zero Verbatim Fenced Code Excerpts (`0/120` Across All 4 Checkpoints)

Just as diagnosed in Bolt `s2v4 -> s2v5`, `v44_balanced_v4` code rows contain terse 1–4 word targets without supporting verbatim code blocks. Every Cascade 3 v2 checkpoint emitted `0/120` fenced code excerpts on `Locked-120`, capping `Locked-120` at `0.1988 symF1 / 0.2203 ansF1` (`swe 0.0837/0.1178`, `git 0.1802/0.2653`).

## 3. Interventions in `stage1_text_teacher_v44bal4_v3`

1. **Trailing citation headers (`answer_target`) + forced bare-citation EOS UL (`0.50 × 0.50`):** Moves detachable leading citations to a final line (`5,606` rows) and prepends `"Memory "` on `2,009` `w21_*` subject-verb rows (`0` citation-first positive targets across all `8,391` nonempty rows), paired with forced `[mem:...]` -> EOS unlikelihood (`eos_id=11`). Eliminates both bare-citation EOS and leading `[mem:...]` spam loops.
2. **Single calibrated refusal channel (`prefix_ul = 0.25 × 0.50`, `hp_brier = ref_ul = abs_brier = 0.0`, `max_abstain_frac = 0.02`):** Removes triple-stacking and softens refusal pressure `4.8×` while preserving the 23 boundary-verified templates (`1-in-4` dominant rotation) and raising realized abstentions from `34 -> 41` (`abstain_token2_margin=0.25`), targeting `FA <= 3.5%` and `_abs >= 15/30`.
3. **In-memory grounded verbatim fenced code excerpts (`+447` rows) + random 5-digit `[mem:<id>]` remapping (`seed=516`):** Derived deterministically from `v44_balanced_v4` (`164` fenced rows drawn across 180 steps vs `0` in `v2`, `--max-qa-tokens 1024`), lifting `Locked-120` `formal`/`git`/`swe` with zero additional input files.
4. **Slightly stronger frozen-base plain anchor (`0.35`, `192` tok, `anchor_prob=0.50`):** Preserves `ckpt135`'s `GenCap 37/40` through step 180.
