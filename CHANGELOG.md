<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <hi@lx8labs.com>
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Changelog — `aimem-open-spec`

All notable changes to the open protocol specification and zero-dependency Rust reference validator are documented in this file.

## [Unreleased]

### Changed
- Standardized all public contact and FSFE REUSE 3.3 SPDX headers (`REUSE.toml`, `SECURITY.md`, `CONTRIBUTING.md`, `ETHICS.md`, `codemeta.json`) to canonical `hi@lx8labs.com` (removing personal mailbox references).
- Upgraded `Cargo.toml` package metadata (`homepage`, `documentation`, `keywords`) and `CITATION.cff` / `codemeta.json` search & citation keywords.
- Expanded `README.md` with local pipeline architecture diagram, reproduced offline benchmark table (`95.45%` token reduction, `1.45 ms` recall, `Q8 0.999992`, `Q4 0.997525`, `16.5 MiB` RSS), cloud-memory comparison table, Homebrew installation (`LX8/tap`), and cross-links to [lx8labs.com/aimem/](https://lx8labs.com/aimem/) and [lx8labs.com/verifier/](https://lx8labs.com/verifier/).

### Added
- Added repository-root [`llms.txt`](./llms.txt) for structured AI-agent and crawler ingestion under `CC-BY-SA-4.0`.
- Added [`CHANGELOG.md`](./CHANGELOG.md) tracked under `REUSE.toml`.

## [0.1.0] - 2026-11-28

### Added
- Initial public release of `aimem.envelope.v1` specification (`SPEC.md`) and zero-dependency pure-std Rust reference validator (`src/lib.rs`, `src/main.rs`, `10/10` release tests).
- Fail-closed Popperian falsifier gate, write-boundary statutory DLP scanner, adaptive `FP32`/`Q8`/`Q4` vector quantization, deterministic SHA-256 W3C RO-Crate manifest export, and parameterized compute-savings benchmark (`aimem-open-spec bench`).
- Archived permanently on Zenodo ([DOI 10.5281/zenodo.24476260](https://doi.org/10.5281/zenodo.24476260)) and packaged in Homebrew tap `LX8/tap`.
