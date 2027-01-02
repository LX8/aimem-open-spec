<!-- SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <hi@lx8labs.com> -->
<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->
# AGENTS.md — `aimem-open-spec` (Lx8 Labs)

_Per-project agent instructions enforcing **STD-07 Testing DNA** and **STD-17 Bounded-RSI v3 (`15/15` Mayo)**._

## Project Facts

- **Role:** Open local-first AI memory protocol reference core (`aimem.envelope.v1`), Popperian falsifier & DLP promotion gate, FP32/Q8/Q4 quantization arena, and STD-17 Bounded-RSI v3 memory promotion guard (`LX8/aimem-open-spec`).
- **Stack:** Zero-dependency pure-`std` Rust (`GPL-3.0-or-later`).
- **Governance:** Leader Alexei Ferreira · Zero-PII · `outbound_transmitted = false` · `dark_spend_eur = 0.00` · Human review gate required for canonical promotion.

## Build, Verification & Telemetry Gates (STD-07 + STD-17 v3)

```bash
make test       # Full unit + Popperian DLP + Quantization + STD-17 v3 conformance suite
make test-rsi   # STD-17 Bounded-RSI v3 (15/15 Mayo mutants, RSI01-RSI15)
make clippy     # Strict zero-warning Clippy gate (-D warnings)
make telemetry  # Run full tests and emit zero-PII JSON telemetry receipt
```

## Non-Overridable Invariants

- **Popperian Promotion & DLP:** Every `Verified`/`Proven`/`Consensus` memory requires a non-tautological falsifier; secrets/PII are rejected fail-closed.
- **STD-17 v3 (`LX8-STD-BOUNDED-RSI-017`):** `src/bounded_rsi.rs` enforces all 7 fail-closed laws + `RSI11` (Bailey–López de Prado deflation), `RSI12` (purged/embargoed temporal CV), `RSI13` (Fractional-Kelly + drawdown + CVaR), `RSI14` (Friston free-energy + Banach Lipschitz `< 1.000`), and `RSI15` (anti-reward-hacking Goodhart gap `<= 150 bps` + sharpness `<= 115%`) with `15/15` Mayo mutants (`S_Mayo = 1.0000`).

<!-- aimem:memory-protocol v2 -->
## Memory Protocol (`aimem`)

At conversation start, call `aimem_pretask_brief` (or `aimem_briefing`) once and use `aimem_search` (`pin_core: false`) before guessing past facts. Before shared edits, run `aimem claims --all` and `aimem claim "<scope>" --hours 2` (`--release` when finished). Never write secrets or credentials.
<!-- /aimem:memory-protocol v2 -->
