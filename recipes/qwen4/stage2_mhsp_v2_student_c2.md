# qwen4_stage2_mhsp_v2_student_c2 (C2 — `v9c_recover`)

## Parent & Selection Basis

- **Selected Parent:** `qwen4_stage1_text_teacher_v44bal7_v9c / checkpoint-25` (`adapter_model.safetensors` SHA-256 `f8f79d9f7c4c1a35...`)
- **Parent Text-RAG (`prompt_text_rag`):** `58.40%` (`292/500`, `non_abs 59.36%`, `_abs 13/30`, `FA 3.62%`, `KU 66.67%`, `temp 49.62%`, `ms 41.35%`, `pref 43.33%`)
- **Parent Zero-Shot (`mhsp_v2_k4v8_l35q8_rec8`):** `55.80%` (`279/500`, `non_abs 56.81%`, `_abs 12/30`, `FA 1.91%`, `KU 64.10%`, `temp 43.61%`, `ms 39.10%`, `pref 36.67%`)
- **Parent Gates:** `GenCap-192 = 38/40 (95.0%)`, `Locked-120 RAG = 0.3000/0.3144/0.9833`, `Locked-120 ZS = 0.2841/0.3030/0.9917` (`0` truncations)
- **Compression Gap (`D = T - Z`):** `13` correct answers (`-2.60pp`), with largest codec drop on `temporal` (`-6.01pp`) and `ss-pref` (`-6.66pp`).

## Post-Teacher Tweaks Applied

v9c/ckpt-25 dual-arm (T=292/500 58.40% RAG, Z=279/500 55.80% ZS, D=13, GC=38/40, temporal 49.62%->43.61% [-6.01pp]): Triggered (1) _abs<18 & FA<=8% -> refusal UL 0.20/0.55->0.10/0.30, abstention Brier 0.50->0.65; (2) KU<55/78 -> +8 update pairs, update_pair CE 1.35->1.60; (3) temporal weak (-6.01pp under codec) -> +8 MS/+8 TR (-8 conflict/-8 code, staying at floors 24 conflict / 104 code), MS & TR CE 1.15->1.25. LR 2.5e-6, 11/5 state/text, priv_kl=0.30 (filtered ordinary NL positives only).

## Training Contract

- **Codec:** `mhsp_v2_k4v8_l35q8_rec8` (QSA K4/V8, layer 35 K8/V8, GDN recurrent `int8_g32`, exact Two-Pass VJP + STE)
- **Adapter Scope:** Qwen4 QSA layers `[3, 7, 11, 15, 19, 23, 27, 31, 35, 39]`, `q_proj/k_proj/v_proj/o_proj`, `r=64, alpha=128` (`13,762,560` params, `80` FP32 tensors); frozen `teacher` adapter = `v9c/checkpoint-25`
- **Data Boundary:** 100% `v44_balanced_v7` `commercial_clean` only (`cf_mix_ratio = 0.0`, zero external CF)
- **Schedule:** `lr = 2.5e-06`, `warmup_steps = 4`, `max_steps = 40` (`640` draws), `save_steps = 5`, cosine decay to `10%`, `state/text = 11/5`
- **Losses:** `priv_kl = 0.3` (ordinary clean-support NL state rows only, refusal-filtered), `full_doc_kl = 0.0`, `anti_refusal = 0.1/0.3`, `abstain_brier = 0.65`, `tok2_margin = 0.35`, `hard_pos_brier = 0.04`, `plain_anchor = 0.75/0.9`, `empty_anchor = 0.25/0.35`
- **CE Multipliers:** `{"multi_session": 1.25, "temporal": 1.25, "preference": 1.0, "single_session": 1.0, "conflict": 1.2, "update_pair": 1.6, "sufficiency_positive": 1.15, "negative": 1.2, "block": 1.3}`
- **Per-640 Quotas (2x 320-draw intervals):** `MS=128`, `TR=112`, `Pref=32`, `SS=32u/16a`, `Code=104`, `Conflict=24`, `Suff=40+40`, `Upd=56+56`

## Verified CPU Replay & Fast-Fail Gates

- **Deterministic Stream Replay SHA-256:** `cbf794c157f579d32ec80ffb6994ca8fd81319347a5035e9cbff31508ddae7c3` (`640` draws, `state=440`, `text=200`, `priv_kl_eligible=178`, `ref_ul_draws=92`, `step-20 resume bit-equal`)
- **Canary Target:** `target_correct = 287` (`57.40%+`, strictly beating Provisional Champion `student_v3/ckpt-20` `286/500`), sequential futility stops `<=43/100`, `<=70/150`, `<=126/250`, Gate 1 `GenCap >= 37/40`, Gate 2 `Locked-120 >= 0.280/0.305/0.950` (`0` invalid/bare/ctrl, `<=2` truncations).
