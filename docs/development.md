<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:16:59.098873
+ Revised: 	2026/12/23 09:07:55.963617
-->

# Developing Deizar

[README](../README.md) · [User guide](user-guide.md) · **Development guide** · [Design decisions](design-decisions.md) · [Name](name.md)

How to build, test, regenerate the data and release Deizar. To report a bug or send a change, see
[CONTRIBUTING.md](../CONTRIBUTING.md); for what the app does, the [user guide](user-guide.md). Start with
**Building from source**, then **Working on it**.

**Contents:** [Building from source](#building-from-source) · [Working on it](#working-on-it) · [Tests](#tests) ·
[Layout](#layout) · [Place data](#place-data) · [Logo](#logo) · [Releases](#releases) · [Signing keys](#signing-keys)

## Building from source

### Requirements

- **Windows 10 (version 1809) or newer, 64-bit.** Deizar builds only for `windows-x86_64`.
- **Visual Studio Build Tools** with the *Desktop development with C++* workload (`winget install Microsoft.VisualStudio.2022.BuildTools`), which the Rust MSVC toolchain links with.
- **Rust** through [rustup](https://rustup.rs/) (`winget install Rustlang.Rustup`). `rust-toolchain.toml` pins the compiler (1.99.0) with `clippy`, `rustfmt` and `llvm-tools-preview`; rustup installs it on the first build.
- **Git for Windows**, for Git Bash: `scripts/ci.sh` and the release scripts run in it. Its default place is `C:\Program Files\Git\bin\bash.exe`.
- **Inno Setup 6** (`winget install JRSoftware.InnoSetup`), only to build the installer.
- Tools for the checks and the release, each on `PATH`: `cargo-audit` 0.22.2 (`cargo install cargo-audit --version 0.22.2 --locked`), `cargo-llvm-cov` (coverage), `b3sum` 1.8.7 (`cargo install b3sum --version 1.8.7 --locked`), and for a release the GitHub CLI `gh`, GitLab's `glab`, GnuPG `gpg` and `curl.exe`.

`.gitattributes` keeps the golden files and the scripts LF in the working copy; don't remove it, or the golden comparisons fail on a Windows checkout.

### Steps

Clone from any of the three forges. HTTPS needs no key; SSH needs a key added to that forge's account.

| Forge | HTTPS | SSH |
|---|---|---|
| GitHub | `https://github.com/Ran-n/deizar.git` | `git@github.com:Ran-n/deizar.git` |
| GitLab | `https://gitlab.com/Ran-n/deizar.git` | `git@gitlab.com:Ran-n/deizar.git` |
| Codeberg | `https://codeberg.org/ran-n/deizar.git` | `git@codeberg.org:ran-n/deizar.git` |

```bat
git clone https://github.com/Ran-n/deizar.git C:\src\deizar
cd C:\src\deizar
cargo run
```

`cargo run` builds the app crate (the workspace's default member). A debug build keeps its console, so log lines
show in the terminal. `cargo build --release -p deizar` builds the single exe the release ships,
`target\release\deizar.exe`; it is GUI-only and needs no other file.

## Working on it

- **Checks before a push:** `bash scripts/ci.sh` from the repository root (Git Bash). It runs, in order,
  `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`,
  `cargo test --locked --workspace` and `cargo audit`. CI runs the same script on every push to `main` and on
  every pull request (`.github/workflows/ci.yml`).
- **Before a release:** `.\scripts\release-check.ps1` runs the CI checks, the coverage gates and the installer's
  build and test on this PC (see [Releases](#releases)).
- **Version:** the one number is `[workspace.package] version` in `Cargo.toml`. Every release file name, the
  `--version` output and the installer come from it.
- **The clean-code limits** are set for every crate by `[workspace.lints.clippy]` in `Cargo.toml` and the numbers
  in `clippy.toml`. An exception is `#[expect(clippy::<lint>, reason = "…")]` beside the code; a bare `#[allow]`
  fails the build.
- **Development builds and the settings:** the settings file is `%APPDATA%\Breren\deizar\settings.toml`, the log
  `%LOCALAPPDATA%\Breren\deizar\logs\deizar.log` (the previous log is kept as `deizar.log.1`). The variable
  `DEIZAR_CONFIG_DIR` points the settings at another folder; the rendered tests use it so they never touch yours.
- **Command-line options of the exe:** `deizar --version` prints `Deizar X.Y.Z` and opens no window.
  `deizar --replace-installed <download>` is the updater's elevated helper and is not for people to run.

## Tests

`cargo test --locked --workspace` runs every crate's tests. Each crate's tests are in `tests/it/` (one test
binary, named `it`), and unit tests sit beside the code in `#[cfg(test)]` modules. The test groups:

| Group | What it runs | How |
|---|---|---|
| `it` (each crate) | logic, storage, settings, the place search, the clock, the update checks and their fixtures, the signing tool, the translations and the third-party licence file | `cargo test -p <crate>` |
| `desktop` (`crates/app/deizar/tests/desktop/`) | the real `deizar.exe`, in its own window, compared pixel for pixel with the reviewed baselines in `tests/desktop/baselines/` | part of `cargo test --workspace`; `DEIZAR_SHOW_TEST_WINDOW=1` shows the window; `DEIZAR_UPDATE_BASELINES=1` records a baseline that is missing or changed, after you have looked at it |
| `desktop_real` | the same, with the real mouse and keyboard taken over | never run by `cargo test`: `cargo test --test desktop_real -- --ignored --test-threads=1` |

The rendered tests click with posted messages and capture with `PrintWindow`, so they never take the real mouse
or keyboard, and they run with the window cloaked. Each test starts the app with `DEIZAR_CONFIG_DIR` set to a
scratch folder, and with `DEIZAR_TEST_DRIVER` set to a spec, `now=<RFC 3339>;zone=<IANA zone>;region=<code>`, which
fixes the clock, the computer's zone and Windows' region, so the first start is the same on every run; a bare value
(such as `1`) keeps the system's clock and zone. The switch is read only in debug builds (a release build ignores it).
Every comparison is exact but for slight anti-aliasing. `DEIZAR_OTHER_RENDERER=1`, which CI sets, widens the margin for a
computer that smooths edges differently from the one the baselines come from; a failed run on GitHub keeps its
pictures as the artifact `failed-screenshots`. The margin is needed because GitHub's machines smooth edges differently:
on the first run all 19 screenshots failed for that alone.
With every CPU core busy, the tests of scrolled pages can fail because the screen freezes mid-scroll. That is a limit
of the tests, not a fault in the app: run them again on a quieter computer.
A driven run's window is cloaked unless `DEIZAR_SHOW_TEST_WINDOW=1`.

**Coverage:** `.\scripts\coverage.ps1` runs every crate's tests under `cargo-llvm-cov` and fails below the line
gate; `.\scripts\coverage.ps1 -Branches` checks the branch gate, which needs the nightly toolchain
(`rustup toolchain install nightly --component llvm-tools-preview`). **The gates are still 0**: Deizar has not
been measured yet. The first measurement sets `MinLines` and `MinBranches` in the script, rounded down, and
they are never lowered afterwards.

**Update tests:** debug builds read the test overrides `DEIZAR_UPDATE_SOURCES` (the forges' addresses, plain HTTP
allowed), `DEIZAR_UPDATE_KEY` (a test key in place of the built-in ones) and `DEIZAR_UPDATE_DIR` (the download
folder). Release builds ignore every one of them, so the tests run the whole path against a local server.

**Installer test:** `packaging\windows\test-installer.ps1` installs silently into a scratch folder, checks the
program, its `--version`, both shortcuts and the installed-app record, installs again over itself, uninstalls, and
fails if anything is left. It refuses to run while Deizar is installed on the account.

## Layout

The workspace has one crate per part, grouped by layer ([D1 in the design decisions](design-decisions.md#d1-the-rust-and-slint-layout-one-crate-per-part)):

```
crates/
  app/deizar/          the exe: main, start-up, the updater's glue; tests/desktop (rendered tests)
  model/
    about/             the addresses About's links open, and the licence texts it shows (its test writes THIRD-PARTY-LICENSES.md)
    board/             the clocks on the board, the converter's state, the first start
    clock/             a clock's reading (time, offset, day, sun), the sun, the converter's conversions
    places/            the place catalogue (data/*.tsv) and the search
    update/            checking, verifying and installing an update, with no window
  ui/
    shared/            the Slint files (ui/), the translations (lang/es, lang/gl), the flags (flags/), compiled once
    home/              the home page: the clocks, the search field and the converter bar
    settings/          the Settings page's choices: look, clock format, language
    about/             the About card: its links and its licence texts
    update/            the updater's banner, Settings › Updates and the checks' schedule
    texts/             the words Rust puts on screen, in each language: clock, converter, errors, updates
    workspace/         the window kit: the settings they save, the look, the language, the message line, the window's place
  platform/
    config/            settings.toml
    desktop/           the logon entry, the installed-app record, replacing the running program, window handling, the running mark
    error/             the app's one error type, AppError
    logging/           the log file
    network/           plain HTTPS requests
    storage/           moving files safely (copy, check, then remove); the desktop tests' guard for the data they must not touch
    windows/           every Win32 call: registry, elevation, cloaking the window, first paint, screen, opening files and links
  tools/
    asset-name/        deizar-asset-name: the release file names
    datagen/           deizar-datagen: builds the place data
    logo/              deizar-logo: the icon and the previews
    sign/              deizar-sign: keygen, public, sign, verify, keys
    test-forge/        fixtures and a local release server for the update tests
packaging/windows/     the Inno Setup script, build-installer.ps1 and test-installer.ps1
scripts/               ci.sh, coverage.ps1, release.ps1, release-check.ps1, release-common.ps1, codeberg-quota.ps1
assets/                logo.svg and logo-dark.svg (the app's logo), logo.ico and logo-256.png (made from it), the Breren logo
                       badges/ (the README's, saved from shields.io), screenshots/ (the README's, see below)
docs/                  this guide, the user guide, the design decisions, the name
```

`.cargo/config.toml` sets `DEIZAR_REPO`, the repository's root, for the code and tests that read files kept
there (`env!("DEIZAR_REPO")`).

## Translations

Deizar is in three languages: English (the source), Español (`es`) and Galego (`gl`). Words come from two places:

- **Slint screens:** every user-facing string is `@tr("…")` in `crates/ui/shared/ui/**/*.slint`, with the English text as the msgid. Its Spanish and Galician translations are in `crates/ui/shared/lang/{es,gl}/LC_MESSAGES/deizar-ui-shared.po`, which `crates/ui/shared/build.rs` bundles into the exe.
- **Words Rust builds:** clock wording, errors, converter notes and the updater's lines are in `crates/ui/texts/src/**`, one `match` arm per language (`en`, `es`, `gl`).

The completeness test is `crates/ui/shared/tests/it/i18n.rs` (with `i18n/po.rs` and `i18n/slint.rs`). It requires that the language folders are exactly `es` and `gl`, that every `@tr` msgid has a translation in each, that no catalogue entry goes unused, and that each translation keeps its source's `{…}` placeholders.

To add a string: write the `@tr`, add an entry with its translation to both `.po` files, add an arm for each language if it is a Rust text, and run `cargo test -p deizar-ui-shared --test it i18n`. Use the Galician and Spanish words the catalogues already use (for example Galician *reloxo*, *axustes*, *ficheiro*; Spanish *ajustes*, *archivo*). The `.po` files carry no file header: Slint's parser rejects the `#+` lines the header tool writes.

## Place data

The places are generated from four downloaded sources and checked into the repository. The app reads
them at build time; nothing is fetched at run time. The sources and their licences, with the versions the
current data uses, are in [THIRD-PARTY-LICENSES.md](../THIRD-PARTY-LICENSES.md).

| Source | Version used | Where to get it | Used for |
|---|---|---|---|
| GeoNames `cities15000.txt`, `countryInfo.txt` (CC BY 4.0) | downloaded 2026-12-22 | `https://download.geonames.org/export/dump/` (`cities15000.zip`, `countryInfo.txt`) | cities, their zones, coordinates and populations; each country's capital |
| CLDR JSON (Unicode licence v3) | CLDR 49 | the `cldr-json` release at `https://github.com/unicode-org/cldr-json` | country names and localised city names in English, Spanish and Galician |
| IANA time zone table `zone.tab` (public domain) | tzdata 2026b | `https://www.iana.org/time-zones` | a zone and coordinates for a country without a capital among the cities |
| flag-icons `flags/4x3/*.svg` (MIT) | 7.5.0 | `https://github.com/lipis/flag-icons`, tag `v7.5.0` | one flag per country |

**Download through Tor only.** Every download of a third-party source goes through a running Tor client, with the
name resolved by Tor (`socks5h`); Tor's default SOCKS port is 9050. Check that Tor is running before you start:

```bat
curl --proxy socks5h://127.0.0.1:9050 -L -o cities15000.zip https://download.geonames.org/export/dump/cities15000.zip
```

Unzip the GeoNames archive. Save the CLDR files as `terr-en.json`, `terr-es.json`, `terr-gl.json` (the
`cldr-localenames-full/main/<lang>/territories.json` files) and `tz-en.json`, `tz-es.json`, `tz-gl.json`
(the `cldr-dates-full/main/<lang>/dates/timeZoneNames.json` files) in one folder. Keep the flag-icons
`flags/4x3` folder as it is. Then:

```bat
cargo run -p deizar-datagen -- <geonames folder> <cldr folder> <tz folder> <flags folder> <repository>
```

For example, `cargo run -p deizar-datagen -- C:\data\geonames C:\data\cldr C:\data\tz C:\data\flag-icons\flags\4x3 C:\src\deizar`.
It writes `crates/model/places/data/countries.tsv` and `cities.tsv`, and the flags into `crates/ui/shared/flags/`,
then prints how many countries and cities it wrote. It prints a `note:` line for each place it had to work around.

When a source's version changes, also update the version numbers in `crates/model/about/tests/it/third_party.rs`
(its data sections say which versions are used), then write the licence file again with
`DEIZAR_UPDATE_GOLDEN=1 cargo test -p deizar-about` (see [Third-party licences](#third-party-licences)).

## Logo

`assets/logo.svg` is the app's logo. `cargo run -p deizar-logo -- <preview folder>` turns it into
`assets/logo.ico` (16 to 256 px, embedded in the exe by `build.rs`) and `assets/logo-256.png`, and writes previews
of both logo variants at 256, 32 and 16 px on white and on the dark canvas into the folder given. Look at the
previews at each size before a release.

The logo is the Earth tilted against the sun, gold on its day side and blue on its night side: "where the day is",
the meaning of the [name](name.md). `assets/logo-dark.svg` is the same drawing with a thin light edge, so the tile
stands out on a dark background. The maintainer chose it over the other drafts, in its version with shading and depth.

Each file in `assets/screenshots/` holds a light and a dark picture and shows the one that fits the reader's look. They
come from a debug build in its test mode (see [Tests](#tests)) with prepared settings and
`DEIZAR_TEST_DRIVER="now=2026-05-14T18:45:00Z;zone=Europe/Madrid;region=ES"`: the board with 18 places at 960×348, the
converter and the search at 860×400. No test compares them, so take them again when the look changes.

The Breren logo (`assets/breren-logo.svg`, and `breren-logo-dark.svg` for the dark look) is the company's original
logo. Never replace it with the simplified mark.

## Releases

A release is built by CI from a pushed tag and published by the maintainer's machine after signing. Each release
has exactly these files for Windows, the only target:

| Runner | Target | Files, for version `X.Y.Z` |
|---|---|---|
| `windows-2022` | `windows-x86_64` | `deizar-X.Y.Z-windows-x86_64-portable.exe` (one file, runs from anywhere), `deizar-X.Y.Z-windows-x86_64-setup.exe` (the installer), and for each of them a `.b3` checksum and a `.minisig` signature: six files |

The release workflow makes the first four (the two exes and their `.b3`); the `.minisig` files are added by the
maintainer. The name of each file comes from `deizar-asset-name`, which the workflow and the app both call.

**Steps:**

1. Choose the new version's level from the diff. Set `version` under `[workspace.package]` in `Cargo.toml`. The
   first release, 0.1.0, is not bumped.
2. In `CHANGELOG.md`, rename `## [Unreleased]` to `## [X.Y.Z] — YYYY-MM-DD` (the release workflow fails when
   that heading is missing) and start a new `## [Unreleased]` above it.
3. Run `.\scripts\release-check.ps1` on the commit to release: the CI checks, the coverage gates and the installer's
   build and test on this PC. Stop on any failure.
4. Commit, then create the tag on that commit and push the branch and the tag to all three forges:
   `git tag vX.Y.Z` and `git push <remote> main vX.Y.Z` for `github`, `gitlab` and `codeberg`. The tag must be the
   checked-out commit, or the signing script refuses.
5. The `release` workflow (`.github/workflows/release.yml`) checks that the tag matches `Cargo.toml` and that the
   changelog has a section for it, runs the CI checks, builds the portable exe and the installer for
   `windows-x86_64` with `DEIZAR_RELEASE_TARGET` set, tests the installer, writes the `.b3` files, attests the build
   and creates a **draft** GitHub release with the changelog section as its notes.
6. From the tag's checkout on the maintainer's machine, run `.\scripts\release.ps1`. It downloads the draft's files,
   checks each `.b3`, checks each exe's build attestation (`gh attestation verify`), signs the two exes with the
   release key, verifies the signatures, uploads the two `.minisig` files to the draft, creates the GitLab and
   Codeberg releases with all six files, publishes the GitHub draft, and checks that every forge lists every file at
   its size. `-DryRun` runs the read-only steps and prints the rest. A file that fails a check is never signed.

**The installer, built and tested by hand** (the release workflow does the same on CI; `release-check.ps1` does it on this PC):

```bat
.\packaging\windows\build-installer.ps1 -Binary target\release\deizar.exe -OutputDir dist
.\packaging\windows\test-installer.ps1 -Installer dist\deizar-X.Y.Z-windows-x86_64-setup.exe
```

`build-installer.ps1` reads the version from `Cargo.toml`, needs Inno Setup 6, and prints the path of the setup it made.
`test-installer.ps1` refuses to run while Deizar is installed on the account.

**Requirements for step 6:** `gpg` holding the maintainer's key with no passphrase prompt, the encrypted signing key
(see [Signing keys](#signing-keys)), `gh` and `glab` signed in, `b3sum` 1.8.7, Git Bash, and the environment
variable `CODEBERG_TOKEN` (a Codeberg token that can create releases). Codeberg's storage quota can refuse a file;
`scripts/codeberg-quota.ps1` then frees this repository's oldest release files only as far as the new one needs,
and notes on each stripped release that GitHub has every file. The quota is the account's, shared by all its
repositories: when this repository's old files don't free enough, the script stops before it publishes the GitHub
draft, and the rest is done by hand. For 0.1.0, Codeberg got the installer only, with a note there pointing to GitHub
and GitLab for the portable version.

The repositories the script names are `Ran-n/deizar` on GitHub and GitLab and `ran-n/deizar` on Codeberg; all three
must exist and be public before the first release.

**Testing a release file by hand** (any user, or the maintainer after a release): `b3sum --check <file>.b3`, then
`minisign -Vm <file> -P <key>` with one of the two keys printed in the README.

## Signing keys

Each release is signed with the release signing key, a random Ed25519 key generated by `deizar-sign` and kept in
minisign's format. There are two keys: the signing key, which signs every release, and a backup key, which signs
only a rotation release. Both public keys are built into the app (`crates/model/update/src/signature/keys.rs`,
`RELEASE_KEYS`, signing key first) and are published in the README. The `deizar-sign keys` command prints them in
minisign's form; a test checks that the README lists them.

| Key | Where it lives | Who uses it |
|---|---|---|
| Signing key | `~/.release-keys/deizar-release-signing.key.gpg`, encrypted to the maintainer's GPG key (the fingerprint on the `GPG` line of `CONTRIBUTORS`), plus a copy in the maintainer's password manager | the release script, unattended |
| Backup key | only the maintainer's password manager; no file on any computer | used for a key rotation only |

**Signing a release** (the release script does this; by hand, from Git Bash):

```bash
gpg --batch -q --pinentry-mode error -d ~/.release-keys/deizar-release-signing.key.gpg \
  | target/release/deizar-sign sign - deizar-X.Y.Z-windows-x86_64-portable.exe deizar-X.Y.Z-windows-x86_64-setup.exe
target/release/deizar-sign verify deizar-X.Y.Z-windows-x86_64-portable.exe deizar-X.Y.Z-windows-x86_64-setup.exe
```

The key is decrypted straight into the signing tool through the pipe and is never written to a file. With a
password manager instead of GPG, the same pipe starts with `keepassxc-cli show -s -a Password <database> "<entry>"`.
`deizar-sign` reads a key from a pasted prompt or from standard input, trims the whitespace around it, signs only
files named for the checkout's version, and never overwrites an existing `.minisig`.

**Making the keys** (once, or for a rotation):

1. `target/release/deizar-sign keygen <file>` writes a new key in a new file; it never overwrites one. Make one for
   the signing key and one for the backup. Put the two public keys (hex) into `RELEASE_KEYS`, signing key first.
2. Publish both public keys in minisign's form in the README, and run `cargo test -p deizar-sign` (the test that
   compares them with the README).
3. Save both secret files in the password manager. Delete nothing until both are saved.
4. Check that each file still gives its public key: `deizar-sign public <file>`, against `RELEASE_KEYS`.
5. Encrypt the signing key to the maintainer's GPG key:
   `gpg --batch -e -r <fingerprint> -o <file>.gpg <file>`. Check that `gpg --batch -q -d <file>.gpg` gives back the
   same bytes (compare BLAKE3 hashes, never print the key). Then remove the plain signing file.
6. Remove the plain backup file the same way.

**Removing a plain key file:** overwrite it, then remove it, with `shred -u -z -n 3 <file>` in Git Bash, and check
it is gone. Never use `rm`, `del` or the Recycle Bin for one.

**Rotation:** the backup key is handed over for the rotation only, piped or pasted, and never written to the repository.
The rotation release is signed with it, then the copy is removed. The new key pair follows the steps above.

**Rules:** the signing key never goes to CI, a forge or the repository. Its folder, `~/.release-keys/`, holds nothing
else. If the GPG key changes, re-encrypt every `.gpg` file to the new fingerprint before the old key goes, and check
each. A GPG key without a passphrase is what lets the release run unattended; if it ever gains a passphrase, or is
missing, the release stops and the maintainer is asked, rather than falling back to a plain key file.

## Third-party licences

`THIRD-PARTY-LICENSES.md` lists the data and artwork the app ships, with its licence, and every crate built into the
app with its version and licence. It is written by a test, not by hand:

```bat
set DEIZAR_UPDATE_GOLDEN=1
cargo test -p deizar-about
```

Without the variable, the same test fails when the file is out of date, so the check runs with every `cargo test`.
The licence texts of the data (the Unicode licence and flag-icons' MIT licence) are in `crates/model/about/tests/it/data/`.
