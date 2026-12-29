# qwen4_stage2_mhsp_v2_student_a1 (A1 — `v9a_discrim`)

## Parent & Selection Basis

- **Selected Parent:** `qwen4_stage1_text_teacher_v44bal7_v9a / checkpoint-120` (`adapter_model.safetensors` SHA-256 `fcd42b9131933d57...`)
- **Parent Text-RAG (`prompt_text_rag`):** `52.20%` (`261/500`, `non_abs 50.43%`, `_abs 24/30 [80.0%]`, `FA 25.96% [122/470]`, `KU 71.79% [56/78]` ALL-TIME RECORD)
- **Parent Zero-Shot (`mhsp_v2_k4v8_l35q8_rec8`):** `51.80%` (`259/500`, `D = 2 [-0.40pp]`, `non_abs 49.79%`, `_abs 25/30 [83.3%]`, `FA 25.32% [119/470]`, `KU 69.23% [54/78]`)
- **Parent Gates:** `GenCap-192 = 35/40 (87.5%)`, `Locked-120 RAG = 0.2555/0.2480/0.7667`, `Locked-120 ZS = 0.2188/0.2503/0.7417` (`hit_limit = 72` on LME-500, `words = 32.9`)

## Post-Teacher Tweaks Applied

v9a/ckpt-120 dual-arm (T=261/500 52.20% RAG, Z=259/500 51.80% ZS, D=2 [-0.40pp], KU=71.79%/69.23% RECORD, _abs=24/25 of 30, FA=25.96%/25.32% [119-122 FAs], GC=35/40, hit_limit=72, L120 sym 0.2555->0.2188 [-0.0367]): Triggered (1) FA>8% -> remove 8 suff pairs (48+48->40+40, returning +8 MS/+8 TR), refusal UL 0.22/0.55 (P7), hard_pos_brier 0.050, soften neg Brier 0.40 / tok2 0.25; (2) L120 sym codec drop -0.0367>=0.025 -> +16 code draws (96->112, -8 MS/-8 TR), block CE 1.35; (3) GC<=35 -> plain_anchor 0.85/0.90, empty_anchor 0.30/0.35; (4) verbosity/hit_limit=72 -> cap max_nl_target_tokens=112 + selective w21_conclusion; (5) D=2<=5 behavioral priority -> priv_kl=0.15.

## Training Contract

- **Codec:** `mhsp_v2_k4v8_l35q8_rec8` (QSA K4/V8, layer 35 K8/V8, GDN recurrent `int8_g32`, exact Two-Pass VJP + STE)
- **Adapter Scope:** Qwen4 QSA layers `[3, 7, 11, 15, 19, 23, 27, 31, 35, 39]`, `q_proj/k_proj/v_proj/o_proj`, `r=64, alpha=128` (`13,762,560` params, `80` FP32 tensors); frozen `teacher` adapter = `v9a/checkpoint-120`
- **Data Boundary:** 100% `v44_balanced_v7` `commercial_clean` only (`cf_mix_ratio = 0.0`, zero external CF)
- **Schedule:** `lr = 3e-06`, `warmup_steps = 4`, `max_steps = 40` (`640` draws), `save_steps = 5`, cosine decay to `10%`, `state/text = 11/5`, `max_nl_target_tokens = 112`
- **Losses:** `priv_kl = 0.15` (filtered ordinary NL state rows only), `anti_refusal = 0.22/0.55`, `abstain_brier = 0.4`, `tok2_margin = 0.25`, `hard_pos_brier = 0.05`, `plain_anchor = 0.85/0.9`, `empty_anchor = 0.3/0.35`
- **CE Multipliers:** `{"multi_session": 1.15, "temporal": 1.15, "preference": 1.0, "single_session": 1.0, "conflict": 1.2, "update_pair": 1.35, "sufficiency_positive": 1.1, "negative": 1.25, "block": 1.35}`
- **Per-640 Quotas:** `MS=128`, `TR=112`, `Pref=32`, `SS=32u/16a`, `Code=112`, `Conflict=32`, `Suff=40+40`, `Upd=48+48`

## Verified CPU Replay & Fast-Fail Gates

- **Deterministic Stream Replay SHA-256:** `9f30c43375c23ac4694a8cee28949f0016e2571bc2b62a8edcfa04080b23b305` (`640` draws, `state=440`, `text=200`, `priv_kl_eligible=176`, `ref_ul_draws=203`, `step-20 resume bit-equal`)
- **Canary Target:** `target_correct = 287` (`57.40%+`), sequential stops `<=43/100`, `<=70/150`, `<=126/250`, Gate 1 `GenCap >= 36/40`, Gate 2 `Locked-120 >= 0.250/0.270/0.940` (`0` invalid/bare).
