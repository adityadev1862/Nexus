# NEXUS

NEXUS is a research-grade retrieval and knowledge engine designed to ingest, index, and retrieve evidence from documents.
It combines a Rust engineering core with a Python intelligence layer for cited research answers, evaluation, and eventually multi-hop research workflows.

## Project Status

**Layer 0 — Workshop**

The initial development environment, Rust workspace, Python environment, automated checks, and documentation are established.

The retrieval engine and intelligence capabilities are planned for subsequent layers and are not yet implemented.

## Repository Structure

- `crates/` — Rust workspace packages.
- `python/nexus_ai/` — Python intelligence package.
- `tests/` — Python tests.
- `.github/workflows/` — GitHub Actions workflows.
- `docs/architecture/` — Architecture and workshop documentation.

## Running Checks

Run these commands from the repository root.

### Rust

```bash
cargo build
cargo test --all
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
### Python
uv sync
uv run pytest
uv run ruff check .
uv run ruff format --check .
uv run mypy
# License
NEXUS is licensed under the MIT License. See LICENSE.

MIT was chosen because it permits broad use, modification, and distribution while requiring preservation of the original copyright and license notice.
