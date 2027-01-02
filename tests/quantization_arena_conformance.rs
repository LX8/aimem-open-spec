//! Protocol conformance integration tests for adaptive FP32/Q8/Q4 quantization,
//! odd-dimension Q4 nibble packing, idle arena eviction (< 25 MiB RSS), and
//! `pin_core: false` compute-savings benchmarks.

use aimem_open_spec::{
    cosine_similarity, dequantize_q4_packed, dequantize_q8, estimate_tokens, quantize_q4_packed,
    quantize_q8, run_compute_savings_benchmark, IdleArenaState, QuantizationTier,
    IDLE_EVICTION_TIMEOUT_SECS, IDLE_RSS_BUDGET_MIB,
};

#[test]
fn quantization_tier_transitions_match_storage_headroom_boundaries() {
    assert_eq!(QuantizationTier::from_free_gib(12.0), QuantizationTier::Fp32);
    assert_eq!(QuantizationTier::from_free_gib(5.01), QuantizationTier::Fp32);
    assert_eq!(QuantizationTier::from_free_gib(5.0), QuantizationTier::Q8);
    assert_eq!(QuantizationTier::from_free_gib(2.0), QuantizationTier::Q8);
    assert_eq!(QuantizationTier::from_free_gib(1.99), QuantizationTier::Q4);
    assert_eq!(QuantizationTier::from_free_gib(0.0), QuantizationTier::Q4);

    assert_eq!(QuantizationTier::Fp32.nominal_compression_ratio(), 1.0);
    assert_eq!(QuantizationTier::Q8.nominal_compression_ratio(), 4.0);
    assert_eq!(QuantizationTier::Q4.nominal_compression_ratio(), 8.0);
}

#[test]
fn q8_and_odd_length_q4_roundtrip_preserve_high_cosine_and_handle_zero_vectors() {
    // Odd dimension (65) verifies trailing half-byte padding does not corrupt dim.
    let v: Vec<f32> = (0..65)
        .map(|i| ((i as f32) * 0.37).sin() + 0.5 * ((i as f32) * 0.13).cos())
        .collect();

    let q8 = quantize_q8(&v);
    let r8 = dequantize_q8(&q8);
    assert_eq!(r8.len(), v.len());
    assert!(
        cosine_similarity(&v, &r8) > 0.999,
        "Q8 cosine similarity degraded unexpectedly"
    );

    let q4 = quantize_q4_packed(&v);
    assert_eq!(q4.packed.len(), v.len().div_ceil(2));
    let r4 = dequantize_q4_packed(&q4);
    assert_eq!(r4.len(), v.len());
    assert!(
        cosine_similarity(&v, &r4) > 0.97,
        "Q4 packed cosine similarity degraded unexpectedly"
    );

    // Zero vector must never produce NaN scale or panic.
    let zeros = vec![0.0_f32; 17];
    let z8 = dequantize_q8(&quantize_q8(&zeros));
    let z4 = dequantize_q4_packed(&quantize_q4_packed(&zeros));
    assert!(z8.iter().all(|&x| x == 0.0));
    assert!(z4.iter().all(|&x| x == 0.0));
    assert_eq!(cosine_similarity(&zeros, &z4), 0.0);
}

#[test]
fn idle_embedding_arena_evicts_at_timeout_under_rss_budget() {
    let mut state = IdleArenaState::active_default();
    assert!(state.current_rss_mib() > IDLE_RSS_BUDGET_MIB);
    assert!(!state.maybe_evict(IDLE_EVICTION_TIMEOUT_SECS - 1));
    assert!(state.arena_loaded);

    assert!(state.maybe_evict(IDLE_EVICTION_TIMEOUT_SECS));
    assert!(!state.arena_loaded);
    assert!(state.current_rss_mib() < IDLE_RSS_BUDGET_MIB);
    // Repeated eviction after unload is an idempotent no-op.
    assert!(!state.maybe_evict(IDLE_EVICTION_TIMEOUT_SECS + 60));
}

#[test]
fn selective_recall_benchmark_confirms_pin_core_false_savings() {
    let rep = run_compute_savings_benchmark();
    assert!(rep.recall_at_1_hit, "benchmark top-1 recall must hit");
    assert!(rep.selective_tokens_pin_false < rep.selective_tokens_pin_true);
    assert!(rep.selective_tokens_pin_false < rep.always_load_tokens_per_turn);
    assert!(rep.token_reduction_pct > 50.0);
    assert!(rep.avoided_tokens_per_1000_turns > 0);
    assert!(rep.energy_saved_wh_bounds_per_1000_turns[0] > 0.0);
    assert!(estimate_tokens("local-first sovereign memory") >= 3);
}
