# Aimem Open Local AI Memory Standard (`aimem-open-spec`)

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.24476260.svg)](https://doi.org/10.5281/zenodo.24476260) [![ORCID](https://img.shields.io/badge/ORCID-0009--0009--0139--3700-2563eb)](https://orcid.org/0009-0009-0139-3700) [![CI](https://github.com/LX8/aimem-open-spec/actions/workflows/ci.yml/badge.svg)](https://github.com/LX8/aimem-open-spec/actions/workflows/ci.yml) [![REUSE status](https://img.shields.io/badge/REUSE-3.3%20compliant-7c3aed)](./REUSE.toml) [![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPL--3.0--or--later-2563eb.svg)](./LICENSE)

**Cut AI agent context tokens by `95.45%` (`4,596 → 209` tokens/turn in `1.45 ms`) using an open, zero-dependency Rust standard for local-first MCP memory, secret-leak blocking, Popperian falsifier gates, and adaptive `FP32/Q8/Q4` quantization (`GPL-3.0-or-later`).**

![aimem-open-spec — Cut AI Agent Context Tokens by 95.45% Offline in 1.45 ms](./docs/assets/diagram_aimem_token_savings.svg)

> **Why this exists:** Every new AI coding or research session forgets your architecture rules, repeats old mistakes, and burns cloud GPU tokens re-reading context from scratch. Keeping portable, encrypted (`SQLCipher`-compatible), falsifier-checked memory on your own hardware works across any AI client via MCP — while reducing redundant cloud prefill tokens, electricity draw, and vendor lock-in under GDPR and EU Data Act portability principles.

## Start in 30 Seconds (Plain English)

```bash
# Option 1 — Install via Homebrew (macOS / Linux)
brew tap LX8/tap && brew install aimem-open-spec

# Option 2 — Build & run from source (zero external crates, 100% offline)
cargo run --release -- bench          # See 95.45% token savings locally in ~1.5 ms
cargo run --release -- quantize-demo  # Test adaptive FP32 / Q8 / Q4 compression
cargo test --release                  # Verify DLP secret-blocking & Popperian gates
```

New to local-first AI memory? Read the plain-language guide at **[lx8labs.com/guide/](https://lx8labs.com/guide/)** and our peaceful anti-Big-Tech covenant in [`ETHICS.md`](./ETHICS.md). If running `cargo run --release -- bench` reproduces the `95.45%` token reduction on your machine, starring the repository or citing the Zenodo DOI helps other researchers find the open standard.

---

## What Is Included (Zero External Crates · Runs Offline in Milliseconds)

| Component | Module | What It Verifies |
| :--- | :--- | :--- |
| **Open Protocol Specification** | [`SPEC.md`](./SPEC.md) | Portable `aimem.envelope.v1` JSON-LD / W3C `RO-Crate 1.1` local AI memory schema (`CC-BY-SA-4.0`) |
| **Popperian Falsifier & DLP Gate** | [`src/lib.rs`](./src/lib.rs) | Fail-closed promotion gate rejecting missing, placeholder, or tautological falsifiers on high-confidence memories + credential/secret/PII leakage blocker |
| **Adaptive `FP32 → Q8 → Q4` Codec** | [`src/lib.rs`](./src/lib.rs) | Storage-headroom tier selector (`>5 GiB` FP32 · `2–5 GiB` Q8 `4×` · `<2 GiB` Q4 `8×`) with measured cosine-similarity retention and `< 25 MB` idle RAM budget |
| **Reproducible Token & Energy Benchmark** | [`src/lib.rs`](./src/lib.rs) | Deterministic comparison of full-context re-loading vs selective local MCP recall (`pin_core: false`) with parameterized cloud-energy sensitivity bounds (`Wh` / `1k` tokens) |
| **Cryptographic Portability (`SHA-256`)** | [`src/lib.rs`](./src/lib.rs) | Exact `FIPS 180-4 SHA-256` content-addressed W3C `RO-Crate 1.1` manifest export for vendor-free migration across AI tools |

---

## Architecture (`aimem.envelope.v1` Local Pipeline)

```mermaid
flowchart LR
  A["Markdown / Agent Proposal"] --> B["DLP & Secret Guard\n(Blocks keys, tokens, IBAN/PII)"]
  B --> C["Popperian Falsifier Gate\n(Rejects missing/tautological falsifiers)"]
  C --> D["Adaptive Quantizer\n(>5 GiB FP32 · 2–5 GiB Q8 · <2 GiB Q4)"]
  D --> E["Local Encrypted Vault\n(SQLCipher / Selective Top-k MCP Recall)"]
  E --> F["W3C RO-Crate 1.1\n(FIPS 180-4 SHA-256 Portable Export)"]
```

## Reproducible Offline Benchmarks (Zero External Crates)

Run `cargo run --release -- bench` and `cargo run --release -- quantize-demo` locally to reproduce these exact deterministic measurements (zero network calls):

| Metric | Measured Offline Output | Notes |
| :--- | :--- | :--- |
| **Context Token Reduction** | **`95.45%`** (`4,596` → `209` tokens/turn) | Top-`k=3` selective local recall (`pin_core: false`), `Recall@1 = true` |
| **Local Retrieval Latency** | **`1.45 ms`** (`1,448 µs`) | 64-entry corpus, pure-std Rust `--release` |
| **Avoided Cloud Tokens / 1k Turns** | **`4,387,000` tokens** | Parameterized sensitivity: `219.4 Wh` (`0.05 Wh/1k`) to `2,193.5 Wh` (`0.50 Wh/1k`) |
| **Adaptive `Q8` Compression (`2–5 GiB`)** | **`4.0×`** (`1,536 B` → `384 B`, `384-dim`) | Cosine similarity retention: **`0.999992`** |
| **Adaptive `Q4` Compression (`< 2 GiB`)** | **`8.0×`** (`1,536 B` → `192 B`, `384-dim`) | Cosine similarity retention: **`0.997525`** |
| **Idle Embedding Arena RSS** | **`16.5 MiB`** (from `108.5 MiB` active) | Auto-evicted after 300s idle (`< 25.0 MiB` budget) |

### Why `aimem-open-spec` vs Cloud Vector Memory?

| Capability | Cloud AI Memory SaaS | `aimem-open-spec` (`GPL-3.0`) |
| :--- | :--- | :--- |
| **Data Custody & Egress** | Hosted third-party servers | **100% local-first** (`0 KB` egress, plain Markdown + SQLCipher) |
| **AI Tool Lock-In** | Single-vendor silo | **MCP-interoperable** + W3C `RO-Crate 1.1` `SHA-256` export |
| **Hallucination / Drift Guard** | Unverified summary overwrite | **Fail-closed Popperian falsifier gate** + DLP secret blocker |
| **Hardware Footprint** | Fixed cloud billing | **Adaptive `FP32/Q8/Q4`** + `< 25 MiB` idle RAM |

---

## Install & Reproduce Offline in 10 Seconds

Requires only a standard Rust toolchain (`rustc` / `cargo`) or Homebrew (`LX8/tap`). Zero network calls, zero third-party crates, zero cloud APIs:

```bash
# Option A — Homebrew (macOS / Linux)
brew tap LX8/tap && brew install aimem-open-spec

# Option B — Build & verify from source
cargo test --release
cargo run --release -- bench
cargo run --release -- quantize-demo
cargo run --release -- verify-gate
cargo run --release -- export-manifest
```

---

## Companion Open-Source Tools & Documentation (Lx8 Labs)

- **[aimem Product Architecture & Local MCP Engine (`Lx8 Labs`)](https://lx8labs.com/aimem/):** How the `aimem.envelope.v1` open standard pairs with local SQLCipher + hybrid FTS5/vector recall and offline EU AI Act audit packs.
- **[tupa-epistemic-verifier (`v0.21.1` · `Rust` / `WASM` / `Lean 4`, `AGPL-3.0-or-later`)](https://github.com/LX8/tupa-epistemic-verifier):** 30 offline verification engines (`533/533` adversarial mutants killed), `300` zero-Mathlib Lean 4.34.1 proofs on `main`, and `82` WebAssembly C-ABI exports ([live browser playground](https://lx8labs.com/verifier/)).
- **[AI Model Governance & Compliance (`Lx8 Labs`)](https://lx8labs.com/models/):** Fail-closed SPDX licensing, SHA-pinned supply-chain checks, and OWASP CycloneDX 1.7 ML-BOM/CBOM posture.
- **[Open Science & Permanent Zenodo DOIs (`Lx8 Labs`)](https://lx8labs.com/research/):** Full research catalogue, preprints, and reproducible benchmarks.

## License, Legal Scope & Governance

- **FSFE REUSE 3.3 Compliant ([REUSE.toml](./REUSE.toml)):**
  - Reference validator code (`src/**`, `Cargo.toml`, CI workflows): GNU General Public License v3.0 or later (`GPL-3.0-or-later`, see [LICENSE](./LICENSE)).
  - Open protocol specification ([SPEC.md](./SPEC.md)) and documentation: `CC-BY-SA-4.0`.
  - Citation and metadata manifests ([CITATION.cff](./CITATION.cff), [codemeta.json](./codemeta.json)): `CC0-1.0`.
- **Security, Privacy & EU CRA Boundary:** See [`SECURITY.md`](./SECURITY.md) (90-day disclosure, EU Data Act / GDPR / LGPD offline privacy, EU CRA Recital 18 non-commercial open-source scope, GPLv3 §§ 15–16 warranty notice).
- **Five-Layer Ethics Scope & DCO 1.1 Contributing:** See [`ETHICS.md`](./ETHICS.md) and [`CONTRIBUTING.md`](./CONTRIBUTING.md). Independently usable with zero commercial dependencies.
