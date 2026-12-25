# Nadr

[![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/FrodeUlr/nadr/rust.yml?branch=main&style=for-the-badge&logo=github)](https://github.com/FrodeUlr/Nadr/actions/workflows/rust.yml)
[![Codecov](https://img.shields.io/codecov/c/github/FrodeUlr/Nadr?style=for-the-badge&logo=codecov&label=CODECOV)](https://codecov.io/github/FrodeUlr/Nadr)

Nadr is a Rust workspace for managing Python virtual environments built with Astral UV.

The name comes from Old Norse *naðr*, meaning “snake” or “adder” ([Cleasby–Vigfusson Old Norse Dictionary](https://cleasby-vigfusson-dictionary.vercel.app/word/nadr)).

## Table of Contents

- [Features](#features)
- [Workspace Layout](#workspace-layout)
- [Installation](#installation)
  - [Prerequisites](#prerequisites)
  - [Install From GitHub](#install-from-github)
  - [Install From Source](#install-from-source)
  - [Local Development Run](#local-development-run)
  - [Packaged Build](#packaged-build)
- [Configuration](#configuration)
  - [Important For Local Development](#important-for-local-development)
- [Usage](#usage)
  - [UV Management](#uv-management)
  - [Virtual Environment Management](#virtual-environment-management)
  - [TUI](#tui)
  - [Shell Completions](#shell-completions)
- [Development](#development)
  - [Documentation Notes](#documentation-notes)
- [Testing And CI](#testing-and-ci)
- [License](#license)

It provides:

- a CLI for installing, checking, updating, and uninstalling UV
- commands for creating, listing, activating, and deleting Python virtual environments
- a terminal UI for interactive environment management
- shell completion generation for common shells

## Features

- Manage Astral UV from the CLI
- Create virtual environments with a specific Python version
- Install packages directly during environment creation
- Install packages from a requirements file
- Apply default packages from configuration
- Activate or delete environments by name or by interactive selection
- Launch an interactive TUI with `nadr tui`
- Generate completion scripts for `bash`, `zsh`, `fish`, `powershell`, and `elvish`

## Workspace Layout

This repository is split into multiple crates:

- `nadr`: main CLI binary and public library API
- `nadr-core`: pure core domain types and errors
- `nadr-shared`: shared configuration, UV integration, environment management, logging, and utilities
- `nadr-tui`: terminal UI built with `ratatui` and `crossterm`

## Installation

### Prerequisites

- Rust toolchain
- UV is optional at install time because Nadr can install it for you

### Install From GitHub

Install the latest version directly from the GitHub repository:

```bash
cargo install --git https://github.com/FrodeUlr/Nadr nadr
```

### Install From Source

Install the CLI from a local clone of the workspace:

```bash
cargo install --path nadr
```

### Local Development Run

Run the CLI directly from the workspace:

```bash
cargo run -p nadr -- --help
```

Run a specific command:

```bash
cargo run -p nadr -- venv list
```

### Packaged Build

Create a release build and copy the executable plus `settings.toml` into `dist/`:

```bash
make package
```

## Configuration

Nadr reads `settings.toml` from the same directory as the executable.

The repository includes a sample configuration at `nadr/settings.toml`:

```toml
venvs_path = "~/nadr/venvs"
default_pkgs = [
  "neovim",
  "pyvim",
  "pylint",
  "pydantic",
  "jupyter",
  "jupyterthemes",
  "ruff-lsp",
]
```

Settings currently support:

- `venvs_path`: where Nadr stores managed virtual environments
- `default_pkgs`: packages installed when `--default` is used during creation

When upgrading an existing installation, keep its `settings.toml` or set
`venvs_path` to the existing environments directory to continue using those environments.
The new default does not move existing environments.

### Important For Local Development

Because settings are loaded relative to the compiled executable, `cargo run -p nadr` looks for `settings.toml` in `target/debug/`.

You have three practical options during development:

1. run `make debug` to copy `nadr/settings.toml` into `target/debug/`
2. run `make package` and execute the binary from `dist/`
3. manually copy `nadr/settings.toml` next to the compiled executable

If no settings file is found, Nadr falls back to defaults and prints a warning.

## Usage

### UV Management

Check whether UV is installed:

```bash
nadr uv check
```

Install UV:

```bash
nadr uv install
```

Update UV:

```bash
nadr uv update
```

Uninstall UV:

```bash
nadr uv uninstall
```

Aliases:

```bash
nadr u c
nadr u i
nadr u up
nadr u u
```

### Virtual Environment Management

Create a virtual environment with a specific Python version and packages:

```bash
nadr venv create myenv --python-version 3.11 --packages requests numpy
```

Create a virtual environment using default packages from `settings.toml`:

```bash
nadr venv create myenv --default
```

Create a virtual environment and install from a requirements file:

```bash
nadr venv create myenv --requirements requirements.txt
```

List environments:

```bash
nadr venv list
```

Activate an environment by name:

```bash
nadr venv activate myenv
```

Activate interactively:

```bash
nadr venv activate
```

Delete an environment by name:

```bash
nadr venv delete myenv
```

Delete interactively:

```bash
nadr venv delete
```

Short aliases:

```bash
nadr v c myenv -v 3.11 -p requests numpy
nadr v l
nadr v ls
nadr v a myenv
nadr v d myenv
nadr v del myenv
```

### TUI

Launch the terminal UI:

```bash
nadr tui
```

The TUI has two tabs: **Environments** and **UV**.

#### Environments tab

| Key           | Action                                                        |
| ------------- | ------------------------------------------------------------- |
| `?`           | Help menu with keybindings                                    |
| `n`           | Create a new virtual environment (inline form)                |
| `d`           | Delete the selected environment                               |
| `Enter` / `a` | Activate the selected environment                             |
| `i`           | Add packages to the selected environment                      |
| `r`           | Remove packages from the selected environment                 |
| `/`           | Search / filter the package list for the selected environment |
| `j` / `k`     | Scroll the package list down / up                             |
| `Tab` / `→`   | Switch to the UV tab                                          |
| `q` / `Esc`   | Quit                                                          |

#### UV tab

| Key         | Action                         |
| ----------- | ------------------------------ |
| `?`         | Help menu with keybindings     |
| `i`         | Install UV                     |
| `u`         | Update UV                      |
| `d`         | Uninstall UV                   |
| `Tab` / `→` | Switch to the Environments tab |
| `q` / `Esc` | Quit                           |

### Shell Completions

Generate completions for supported shells:

```bash
nadr complete bash
nadr complete zsh
nadr complete fish
nadr complete powershell
nadr complete elvish
```

Short alias:

```bash
nadr c bash
nadr c zsh
```

Examples:

```bash
# bash
nadr complete bash > ~/.nadr-completion.bash

# zsh
nadr complete zsh > ~/.nadr-completion.zsh

# fish
nadr complete fish > ~/.config/fish/completions/nadr.fish
```

PowerShell:

```powershell
nadr complete powershell | Out-String | Invoke-Expression
```

## Development

Useful workspace commands:

```bash
make build
make debug
make format
make lint
make test
make coverage
make doc
make package
make clean
```

Direct Cargo equivalents:

```bash
cargo fmt
cargo clippy -- -D warnings
cargo test -- --test-threads=1 --no-capture
cargo doc --workspace --no-deps --open
```

### Documentation Notes

`cargo doc --workspace --no-deps` documents the public API across all workspace
crates. Items inside private modules will not appear unless they are publicly
re-exported or you generate docs with private items enabled.

To include private items in generated documentation:

```bash
cargo doc --workspace --no-deps --document-private-items
```

Running `make doc` runs `cargo test --doc` followed by
`cargo doc --workspace --no-deps --open`, so the generated HTML in `target/doc/` is
always test-verified. The docs will open in the browser after generation.

```bash
make doc
```

## Testing And CI

The GitHub Actions workflow runs:

- `cargo nextest` for tests on Linux
- `cargo llvm-cov` for coverage on Linux and Windows
- Codecov uploads for coverage and JUnit test results
- release packaging into workflow artifacts

The Linux nextest profile writes `junit.xml`, which is used for Codecov test result uploads.

## License

This project is licensed under the terms of the [LICENSE](LICENSE) file.
