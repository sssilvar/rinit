# rinit

CLI that prints a short codebase briefing: languages, package managers, layout, entry points, docs, suggested commands, monorepo hints, and CI config paths.

## Install

From GitHub (HTTPS):

```bash
cargo install --git https://github.com/sssilvar/rinit.git
```

Latest `main`:

```bash
cargo install --git https://github.com/sssilvar/rinit.git --branch main
```

Requires a [Rust toolchain](https://rustup.rs/). The binary is installed to `~/.cargo/bin` — ensure that directory is on your `PATH`.

From a local clone:

```bash
git clone https://github.com/sssilvar/rinit.git
cd rinit
cargo install --path .
```

## Usage

```bash
rinit          # analyze current directory
rinit /path/to/repo
```

Example output:

```
Codebase language distribution:
  Rust: 874 lines (98.8%)
  ...

Codebase tools/package managers:
  cargo, pnpm

Project layout:
  src/
    ...

Entry points:
  src/main.rs

Docs:
  README.md

Suggested commands:
  test: cargo test
  ...

CI:
  .gitlab-ci.yml
```
