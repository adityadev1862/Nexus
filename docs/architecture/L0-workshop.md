# NEXUS — Layer 0 Workshop

## 1. Purpose

The purpose of Layer 0 is to establish a reproducible development environment for NEXUS.

NEXUS combines a Rust core with a Python intelligence layer. This workshop establishes the tools, project structure, automated checks, and documentation needed for future development.

## 2. Scope and Boundaries

This layer covers:

- Installing and verifying the required system packages.
- Setting up the Rust toolchain.
- Configuring the code editor and development extensions.
- Setting up Git and GitHub access.
- Creating the Rust workspace.
- Configuring the Python environment with uv.
- Setting up automated checks through GitHub Actions.
- Establishing project notes and documentation.

Layer 0 focuses on infrastructure and reproducibility. It does not cover deep Rust programming, machine learning implementation, or the NEXUS intelligence architecture. Those belong to later layers.

## 3. Installed Tools and Versions

The following versions were verified during setup:

| Tool | Version |
|---|---|
| Rust compiler | 1.100.0 |
| Cargo | 1.100.0 |
| uv | 0.12.16 |
| Git | 2.53.0 |
| Python | 3.12.14 |

Other tools configured:

- Xubuntu development environment
- Visual Studio Code
- rust-analyzer
- CodeLLDB
- Even Better TOML
- Python extension
- Ruff extension
- GitHub Actions

## 4. Setup Steps

The development environment was established in the following order.

### Step 1 — System packages

Install the compiler, linker, Git, curl, and required development libraries:

```bash
sudo apt update
sudo apt install -y build-essential git curl pkg-config libssl-dev
```

### Step 2 — Rust toolchain

Install Rust using rustup, then verify rustc, Cargo, rustfmt, and Clippy.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

After installation, open a new terminal or load the Rust environment:

```bash
source "$HOME/.cargo/env"
```

### Step 3 — Editor setup

Install Visual Studio Code and configure the Rust, Python, TOML, debugging, and Ruff extensions.

### Step 4 — Git and GitHub

Configure the Git user, create an SSH key, add its public key to GitHub, and verify SSH authentication.

### Step 5 — Rust workspace

Create the NEXUS Cargo workspace and the `nexus-text` library crate. Add `.gitignore` and verify the workspace using Cargo checks.

### Step 6 — Python environment

Configure the Python project using uv.

The project configuration is stored in `pyproject.toml`:

- Project name: `nexus-ai`
- Project version: `0.0.1`
- Python requirement: `>=3.12`
- Runtime dependencies: none currently
- Development dependencies: pytest, Ruff, and mypy
- pytest searches for packages in the `python` directory.
- mypy runs in strict mode against the `python` directory.

The project uses Python 3.12.14. uv manages the virtual environment and dependency lock file.

Run `uv sync` to create or update the environment, then use `uv run` to execute the checks.

### Step 7 — Continuous integration

Configure GitHub Actions to run Rust and Python checks automatically on pushes and pull requests.

### Step 8 — Notes and documentation

Maintain the private `Nexus-Notes` repository, a daily journal, concept pages, and a record of errors and lessons learned.

## 5. Commands to Run All Checks

Run these commands from the NEXUS repository root.

### Rust

```bash
cargo build
cargo test --all
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

### Python

```bash
uv sync
uv run pytest
uv run ruff check .
uv run ruff format --check .
uv run mypy
```

## 6. Known Issues and Troubleshooting

| Issue | Possible cause | Resolution |
|---|---|---|
| APT cannot acquire a lock | Another package manager is running | Wait for it to finish, then retry |
| `cargo: command not found` | Rust environment is not loaded | Open a new terminal or run `source "$HOME/.cargo/env"` |
| Linker error mentioning `cc` | System build tools are missing | Install the packages from Step 1 |
| Cargo workspace error | Incorrect workspace members or missing crate manifest | Check the root `Cargo.toml` and crate structure |
| `ModuleNotFoundError` | Python package path or folder names are incorrect | Check `pythonpath` and package directory names |
| uv cannot find a compatible Python version | Project Python requirement does not match an installed version | Check `requires-python` and run `uv python list` |
| SSH `Permission denied (publickey)` | GitHub does not recognize the public key | Add the correct `.pub` key to GitHub |

## 7. Completion Criteria

Layer 0 is considered complete only after:

- A fresh clone passes the Rust and Python tests.
- GitHub Actions is green on the main branch.
- A failed CI check has been investigated and fixed.
- The repository structure can be explained without notes.
- The private notes repository contains the required journal and concept pages.
- The recall questions have been answered without notes.
