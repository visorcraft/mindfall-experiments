# qwen4_stage2_mhsp_v2_student_b1r (Wave-4 `B1R` — Low-FA `v9b/140` Reasoning Student)

## Motivation & Forensic Basis

- **Parent:** `qwen4_stage1_text_teacher_v44bal7_v9b / checkpoint-140` (`688419652ed976f0...`, ZS `56.60%`, `GC 38/40`, `0/0/0/0/0`).
- **Wave-3 `B1` Evidence:** `B1 / checkpoint-40` hit **`58.20%` (`291/500`)** with ALL-TIME `temporal = 54.89%`, `KU = 66.67%`, and `_abs = 24/30`, while **still losing `98` answerable questions to sticky `FA = 20.85%`** (`B1/35`: `57.80%`, `0/0/0/0/0`, `FA = 19.15%`).
- **Trace Audit of `B1/40`'s FAs:** `~65%` began with `"I cannot determine"`, `~10%` `"I cannot answer"`, `~9%` `"I'm sorry"` (missing from `P13`), and `~3%` `"I cannot find"`; `0%` began with `"I can only..."` (which consumed `40%` of `B1`'s `P13` UL budget).

## Surgical Low-FA Interventions (`B1 -> B1R`)

Wave-4 low-FA B1R off v9b/checkpoint-140 (688419652ed976f0) targeting >=60.0% Wu25 with FA <= 8%. Forensic trace audit of B1/checkpoint-40 (58.20% [291/500], record temporal 54.89%, KU 66.67%, _abs 24/30, FA 20.85% [98/470]) showed 90+ FAs concentrated on 'I cannot determine' (~65%), 'I cannot answer' (~10%), 'I\'m sorry' (~9%, absent from P13!), and 'I cannot find' (~3%), while priv_kl=0.15 pulled B1 back to v9b/140's 20.4% FA and B1's neg Brier (0.35) + tok2 (0.20) + 5% neg quota neutralized ref_ul=0.25/0.60. Surgical B1R fixes: (1) priv_kl=0.0 (zero pull back to high-FA teacher); (2) concentrated 6-prefix P6_B1R UL (50% 'I cannot determine', 18% 'I cannot answer', 14% 'I\'m sorry', 8% 'I cannot find', 10% 'I can only...' guardrails) at 0.55/0.80 + hard_pos_brier=0.080; (3) reduce neg share 5.0%->3.75% (suff_pair 24+24, returning +8 MS/+8 TR -> 160 MS/144 TR), soften neg calibration (brier=0.15, tok2=0.10, neg CE=1.00) while boosting suff_pair_pos CE=1.35; (4) lr=3.5e-6 (seed=155) with strong stock anchors (plain=0.85/0.90, empty=0.30/0.35) to preserve GC>=36/40 & 0/0/0 hygiene while preserving B1's full reasoning (w21_conclusion=disabled, code_fenced=true, upd=40+40 CE 1.45).

## Training Contract

- **Codec:** `mhsp_v2_k4v8_l35q8_rec8` (QSA K4/V8, layer 35 K8/V8, GDN recurrent `int8_g32`, exact Two-Pass VJP + STE)
- **Data Boundary:** 100% `v44_balanced_v7` `commercial_clean` only (`cf_mix_ratio = 0.0`, zero external CF)
- **Schedule:** `lr = 3.5e-06`, `warmup_steps = 4`, `max_steps = 40` (`640` draws), `save_steps = 5`, `seed = 155`, `state/text = 11/5`, `w21_conclusion = disabled`, `code_fenced = True`
- **Losses:** `priv_kl = 0.0`, `full_doc_kl = 0.0`, `P6_B1R anti_refusal = 0.55/0.8`, `hard_pos_brier = 0.08`, `abstain_brier = 0.15`, `tok2_margin = 0.1`, `plain_anchor = 0.85/0.9`, `empty_anchor = 0.3/0.35`, `bare_eos = 0.50/1.0`, `repeat_cite = 0.35/1.0`
- **CE Multipliers:** `{"multi_session": 1.3, "temporal": 1.3, "preference": 1.15, "single_session": 1.0, "conflict": 1.2, "update_pair": 1.45, "sufficiency_positive": 1.35, "negative": 1.0, "block": 1.3}`
- **Per-640 Quotas:** `MS=160`, `TR=144`, `Pref=40`, `SS=32u/16a`, `Code=96`, `Conflict=24`, `Suff=24+24 (3.75% neg)`, `Upd=40+40`

## Verified CPU Replay & Fast-Fail Gates

- **Deterministic Stream Replay SHA-256:** `f809bd4901a694b27e46b8a31464503b5d1d70b148a951fa7afe519ede452778` (`640` draws, `state=440`, `text=200`, `negatives=24`, `ref_ul_draws=328`, `step-20 resume bit-equal`)
- **Canary Target:** `target_correct = 295` (`59.00%+`, strictly beating Final Champion `C2/35` `294/500`), aiming for **`>= 60.0%` (`300+/500`)** with **`FA <= 8%`**, `GC >= 36/40`, `0/0/0` hygiene.
