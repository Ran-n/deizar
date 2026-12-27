<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:16:56.557944
+ Revised: 	2026/12/27 13:52:06.237973
-->

# Design decisions

[README](../README.md) · [User guide](user-guide.md) · [Development guide](development.md) · **Design decisions** · [Name](name.md)

Why the code is laid out as it is. Each entry is a short architecture decision record: the **Context**
(the problem, with the files involved), the **Decision**, its **Consequences** (what gets easier and what
it costs) and its **Status**. Decisions are never deleted: one that is reversed gets the status
`Superseded by Dn`, and the new entry says why.

What the app does, and how it behaves, is in the [user guide](user-guide.md).

## D1. The Rust and Slint layout, one crate per part

**Context:** Deizar is a small desktop program for Windows, built in Rust with the Slint toolkit. The
author's standard for Rust and Slint desktop apps sorts code into five layers (app, model, ui, platform,
tools) with one crate per part.

**Decision:** every part is a crate under `crates/<layer>/<name>`, and the workspace's members are
`crates/*/*`:

- `app/deizar`: the exe and its composition root (`main.rs`, the window's start-up, the updater's glue).
- `model/`: `about` (the addresses About's links open, the licence texts it shows), `board` (which clocks
  are on the board, the converter's state), `clock` (a clock's reading, the sun, conversions), `places` (the
  place catalogue and its search), `update` (checking, verifying and installing an update, UI-free).
- `ui/`: `shared` (the Slint files, the flags, the translations; compiled once), `home`, `settings`,
  `about`, `update` (Rust for each screen), `texts` (the app's words in Rust: errors, clock wording,
  converter notes), `workspace` (the window kit: the theme and the models shared between screens).
- `platform/`: `config` (`settings.toml`), `desktop` (the logon entry, the installed-app record, replacing
  the running program, window handling), `error`, `logging`, `network` (HTTPS), `storage` (safe file moves,
  the desktop tests' guard), `windows` (Win32 calls).
- `tools/`: `asset-name` (the release file names), `datagen` (builds the place data), `logo` (the icon),
  `sign` (the release signing tool), `test-forge` (the fixtures the update tests use).

**Deviations from the skeleton:** none in the crate layout. The tree is the approved Rust + Slint layout:
the `.slint` files compile once in `ui/shared` with their `lang/` catalogues, the feature crates are Rust
only, the Rust-side texts are their own crate (`ui/texts`), and the shared error type is in `platform/error`.
The release tools sit in `tools/`, outside the app, and the app and the release workflow both name release
files through `tools/asset-name`.

**Consequences:** each part can be read and tested on its own, and the release tools stay out of the
shipped exe. The cost is more crates and more `Cargo.toml` files.

**Status:** Done.

## D2. Settings in one TOML file, with a format number

**Context:** the app must remember the clocks, the converter, the look, the language, the window and the
update state between runs, and a newer version may write a file an older one can't read.

**Decision:** one file, `settings.toml`, in `%APPDATA%\Breren\deizar` (`platform/config`). Every field is
written each time a change is saved (through a temporary file, so a save that fails part way leaves the
old file whole). The file has `format = 1`:

- a file from a newer format is not read; the app starts with its defaults, keeps the file, and checks
  for an update (`AppError::NewerSettings`);
- a file that can't be read is copied to `settings.toml.bad` before it is next replaced, so nothing is lost
  silently. If that copy can't be made, nothing is written.

The board is saved at once after each change: a clock added, removed or moved, the converter opened, moved
or closed, and the chosen look, language and clock format.

**Consequences:** an older Deizar never overwrites a newer file's data. A damaged file costs the defaults
but never the user's old data. Each save is a full rewrite of a small file.

**Status:** Done.

## D3. The place data is bundled and built offline

**Context:** the app must name countries and cities in three languages, and know each one's time zone and
flag, without a network connection and without depending on a web service.

**Decision:** `tools/datagen` reads the downloaded sources once and writes them into the repository:
`crates/model/places/data/countries.tsv` and `cities.tsv`, and the flags into `crates/ui/shared/flags/`.
The sources and their licences are listed in [THIRD-PARTY-LICENSES.md](../THIRD-PARTY-LICENSES.md).
Bundled into the exe: the catalogue, the flags and the time zone rules (jiff carries the IANA zone database
inside the exe on Windows, `jiff`'s `tzdb-bundle-platform`). The app itself makes no request for names,
zones or flags.

Only cities of 15 000 people or more are in the catalogue, with the alternate names of cities under a
million people left out; the catalogue lists the most populous city first, which the search's order keeps.

The procedure to regenerate the data is in [development.md](development.md#place-data).

**Consequences:** the data is as current as the last regeneration; a new country or a changed time zone
arrives in a release, not on its own. The exe is bigger, and a regeneration needs the sources downloaded
by hand.

**Status:** Done.

## D4. Dependencies point one way

**Context:** a layered layout only helps if the layers keep their direction. Common mistakes are logic that
names a UI toolkit, or a shared crate that reaches back into the app.

**Decision:** the dependency direction is `app → ui → model → platform`, with `tools` outside the shipped
exe. `crates/app/deizar/tests/it/architecture.rs` checks it on `cargo metadata` and runs with `cargo test`:
the model never uses the UI or the app, the platform never uses the UI or the app, the feature screens
never use each other, and only `ui/shared` compiles Slint. Cargo itself refuses dependency cycles.

**Consequences:** the logic of the clocks, the board, the updates and the place search can be built and
tested without the window. A new dependency that breaks the direction fails the test.

**Status:** Done.

## D5. Madrid's zone is Paris to Windows, so the region decides

**Context:** Windows names a time zone by its offset and its region. A computer in Madrid reports
`Europe/Paris` (the "Romance Standard Time" zone), so the first start, which takes the computer's own
country from its zone, would show France.

**Decision:** a first start uses Windows' region (the part after the language, `ES` in `gl-ES`) when that
country's capital keeps the same clock as the computer right now. Otherwise it takes the country whose
capital keeps the computer's zone, else the largest city in that zone (`model/board/src/starting.rs`). An
unknown region falls back to the zone. The tests pin both cases: `Europe/Paris` with region `ES` gives Spain,
and with an unknown region gives France.

**Consequences:** a computer whose region and zone disagree (a Spanish user on a French-set PC) still gets a
sensible first board. The rule runs only at the first start; after that the saved board is used as it is.

**Status:** Done.

## D6. The converter: the spring gap and the autumn fold

**Context:** a time set on one clock may not exist on another that day (the clocks jump forward past it), or
may happen twice (the clocks go back over it).

**Decision:** the converter keeps the picked time as a wall clock on the reference clock's zone, and
converts it with `deizar_clock::convert`, which reports one of three answers:

- **Exact:** shown as is.
- **Skipped** (the spring gap): the note says the time doesn't happen in that place that day, and shows the
  time it is there (for example `02:30` gives `03:30`).
- **Repeated** (the autumn fold): the note says the time happens twice and the clocks show the first one.

A time that doesn't read (typed as `25:99`) is refused with a message, and a date beyond the calendar jiff
covers is refused. The converter's steps are ±15 minutes, ±1 hour and ±1 day, and each step leaves the
reference clock unchanged.

**Consequences:** the converter never shows a time that doesn't exist without saying so. The second
occurrence of a repeated time can't be picked; the app shows the first.

**Status:** Done.

## D7. Day, twilight and night from the sun's height

**Context:** each tile shows whether it is day in that place, and a tile's colour should match the sky
there, not the computer's.

**Decision:** `model/clock/src/sun.rs` computes the sun's height above the horizon at the place's
coordinates. Day starts when the sun's upper edge shows, at −0.833°. Twilight runs from there down to
−6° (civil twilight, the dawn and dusk light). Below −6° is night. Each tile is tinted to match, and
screen readers hear the same word.

**Consequences:** the reading is an approximation of the sun's position, good for a glance, not for
navigation.

**Status:** Done.

## D8. In-app updates: two forges, a minisign signature, checked before the download

**Context:** the updater downloads a program and runs it, so a tampered or substituted file would run with
the user's rights. The release files carry no Windows (Authenticode) signature, and HTTPS only proves that a
file came from a forge, not that the author made it. The author's apps all update the same way.

**Decision:** `model/update`, one module per concern.

- **Which build (`target`):** a release build has its target compiled in (`DEIZAR_RELEASE_TARGET`, set by
  the release workflow); Deizar has one target, `windows-x86_64`. Any other build is from source and never
  checks for an update or replaces itself.
- **Asset names (`model/update/src/target.rs`, `tools/asset-name`):** one function builds every release file's name. The app
  and the release workflow both call it, so they can't disagree. There is no older name to keep, as Deizar
  has never shipped.
- **The check (`source`, `check`):** GitHub's and GitLab's latest releases are asked at the same time on each
  check, and the newest version either one reports is offered. A release is only offered when it is newer
  than the running copy; a pre-release is only offered to a copy that is itself a pre-release. A request
  carries the URL and an `Accept` header, and no account or identifier.
- **When it checks (`schedule`):** every start checks, 2 seconds after the window opens, however recent the last run's
  check was, so a new version is said as soon as Deizar opens. The saved time of the last check is only a record.
  While Deizar stays open it checks again an hour after an answer, since a release can come at any time, and a
  quarter of an hour after a failure or a release whose files are still going up, since those change soon. A check that
  fell due while the computer slept runs as soon as it is back. A clock set back costs at most one wait.
- **The proof (`signature`, `download`):** each release file has a `<file>.b3` (its BLAKE3 hash) and a
  `<file>.minisig`, a signature in minisign's format. The trusted comment names the release, the version, the
  file and its BLAKE3 hash: `deizar-release-v2 version:<v> file:<name> blake3:<hex>`. The signature covers the
  file's BLAKE2b-512 hash (minisign's prehashed mode), then the comment. The signature names its key by an
  8-byte ID, and a signature whose ID is not a trusted key's is refused. Two checks run in this order: before
  any byte of the file is requested, the comment must match the offered version, name and BLAKE3 hash and the
  signature must verify; then the file is streamed into a temporary file, hashed as it arrives, and the
  signature is checked over the bytes received. Limits: 200 MiB, 60 seconds without data, 30 minutes in all.
  Anything that fails deletes the file.
- **The keys:** two public keys are built into the app, the signing key and a backup. A signature by either is
  accepted. The README publishes both, and a test checks that it does.
- **Installing (`install`, `platform/desktop`):** a portable copy replaces its own exe: the new file is copied
  beside the old one before the old one is moved aside, and the old one comes back if the swap fails. An
  installed copy (the folder an installed-app record names, this user's or the machine's, is the program's
  folder) is offered the release's
  setup instead, verified the same way, and runs it when Deizar closes to restart, silently
  (`/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`, `/DIR`, a log and a note), so the
  shortcuts, the uninstaller and the record are renewed exactly as a fresh install would. The setup waits for
  the closing copy by its running mark and reopens Deizar when it ends. The setup is told the mode the copy has
  (`/CURRENTUSER` or `/ALLUSERS`): with a record of each kind it would take its default for either. A note
  left from a setup that stopped is reported at the next start. Leftover download files are removed after 40 minutes.
- **Installing as an administrator:** a copy whose record is the machine's runs the same setup through an elevated
  run of its own program (`--replace-installed <download>`, one administrator prompt). The record decides this, not
  whether the folder can be written. A portable copy in a folder the user can't write swaps its exe the same way.
  - The prompt comes while Deizar is still open. After a no, or when the elevated run refuses, Deizar stays open and
    says the update wasn't installed. After a yes the setup waits for Deizar to close.
  - The elevated run trusts nothing it is given. It opens the download once, without following a link, reads it into
    memory (200 MiB at most) and checks those bytes against the signature. Only they are written and run.
  - The download folder belongs to the user, and any program of theirs can turn it into a link at any moment, even
    after it was checked. So nothing elevated writes or deletes there. The checked copy, the setup's log
    (`deizar-update-setup.log`), its process id (`deizar-setup.pid`), its temporary folder (`deizar-update-temp`) and
    the reason of a refusal (`deizar-update.reason`) stay in the program's folder, and the uninstaller removes them.
  - The temporary folder is there because Inno Setup unpacks its second stage into it and starts it by path. In
    the user's own Temp, a program of theirs could move that folder away and put another in its place.
  - The app's own note in the download folder is the app's to delete. An elevated setup deletes a note only in the
    program's folder, also when an older version's command line names one elsewhere.
  - The setup reopens Deizar only when it runs as the person whose session it is. When Windows asked for another
    account's password, Deizar would open as that administrator, so the user opens it again.
- **For all users by default:** the installer proposes all users, in Program Files; one user alone stays the second
  choice and is the only one whose updates need no administrator permission. An update keeps the mode a copy has
  (`UsePreviousPrivileges`, which Setup honours only while `PrivilegesRequiredOverridesAllowed` includes `dialog`).
- **Quitting during an update:** quitting mid-download cancels it, deletes the file and waits up to 5 seconds for
  the download thread. Once the install step has started, the wait is up to 60 seconds, so Deizar never exits
  halfway through putting a verified file in place.
- **An old all-users copy:** a per-user installed copy that finds an all-users install record for another folder
  offers **Remove the old copy** in the strip, which runs that copy's uninstaller with administrator rights;
  × hides it until the next start. A portable copy and the all-users copy itself never show it.
- **Overrides:** only debug builds read the test overrides (`DEIZAR_UPDATE_SOURCES`, `DEIZAR_UPDATE_KEY`,
  `DEIZAR_UPDATE_DIR`). A release build ignores them, so a release can't be pointed at another server.

**Compared with common practice:** most desktop updaters trust the HTTPS download, or an Authenticode
certificate bought from a certificate authority. Here the trust is the author's own key, with no certificate
to buy or renew, and a compromised forge account alone can't push a working update. Signing the version and
the file name with the hash means a genuine copy of another version or target can't be served as the offered
one. Checking the proof first means a forged release costs two small requests, not a download.

**Consequences and accepted limits:**

- No operating-system code signing. The first download from a release page isn't covered by the signature,
  only updates are, so Windows may warn about the first download (the README says so).
- No rollback to an older version.
- An all-users copy in a folder other people can write to (chosen by hand; Program Files isn't one) is only as safe as
  that folder: whoever can change `deizar.exe` can change what the administrator prompt runs.
- The elevated run of 0.1.0 still leaves its notes in the download folder. Only a copy of 0.1.0 in a folder that needs
  an administrator is concerned (installed for all users, which was not its default, or portable), and only for its
  last update.
- A forge that reports a higher version counts as the newest offer. Its download then fails the signature check,
  and the error is shown.
- The build attestation proves that the release workflow built a file, not that the workflow was honest.
- The signing key is kept encrypted (see [development.md](development.md#signing-keys)). A lost signing key is
  replaced by the backup key in a release that ships new built-in keys; copies that trust only the lost key
  need one manual download.

**Status:** Done.

## D9. No tray icon, no start at logon, no proxy, Windows only

**Context:** a world clock can run in the tray and start at logon, and many apps route traffic through a
proxy. Deizar's first version doesn't need any of these.

**Decision:**

- No tray icon, no hidden mode and no close-to-tray: closing the window quits the app. The author chose no
  tray (2026-12-22).
- The start-at-logon code exists in `platform/desktop` (the Run key for the current user), but no screen
  offers it yet, so the app does not start at logon.
- Proxies are not supported: `platform/network` connects directly (see its module documentation). This is
  deliberate for now; adding a proxy means a new setting and a new test of each request.
- Windows 10 (version 1809) or newer, 64-bit, is the only target. Other targets are not built.

**Consequences:** the app is simpler, and a closed window means nothing runs. A user behind a proxy that
requires it can't reach the update servers; the app then reports the failed check and keeps working.

**Status:** Accepted; revisit when a user asks for one of them.

## D10. One window, no single-instance lock

**Context:** the installer must know whether the app is running, to close it before replacing it and to ask
the user to quit before an uninstall.

**Decision:** a running copy holds a named mutex (`platform/desktop/src/running_mark.rs`), one for any copy
and one named after its install folder. The second is also held for the whole computer (`Global\`), so the
installer sees a copy open in another person's session. Everybody may see that one, whoever opened the first copy;
a copy that can't hold it logs that and runs on. The installer checks the folder's two names: it closes or waits for
a copy of its own session, and stops before changing anything when the only copy is in another. With one open in each,
it closes its own session's and then fails on the program file, which is in use. The marks are not a lock on starting. Two
copies can run at once: each reads the same settings file, and the last one to save wins.

**Consequences:** the installer always knows whether the app runs. Running two copies is not blocked,
and both write the same settings file. Another account on the computer can hold the computer's mark on purpose and so
hold up an update or an uninstall, but nothing more. A copy of 0.1.0 has no such mark and isn't seen from another session.

**Status:** Accepted; Deizar has no single-instance lock.

## D11. The title bar follows the app's look, through Slint's winit access

**Context:** Windows draws a window's title bar light or dark from its own setting (Settings ›
Personalisation › Colours). Slint 1.18 passes the app's colour scheme to the window frame only on Linux
desktops, so with Windows set to dark, Deizar's light look had a black title bar. The native window is
created only once the event loop runs, after the look is first applied, and setting the title bar's DWM
attribute by hand was overwritten when winit created the window.

**Decision:** the app selects Slint's winit backend with a window-attributes hook that gives each new
native window the look applied last (`ui/workspace/src/theme.rs`, `window_theme`), and applying a look
also sets it on the existing window (`with_winit_window`, `set_theme`). winit then keeps that theme and
no longer follows Windows' setting.

**Consequences:** the title bar always matches the look, at the start and after a switch in Settings.
It uses Slint's `unstable-winit-030` feature, whose API may change in any Slint minor release, so the
workspace holds Slint to `~1.18`; moving to a newer Slint means checking this hook still exists.

**Status:** Accepted.
