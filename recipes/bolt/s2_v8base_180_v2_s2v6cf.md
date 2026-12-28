# Bolt E4B Stage 2 | s2_v8base_180_v2_s2v6cf

Use the [recipe](s2_v8base_180_v2_s2v6cf.json) on `npG4-uk7`. Run `preflight_bash` before training with a fresh output directory. Both initialization and the frozen teacher use `s2_v8base_180_v2/adapter_final` at rank 32 and alpha 64.

## Training

Train for 100 steps at `4e-6` with 16 accumulated examples per update and save every 10 steps. The v7 mix doubles W21 multi-session aggregation and temporal reasoning to 1,600 rows each, triples conflict SFT and restores CF mixing at 0.115 with unlikelihood weight 0.10. U-shape packing places gold at rank zero with probability 0.85.

The adapter plain anchor uses weight 0.22, probability 0.35 and a 48-token limit. The base empty anchor uses weight 0.25 and probability 0.35. Anti-refusal includes access phrases at weight 0.20 and probability 0.80.

## CPU verification

The teacher, trainer, protocol, training inputs, CF428 pairs and 1,600-row W21 slice matched their pinned hashes. With seed 217 and cap seed 410, the 0.010 cap reduced 339 abstentions in 11,945 rows to 117 in 11,723 (0.998%). The survivors comprised 101 `w21_nearmiss_abs_twin` and 16 `personal_missing` rows. None of the 1,374 CF rows were abstentions. All 1,400 code blocks survived eval packing verbatim, with at most 232 answer tokens including EOS.

## Registry

The check used the committed Bolt snapshot at `c67404b` with `stage1` in the knobs because this CLI rejects `--stage`. It returned `exact_duplicate=false`, `micro_sweep_blocked=false` and `passed=false` (exit 2). The user authorized only `HYP-023` for the CF ratio and `HYP-026` for CF unlikelihood. **Launch blocked.** The committed snapshot lacks the parent run, so `Only user-authorized `HYP-023` and `HYP-026` fired on live `db/bolt/` (`remaining_blocks=[]`). Recheck against the current Bolt ledger before launch.

`config_hash=78fcd5f2105e3a1b87f0380e075f1f2d63d397e794fd47e0786485dfad92b6c0`
