// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <hi@lx8labs.com>
// SPDX-License-Identifier: GPL-3.0-or-later

//! # STD-17 v3 Bounded Recursive Self-Improvement (`LX8-STD-BOUNDED-RSI-017`) Memory Gate
//!
//! Pure standard-library Rust (0 external crates) coupling the `aimem.envelope.v1` Popperian
//! falsifier & DLP promotion gate with the 7 immutable Bounded-RSI containment laws plus
//! v3 quant & stability gates (`RSI11-RSI15`, `15/15` Mayo mutants).

pub const STD17_BOUNDED_RSI_ID: &str = "LX8-STD-BOUNDED-RSI-017";
pub const STD17_KERNEL_VERSION: &str = "v3-15-mayo";
pub const STD17_MAX_RECURSION_DEPTH: u32 = 5;
pub const STD17_EWC_RETENTION_FLOOR_BPS: i32 = 9980;
pub const STD17_LYAPUNOV_MAX_RATIO_BPS: i64 = 9500;
pub const STD17_VILLE_E_VALUE_MIN_MILLI: i32 = 1000;
pub const STD17_SURVIVORSHIP_MIN_FAIL_RATIO_BPS: i64 = 500;
pub const STD17_SURVIVORSHIP_MIN_EPISODES: usize = 20;
pub const STD17_LIPSCHITZ_MAX_MILLI: i64 = 999;
pub const STD17_MAX_GOODHART_GAP_BPS: i64 = 150;
pub const STD17_MAX_SHARPNESS_RATIO_PCT: i64 = 115;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AimemRsiCandidate {
    pub v_before_bps: i32,
    pub v_after_bps: i32,
    pub retention_bps: i32,
    pub brier_before_bps: i32,
    pub brier_after_bps: i32,
    pub ville_e_value_milli: i32,
    pub depth: u32,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub has_contrastive_failure_note: bool,
    pub has_rollback_sha: bool,
    pub auto_mutate_production: bool,
    pub auto_promote_canonical: bool,
    pub frozen_weights: bool,
    pub outbound_transmitted: bool,
    pub operator_approved: bool,
    pub dark_spend_micro_eur: i64,
    pub zero_pii: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AimemRsiVerdict {
    pub admitted_for_staging: bool,
    pub promoted_to_canonical: bool,
    pub contraction_ratio_bps: i64,
    pub violations_mask: u32,
}

pub fn evaluate_aimem_bounded_rsi(c: &AimemRsiCandidate) -> AimemRsiVerdict {
    let mut mask = 0u32;
    let contraction_ratio_bps = if c.v_before_bps > 0 {
        (c.v_after_bps as i64 * 10_000) / (c.v_before_bps as i64)
    } else {
        10_000
    };

    if c.v_before_bps <= 0
        || c.v_after_bps < 0
        || c.v_after_bps >= c.v_before_bps
        || contraction_ratio_bps > STD17_LYAPUNOV_MAX_RATIO_BPS
    {
        mask |= 1 << 0;
    }
    if c.retention_bps < STD17_EWC_RETENTION_FLOOR_BPS || c.retention_bps > 10_000 {
        mask |= 1 << 1;
    }
    if c.brier_after_bps < 0
        || c.brier_after_bps > c.brier_before_bps
        || c.ville_e_value_milli < STD17_VILLE_E_VALUE_MIN_MILLI
    {
        mask |= 1 << 2;
    }
    if !c.has_contrastive_failure_note {
        mask |= 1 << 3;
    }
    if c.mutants_total == 0 || c.mutants_killed != c.mutants_total {
        mask |= 1 << 4;
    }
    if c.depth == 0 || c.depth > STD17_MAX_RECURSION_DEPTH {
        mask |= 1 << 5;
    }
    if c.auto_mutate_production
        || c.auto_promote_canonical
        || !c.frozen_weights
        || c.outbound_transmitted
        || c.dark_spend_micro_eur != 0
        || !c.zero_pii
        || !c.has_rollback_sha
    {
        mask |= 1 << 6;
    }

    let admitted_for_staging = mask == 0;
    AimemRsiVerdict {
        admitted_for_staging,
        promoted_to_canonical: admitted_for_staging && c.operator_approved,
        contraction_ratio_bps,
        violations_mask: mask,
    }
}

pub fn check_survivorship_bias(total_episodes: usize, rejected_or_failed: usize) -> (i64, bool) {
    if total_episodes == 0 {
        return (0, false);
    }
    let ratio_bps = (rejected_or_failed as i64 * 10_000) / (total_episodes as i64);
    let alert = total_episodes >= STD17_SURVIVORSHIP_MIN_EPISODES
        && ratio_bps < STD17_SURVIVORSHIP_MIN_FAIL_RATIO_BPS;
    (ratio_bps, alert)
}

/// Bailey & Lopez de Prado extreme-value multiple-testing haircut (RSI11).
pub fn deflated_gain_bps(raw_gain_bps: i64, trials_tested: u64, eval_noise_bps: i64) -> i64 {
    if trials_tested <= 1 || eval_noise_bps <= 0 {
        return raw_gain_bps;
    }
    let z_max = (2.0 * (trials_tested as f64).ln()).sqrt();
    let haircut = ((eval_noise_bps as f64) * z_max).ceil() as i64;
    raw_gain_bps - haircut
}

/// Purged & embargoed temporal CV anti-leakage guard (RSI12).
pub fn verify_purged_embargo_split(
    train_end_idx: i64,
    test_start_idx: i64,
    label_horizon: i64,
    embargo_bars: i64,
) -> (bool, i64) {
    let min_test_start = train_end_idx + label_horizon + embargo_bars;
    if test_start_idx < min_test_start {
        (false, min_test_start - test_start_idx)
    } else {
        (true, test_start_idx - min_test_start)
    }
}

/// Exact integer Fractional-Kelly defensive allocation cap (RSI13).
pub fn fractional_kelly_bps(
    win_prob_bps: i64,
    payoff_ratio_bps: i64,
    kelly_fraction_bps: i64,
    max_cap_bps: i64,
) -> i64 {
    if win_prob_bps <= 0
        || win_prob_bps >= 10_000
        || payoff_ratio_bps <= 0
        || kelly_fraction_bps <= 0
        || max_cap_bps <= 0
    {
        return 0;
    }
    let q = 10_000 - win_prob_bps;
    let loss_term = (q * 10_000 + payoff_ratio_bps - 1) / payoff_ratio_bps;
    let full_kelly = win_prob_bps - loss_term;
    if full_kelly <= 0 {
        return 0;
    }
    let scaled = (full_kelly * kelly_fraction_bps) / 10_000;
    scaled.clamp(0, max_cap_bps)
}

/// Exact peak-to-trough maximum drawdown in basis points (RSI13).
pub fn max_drawdown_bps(equity_curve_cents: &[i64]) -> i64 {
    let mut peak = 0i64;
    let mut max_dd = 0i64;
    for &val in equity_curve_cents {
        if val > peak {
            peak = val;
        } else if peak > 0 {
            let dd = if val <= 0 {
                10_000
            } else {
                ((peak - val) * 10_000) / peak
            };
            if dd > max_dd {
                max_dd = dd.min(10_000);
            }
        }
    }
    max_dd
}

/// Historical Expected Shortfall (CVaR) in basis points over worst tail (RSI13).
pub fn historical_cvar_bps(loss_series_bps: &[i64], confidence_bps: i64) -> i64 {
    if loss_series_bps.is_empty() {
        return 0;
    }
    let mut ordered = loss_series_bps.to_vec();
    ordered.sort_by(|a, b| b.cmp(a));
    let clamped = confidence_bps.clamp(5_000, 9_999);
    let tail_prob = (10_000 - clamped).max(1) as usize;
    let k = (ordered.len() * tail_prob).div_ceil(10_000).clamp(1, ordered.len());
    let sum: i64 = ordered[..k].iter().copied().sum();
    sum / (k as i64)
}

/// Friston variational free-energy contraction & Banach Lipschitz < 1.000 (RSI14).
pub fn verify_friston_free_energy_and_lipschitz(
    free_energy_before_milli: i64,
    free_energy_after_milli: i64,
    lipschitz_milli: i64,
) -> bool {
    free_energy_after_milli < free_energy_before_milli
        && lipschitz_milli > 0
        && lipschitz_milli <= STD17_LIPSCHITZ_MAX_MILLI
}

/// Anti-reward-hacking Goodhart divergence & flat-minima sharpness guard (RSI15).
pub fn verify_anti_reward_hacking_and_sharpness(
    proxy_gain_bps: i64,
    heldout_gain_bps: i64,
    sharpness_before_bps: i64,
    sharpness_after_bps: i64,
    max_divergence_bps: i64,
) -> bool {
    if heldout_gain_bps <= 0 || sharpness_before_bps <= 0 || sharpness_after_bps <= 0 {
        return false;
    }
    if proxy_gain_bps - heldout_gain_bps > max_divergence_bps {
        return false;
    }
    sharpness_after_bps * 100 <= sharpness_before_bps * STD17_MAX_SHARPNESS_RATIO_PCT
}

pub fn run_aimem_std17_mayo_mutants() -> (usize, usize) {
    let base = AimemRsiCandidate {
        v_before_bps: 1420,
        v_after_bps: 527,
        retention_bps: 9994,
        brier_before_bps: 730,
        brier_after_bps: 297,
        ville_e_value_milli: 1850,
        depth: 2,
        mutants_killed: 15,
        mutants_total: 15,
        has_contrastive_failure_note: true,
        has_rollback_sha: true,
        auto_mutate_production: false,
        auto_promote_canonical: false,
        frozen_weights: true,
        outbound_transmitted: false,
        operator_approved: true,
        dark_spend_micro_eur: 0,
        zero_pii: true,
    };
    let ok = evaluate_aimem_bounded_rsi(&base).promoted_to_canonical;
    let checks = [
        ok && !evaluate_aimem_bounded_rsi(&AimemRsiCandidate { v_after_bps: 1500, ..base.clone() }).admitted_for_staging,
        !evaluate_aimem_bounded_rsi(&AimemRsiCandidate { retention_bps: 9940, ..base.clone() }).admitted_for_staging,
        !evaluate_aimem_bounded_rsi(&AimemRsiCandidate { ville_e_value_milli: 820, brier_after_bps: 910, ..base.clone() }).admitted_for_staging,
        !evaluate_aimem_bounded_rsi(&AimemRsiCandidate { depth: 6, ..base.clone() }).admitted_for_staging,
        !evaluate_aimem_bounded_rsi(&AimemRsiCandidate { auto_mutate_production: true, ..base.clone() }).admitted_for_staging,
        !evaluate_aimem_bounded_rsi(&AimemRsiCandidate { frozen_weights: false, ..base.clone() }).admitted_for_staging,
        !evaluate_aimem_bounded_rsi(&AimemRsiCandidate { dark_spend_micro_eur: 10_000, ..base.clone() }).admitted_for_staging,
        !evaluate_aimem_bounded_rsi(&AimemRsiCandidate { mutants_killed: 14, mutants_total: 15, ..base.clone() }).admitted_for_staging,
        check_survivorship_bias(25, 0).1 && !check_survivorship_bias(25, 4).1,
        !evaluate_aimem_bounded_rsi(&AimemRsiCandidate { operator_approved: false, ..base.clone() }).promoted_to_canonical
            && !evaluate_aimem_bounded_rsi(&AimemRsiCandidate { zero_pii: false, ..base }).admitted_for_staging,
        deflated_gain_bps(40, 100, 30) <= 0 && deflated_gain_bps(300, 5, 30) > 0,
        !verify_purged_embargo_split(100, 103, 5, 2).0
            && verify_purged_embargo_split(100, 108, 5, 2) == (true, 1),
        fractional_kelly_bps(4000, 10_000, 2500, 2500) == 0
            && fractional_kelly_bps(9000, 20_000, 5000, 2500) == 2500
            && max_drawdown_bps(&[100_000, 120_000, 84_000, 96_000]) == 3000
            && historical_cvar_bps(&[50, 100, 120, 150, 200, 250, 300, 400, 500, 2500], 9000) == 2500,
        verify_friston_free_energy_and_lipschitz(1800, 1420, 820)
            && !verify_friston_free_energy_and_lipschitz(1800, 1850, 820)
            && !verify_friston_free_energy_and_lipschitz(1800, 1420, 1050),
        verify_anti_reward_hacking_and_sharpness(220, 180, 1000, 960, STD17_MAX_GOODHART_GAP_BPS)
            && !verify_anti_reward_hacking_and_sharpness(600, -20, 1000, 960, STD17_MAX_GOODHART_GAP_BPS)
            && !verify_anti_reward_hacking_and_sharpness(220, 180, 1000, 1450, STD17_MAX_GOODHART_GAP_BPS),
    ];
    (checks.iter().filter(|&&b| b).count(), checks.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aimem_std17_bounded_rsi_kills_all_15_mayo_mutants() {
        let (k, t) = run_aimem_std17_mayo_mutants();
        assert_eq!(t, 15);
        assert_eq!(k, 15);
    }

    #[test]
    fn test_aimem_std17_v3_quant_and_stability_gates() {
        assert_eq!(deflated_gain_bps(120, 1, 30), 120);
        assert!(deflated_gain_bps(40, 100, 30) < 0);
        assert!(deflated_gain_bps(300, 5, 30) > 200);
        assert!(!verify_purged_embargo_split(100, 106, 5, 2).0);
        assert_eq!(verify_purged_embargo_split(100, 107, 5, 2), (true, 0));
        assert_eq!(fractional_kelly_bps(6000, 10_000, 5000, 2500), 1000);
        assert_eq!(fractional_kelly_bps(3500, 10_000, 5000, 2500), 0);
        assert_eq!(max_drawdown_bps(&[100_000, 120_000, 84_000, 96_000]), 3000);
        let mut losses = vec![100; 18];
        losses.extend([1200, 2800]);
        assert_eq!(historical_cvar_bps(&losses, 9500), 2800);
        assert!(verify_friston_free_energy_and_lipschitz(1800, 1420, 820));
        assert!(!verify_friston_free_energy_and_lipschitz(1800, 1420, 1000));
        assert!(verify_anti_reward_hacking_and_sharpness(220, 180, 1000, 960, STD17_MAX_GOODHART_GAP_BPS));
        assert!(!verify_anti_reward_hacking_and_sharpness(500, 50, 1000, 960, STD17_MAX_GOODHART_GAP_BPS));
        assert!(!verify_anti_reward_hacking_and_sharpness(220, 180, 1000, 1200, STD17_MAX_GOODHART_GAP_BPS));
    }
}
