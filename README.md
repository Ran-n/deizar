<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:16:49.374741
+ Revised: 	2026/12/23 09:07:55.927493
-->

<div align="center">

<img src="assets/logo.svg" width="160" alt="Deizar's logo: the Earth, lit on its day side">

# Deizar

### Every country's hour at a glance

Deizar is a world clock for Windows. Put the countries and cities you care about on one board, and see the time in each
one and where the day is right now.

<a href="https://github.com/Ran-n/deizar/releases/latest"><img src="assets/badges/download.svg" alt="Download for Windows"></a>

<a href="https://github.com/Ran-n/deizar/releases"><img src="assets/badges/github-releases.svg" alt="GitHub releases"></a>
<a href="https://gitlab.com/Ran-n/deizar/-/releases"><img src="assets/badges/gitlab-releases.svg" alt="GitLab releases"></a>
<a href="https://codeberg.org/ran-n/deizar/releases"><img src="assets/badges/codeberg-releases.svg" alt="Codeberg releases"></a>

<a href="https://github.com/Ran-n/deizar/releases/latest"><img src="https://img.shields.io/github/v/release/Ran-n/deizar?label=version&color=2f54d6" alt="Latest version"></a>
<a href="LICENSE"><img src="assets/badges/license.svg" alt="License: PayBack License v2.0"></a>

<img src="assets/screenshots/board.svg" width="900" alt="Deizar's board: 18 tiles, each with a flag, the time, the place and how far it is from the computer's time, from Spain at 20:45 to New Zealand at 06:45 tomorrow; a sun marks the places in daylight and a moon those at night">

<a href="#why-deizar">Why Deizar?</a> · <a href="#a-closer-look">A closer look</a> · <a href="#a-session-in-deizar">A session</a> · <a href="#download-and-install">Download</a> · <a href="#getting-started">Getting started</a> · <a href="#privacy-and-your-data">Privacy</a> · <a href="#questions">Questions</a> · <a href="#run-from-source">Run from source</a> · <a href="#technical-details">Technical details</a>

</div>

> [!NOTE]
> Deizar 0.1.0 is the first release. Not in this version: a tray icon,
> starting at logon and proxy support (see the [design decisions](docs/design-decisions.md)).

---

## Why Deizar?

A group of friends, a team or a family spread over several countries needs to know when to call, meet or send an
email. Phones show the time in one place at a time, and a search for "what time is it in Lisbon" answers one question
only. Deizar keeps the places you choose on one screen, always up to date.

- **Every clock at once.** Each place is a tile with its flag, its time and how far it is from yours.
- **Day, dusk or night, at a glance.** Each tile is tinted by the sky over its place.
- **Convert a time.** Pick a time on one clock and see what it is on all the others, with the clocks' changes handled.
- **Works offline.** The place names, time zones and flags are in the app. The network is used only for updates.
- **Keeps itself up to date.** A new version is offered once a day, checked and signed before it installs.

---

## A closer look

Everything is on one page: the search field, the converter and the board. **Settings** is behind the gear.

<table>
<tr>
<td align="center" width="50%"><img src="assets/screenshots/search.svg" width="430" alt="The word new typed in the search field, with a list under it: New Caledonia, New Zealand, Papua New Guinea, Delhi, New York City, marked as on the board, and more"><br><b>Search</b><br>Find a country or a city and add its clock</td>
<td align="center" width="50%"><img src="assets/screenshots/convert.svg" width="430" alt="The converter set to 09:30 in Spain, with buttons to move it by a day, an hour or 15 minutes; every tile shows its time at that moment"><br><b>Convert a time</b><br>Pick a time on one clock and see it on all the others</td>
</tr>
</table>

---

## A session in Deizar

1. **Start Deizar.** Your own country comes first, then the United States, Brazil, the United Kingdom, India, China,
   Japan and Australia. Each tile shows its place's time and whether the sky over it is day, dusk or night.
2. **Add a place.** Type `lisb` into **Country or city…**. Lisbon comes up under the field; press **Enter** to add
   its clock at the end of the board.
3. **Read a meeting time.** Press **Convert a time**. It opens on your first clock at the time now. Press **+1 h** twice:
   every clock moves forward two hours, and Lisbon's tile shows what time it is there at that moment.
4. **Move a place.** Right-click Lisbon's tile and choose **Move to the start**, so it is the first thing you see.
5. **Close the converter.** Press **Back to now**. The converter closes and every clock shows the time now again.

---

## Download and install

Deizar is for Windows 10 (version 1809) or newer, 64-bit. Get the files from the
[latest release](https://github.com/Ran-n/deizar/releases/latest), or from the same release on
[GitLab](https://gitlab.com/Ran-n/deizar/-/releases) or [Codeberg](https://codeberg.org/ran-n/deizar/releases).
Codeberg has only the installer of 0.1.0, for lack of storage there; the portable version is on GitHub and GitLab.

| File (`X.Y.Z` is the version, `0.1.0` for the first release) | What it is |
|---|---|
| **`deizar-X.Y.Z-windows-x86_64-setup.exe`** | **The installer. Pick this one on Windows.** It installs Deizar for your user only, with no administrator password: a Start menu entry, an optional desktop shortcut, and an uninstaller. |
| `deizar-X.Y.Z-windows-x86_64-portable.exe` | The portable version: one file that runs from wherever you put it and installs nothing. |

Each file has a `.b3` checksum and a `.minisig` signature next to it, with the same name plus the extension
(`deizar-X.Y.Z-windows-x86_64-setup.exe.b3`, `…setup.exe.minisig`). Deizar checks the signature itself before it
installs an update; you only need them for the check below.

Deizar updates itself: it offers a new version once a day and installs it when you say so
([Updates in the user guide](docs/user-guide.md#updates)). Your settings are kept when you update, and when you uninstall.

> [!NOTE]
> **Windows:** Deizar isn't code-signed for Windows, so SmartScreen may warn that the publisher is unknown the first time you
> run a download. Choose **More info**, then **Run anyway**. The `.minisig` files are Deizar's own signatures; they don't
> replace Windows' code signature.

<details>
<summary><b>Check that a download is genuine</b></summary>

Check the checksum: in a terminal, in the folder with the files,

```bat
b3sum --check deizar-X.Y.Z-windows-x86_64-setup.exe.b3
```

Check the signature with [minisign](https://jedisct1.github.io/minisign/), using either of the two release public keys:

```bat
minisign -Vm deizar-X.Y.Z-windows-x86_64-setup.exe -P RWRqn4FOeuq6JwEhLzbJQVb9J2EI2GwY4BQekCIjUmZg4hDOr0apHDVT
minisign -Vm deizar-X.Y.Z-windows-x86_64-setup.exe -P RWSoNJtWzCkvXSBWKW5xgj59vUDDKMaUe5flX9nQiqNhQW8B/0GelIxe
```

The first key is the signing key, which signs every release; the second is the backup key. The same keys in hex, as
Deizar has them built in:

- signing key: `01212f36c94156fd276108d86c18e0141e902223526660e210ceaf46a91c3553`
- backup key: `2056296e71823e7dbd40c328c6947b97e55fd9d08aa361416f01ff419e948c5e`

Each release was also built by GitHub's build workflow, which is recorded as an attestation. With the GitHub CLI:

```bat
gh attestation verify deizar-X.Y.Z-windows-x86_64-setup.exe --repo Ran-n/deizar
```

</details>

---

## Getting started

1. Download `deizar-X.Y.Z-windows-x86_64-setup.exe` and run it. Click **Next** through the installer.
2. Open **Deizar** from the Start menu. The board shows your own country first, with the usual seven places after it.
3. Type a country or a city into **Country or city…**, and press **Enter** to add it.
4. Right-click a tile to move it, convert from it or remove it.
5. Open **Settings** (the gear button) to choose light or dark, 24-hour or 12-hour time, and the language.

The [user guide](docs/user-guide.md) covers every part of the app, and its **Troubleshooting** section covers the common problems.

---

## Privacy and your data

- **No account, no telemetry.** Deizar asks for nothing about you and sends no usage data.
- **A daily check, and the updates themselves.** Deizar asks GitHub and GitLab for the latest release once a day, and
  downloads an update only when you choose to install it. The requests carry no account and no personal data. Turn the
  daily check off in **Settings › Updates** with **Check for updates automatically**.
- **Your data stays on your computer.** Your board, the converter, the look, the language, the window's place and the
  update settings are saved in `%APPDATA%\Breren\deizar\settings.toml`. Uninstalling leaves that file.
- **Nothing is fetched for the places.** The names, time zones and flags are built into the app.
- **The log is yours.** The log file is `%LOCALAPPDATA%\Breren\deizar\logs\deizar.log`. It can contain file paths, which
  include your Windows user name, so check it before you share it.

---

## Questions

<details>
<summary><b>Is it free?</b></summary>

Yes, for people and not for profit. Deizar is licensed under the [PayBack License (PBL) v2.0](LICENSE); commercial use is
subject to its revenue-share terms. Read the licence for the exact terms.

</details>

<details>
<summary><b>Do I need an account or a key?</b></summary>

No. There is nothing to sign up for and nothing to activate.

</details>

<details>
<summary><b>What does it work with?</b></summary>

Windows 10 (version 1809) or newer, 64-bit. It doesn't sync with other devices, set alarms or read your calendar.

</details>

<details>
<summary><b>Which computers does it run on?</b></summary>

Any 64-bit Windows 10 (1809) or newer computer. Other systems aren't supported yet.

</details>

<details>
<summary><b>Does it replace my phone's world clock?</b></summary>

It is for keeping several places in view at once, and for converting a time between them. Your phone's clock is still the
one to set alarms with.

</details>

<details>
<summary><b>How do I update it?</b></summary>

It checks once a day and shows a strip across the top of the window when a new version is out. **Update and restart**
installs it. See [Updates](docs/user-guide.md#updates).

</details>

<details>
<summary><b>My own country is wrong on the first start. Why?</b></summary>

The first start uses Windows' region and your computer's time zone, and Windows reports some countries' zones in a
neighbour's name. Remove the wrong clock and add your country. See [Troubleshooting](docs/user-guide.md#troubleshooting).

</details>

<details>
<summary><b>What does the name mean?</b></summary>

Deizar means "where the day is": *deiz* is Breton for "day" and *-ar* is the Galician and Latin "place of". See
[the name](docs/name.md).

</details>

<details>
<summary><b>How do I report a problem?</b></summary>

Open an issue on [GitHub](https://github.com/Ran-n/deizar/issues), [GitLab](https://gitlab.com/Ran-n/deizar/-/issues) or
[Codeberg](https://codeberg.org/ran-n/deizar/issues). [CONTRIBUTING.md](CONTRIBUTING.md#reporting-bugs) says what to include.

</details>

---

## Run from source

You need [Rust](https://rustup.rs/) (the compiler version is pinned in `rust-toolchain.toml`, which rustup installs by itself)
and the Visual Studio Build Tools with the C++ workload. Clone the repository and run it:

```bat
git clone https://github.com/Ran-n/deizar.git
cd deizar
cargo run
```

**Test it**

```bash
bash scripts/ci.sh
```

**Build it**

```bat
cargo build --release -p deizar
```

The [development guide](docs/development.md) covers the layout, the tests, the place data and the release.

---

## Contributing

Contributions are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) explains how to report a problem, suggest a feature and send a
change. Contributors are recorded in [CONTRIBUTORS](CONTRIBUTORS), which is also the licence's revenue-share record.

---

## Technical details

| Document | What's in it |
|---|---|
| [docs/user-guide.md](docs/user-guide.md) | What each part of the app does, the settings, updates, troubleshooting |
| [docs/development.md](docs/development.md) | Building, tests, the place data, the logo, releases and the signing keys |
| [docs/design-decisions.md](docs/design-decisions.md) | Why the code is laid out as it is, and the updater's design |
| [docs/name.md](docs/name.md) | What the name means and how it was chosen |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to report, suggest and contribute |
| [CHANGELOG.md](CHANGELOG.md) | What changed in each version |
| [CONTRIBUTORS](CONTRIBUTORS) | Who owns the project and the revenue-share record |
| [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md) | The licences of the data, artwork and libraries Deizar uses |

**Built with** Rust, the [Slint](https://slint.dev) toolkit, [jiff](https://github.com/BurntSushi/jiff) for dates and time zones,
and [ureq](https://github.com/algesten/ureq) for the update check.

**Credits:** place names and coordinates from [GeoNames](https://www.geonames.org) (CC BY 4.0); country and city names from the
[Unicode CLDR](https://cldr.unicode.org) (Unicode licence v3); the time zone table from the
[IANA time zone database](https://www.iana.org/time-zones) (public domain); flags from
[flag-icons](https://github.com/lipis/flag-icons) (MIT); badges by
[shields.io](https://shields.io) with [Simple Icons](https://simpleicons.org) logos (CC0).

---

## License

[PayBack License (PBL) v2.0](LICENSE): free for personal and non-profit use; commercial use pays a revenue share.

---

<div align="center">

<a href="https://breren.com"><img src="assets/breren-logo.svg" width="56" alt="Breren's logo"></a>

Made by **[Breren](https://breren.com)**

</div>
