# qwen4_stage2_mhsp_v2_student_b1 (B1 — `v9b_reason`)

## Parent & Selection Basis

- **Selected Parent:** `qwen4_stage1_text_teacher_v44bal7_v9b / checkpoint-140` (`adapter_model.safetensors` SHA-256 `688419652ed976f0...`)
- **Parent Zero-Shot (`mhsp_v2_k4v8_l35q8_rec8`):** **`56.60%`** (`283/500`, **`+1.60pp` > Text-RAG**, ALL-TIME Stage-1 ZS record, `non_abs 55.32%`, `_abs 23/30 [76.7%]`, `FA 20.43% [96/470]`, `KU 58.97%`, `temp 47.37%`, `ms 41.35%`, `pref 40.00%`)
- **Parent Text-RAG (`prompt_text_rag`):** `55.00%` (`275/500`, `non_abs 54.26%`, `_abs 20/30 [66.7%]`, `FA 17.87% [84/470]`)
- **Parent Gates:** `GenCap-192 = 38/40 (95.0%)` ALL-TIME RECORD, `Locked-120 ZS = 0.2911/0.2733/0.9000` > `RAG 0.2626/0.2729/0.9000`, `0/0/0/0/0` `#1926` telemetry on BOTH arms.

## Post-Teacher Tweaks Applied

v9b/ckpt-140 dual-arm (Z=283/500 56.60% ZS > T=275/500 55.00% RAG [+1.60pp Z>T!], GC=38/40 RECORD, L120 ZS 0.2911 > RAG 0.2626, 0/0/0/0/0 telemetry, _abs=23/30, FA=20.43% [96/470], KU=46/78): Triggered (1) Z>T -> light priv_kl=0.15 (avoid pulling ZS back to weaker text arm); (2) FA>8% -> P13 refusal UL 0.25/0.60, hard_pos_brier 0.045, soften neg Brier 0.35 / tok2 0.20 to unlock 96 FAs while holding _abs>=19/30; (3) KU<55/78 (46/78) -> +8 update pairs (32+32->40+40, -8 MS/-8 TR), update_pair CE 1.45; preserves w21_conclusion_mode=disabled (full reasoning) & code_fenced=true.

## Training Contract

- **Codec:** `mhsp_v2_k4v8_l35q8_rec8` (QSA K4/V8, layer 35 K8/V8, GDN recurrent `int8_g32`, exact Two-Pass VJP + STE)
- **Adapter Scope:** Qwen4 QSA layers `[3, 7, 11, 15, 19, 23, 27, 31, 35, 39]`, `q_proj/k_proj/v_proj/o_proj`, `r=64, alpha=128` (`13,762,560` params, `80` FP32 tensors); frozen `teacher` adapter = `v9b/checkpoint-140`
- **Data Boundary:** 100% `v44_balanced_v7` `commercial_clean` only (`cf_mix_ratio = 0.0`, zero external CF)
- **Schedule:** `lr = 2.5e-06`, `warmup_steps = 4`, `max_steps = 40` (`640` draws), `save_steps = 5`, cosine decay to `10%`, `state/text = 11/5`, `w21_conclusion = disabled`, `code_fenced = True`, `max_nl_target_tokens = 128`
- **Losses:** `priv_kl = 0.15`, `full_doc_kl = 0.0`, `anti_refusal = 0.25/0.6`, `abstain_brier = 0.35`, `tok2_margin = 0.2`, `hard_pos_brier = 0.045`, `plain_anchor = 0.65/0.85`, `empty_anchor = 0.2/0.3`
- **CE Multipliers:** `{"multi_session": 1.3, "temporal": 1.3, "preference": 1.1, "single_session": 1.0, "conflict": 1.2, "update_pair": 1.45, "sufficiency_positive": 1.0, "negative": 1.15, "block": 1.25}`
- **Per-640 Quotas:** `MS=152`, `TR=136`, `Pref=40`, `SS=32u/16a`, `Code=96`, `Conflict=24`, `Suff=32+32`, `Upd=40+40`

## Verified CPU Replay & Fast-Fail Gates

- **Deterministic Stream Replay SHA-256:** `a7f3d6e120fdf08a3a506a7447aed0ce559220cb89beadaead97127af628076a` (`640` draws, `state=440`, `text=200`, `priv_kl_eligible=237`, `full_doc_kl_eligible=0`, `ref_ul_draws=235`, `step-20 resume bit-equal`)
- **Canary Target:** `target_correct = 287` (`57.40%+`), sequential stops `<=43/100`, `<=70/150`, `<=126/250`, Gate 1 `GenCap >= 36/40`, Gate 2 `Locked-120 >= 0.250/0.270/0.940` (`0` invalid/bare).
