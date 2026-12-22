<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:16:53.630370
+ Revised: 	2026/12/22 19:31:58.624030
-->

# Contributing to Deizar

Thank you for your interest in contributing.

---

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Reporting Bugs](#reporting-bugs)
- [Suggesting Features](#suggesting-features)
- [Submitting Changes](#submitting-changes)
- [Commit Style](#commit-style)
- [License](#license)

---

## Code of Conduct

We expect everyone who takes part to treat each other with respect. Harassment, discrimination and bad-faith participation of any kind will not be tolerated.

---

## Reporting Bugs

Open an issue on [GitHub](https://github.com/Ran-n/deizar/issues), [GitLab](https://gitlab.com/Ran-n/deizar/-/issues) or [Codeberg](https://codeberg.org/ran-n/deizar/issues), and include:

- A clear, descriptive title
- Step-by-step instructions to reproduce it
- What you expected and what happened instead
- Your environment: the Windows version, the Deizar version (`deizar --version`, or Settings › About), and the language

Attach the log when you can: `%LOCALAPPDATA%\Breren\deizar\logs\deizar.log`. It can contain file paths with your Windows user name, so check it first.

---

## Suggesting Features

Open an issue and include:

- The problem you are trying to solve
- Your proposed solution
- The alternatives you considered

---

## Submitting Changes

1. Fork the repository.
2. Branch from `main`.
3. Make your change, with tests of every kind it touches (see [Tests](docs/development.md#tests) in the development guide). A bug fix starts with a test that fails without the fix. A change to the look gets its rendered baselines recorded and reviewed.
4. Run `bash scripts/ci.sh` from Git Bash. It runs the same checks CI runs: formatting, Clippy with warnings as errors, every test and `cargo audit`. Before a release, the coverage gates are checked by `scripts/release-check.ps1`.
5. Commit, following the [commit style](#commit-style) below.
6. Open a pull request against `main`, and describe *why* the change is needed.

One concern per pull request: do not bundle unrelated changes.

---

## Commit Style

Every commit title starts with a bracketed letter for its kind, then a short description. The body follows Conventional Commits, with a lowercase imperative verb.

| Bracket | Kind | Body type |
|:-:|---|---|
| `[A]` | a new feature | `feat:` |
| `[R]` | a refactor | `refactor:` |
| `[F]` | a fix | `fix:` |
| `[D]` | documentation | `docs:` |
| `[T]` | tests | `test:` |
| `[C]` | chores, such as dependency updates and housekeeping | `chore:` |
| `[P]` | a performance change | `perf:` |
| `[B]` | the build or the release tooling | `build:` |
| `[S]` | formatting and style only | `style:` |

Example:

```
[F] Keep the first start's own place when Windows reports a neighbour's zone
fix: use the region before the zone when both are known
```

Rules:

- The title is the bracket and a short description; the body is one Conventional Commits line, or more.
- A breaking change is marked `feat!:` or `fix!:` in the body, or with a `BREAKING CHANGE:` footer.
- The scope is optional: `fix(converter): …`.
- A user-visible change is recorded in `CHANGELOG.md`, under `[Unreleased]`, in the same commit.

---

## License

Deizar is licensed under the [PayBack License (PBL) v2.0](LICENSE): free for personal and non-profit use, with commercial use subject to its revenue-share terms.

Contributing does not transfer your copyright. A non-trivial contribution may entitle its author to a share of revenue, once the author is listed in [CONTRIBUTORS](CONTRIBUTORS) and a quorum vote confirms the listing, under the licence's terms.
