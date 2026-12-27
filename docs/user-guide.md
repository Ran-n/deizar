<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:17:01.031295
+ Revised: 	2026/12/27 13:52:06.269320
-->

# Deizar user guide

[README](../README.md) · **User guide** · [Development guide](development.md) · [Design decisions](design-decisions.md) · [Name](name.md)

What Deizar does and how each part behaves, as the app is now. Start with **Your first start**, then read **The board**
and **Converting a time**. Something not working? Go to **Troubleshooting**.

**Contents:** [Your first start](#your-first-start) · [The board](#the-board) · [Adding a clock](#adding-a-clock) ·
[Moving and removing clocks](#moving-and-removing-clocks) · [Converting a time](#converting-a-time) ·
[Settings](#settings) · [Updates](#updates) · [What is saved and sent](#what-is-saved-and-sent) ·
[Troubleshooting](#troubleshooting) · [Help](#help)

## Your first start

Deizar runs on Windows 10 (version 1809) or newer, 64-bit. The installer (`deizar-X.Y.Z-windows-x86_64-setup.exe`)
installs it for everyone on the computer, in `C:\Program Files\Deizar`, with a Start menu entry, and an optional
desktop shortcut (unchecked by default). Installing it, and each update, asks for administrator permission. Choosing
**Install for me only** in the installer's first question puts it in `%LOCALAPPDATA%\Programs\Deizar` instead, and then
neither asks. A copy already installed keeps the way it was installed. The portable file (`…-portable.exe`) runs from
wherever you put it and installs nothing.

The installer itself speaks English and Spanish only, because Inno Setup, the tool it is made with, has no Galician.
Deizar itself has all three languages.

The first time it opens, the board starts with your own place, then the United States, Brazil, the United Kingdom, India,
China, Japan and Australia. Your own place is your country, taken from Windows' region when its clocks agree with your
computer's right now, and from your computer's time zone otherwise. Remove any of them; once you have
started Deizar, an emptied board stays empty.

## The board

Each clock is a tile with:

- the country's **flag**, and the place's **name** under the hour;
- the **time** in the chosen format (24-hour `14:05` or 12-hour `2:05 PM`; Settings › Appearance);
- how far that place is from your computer's time: `+5:45`, `−3`, or `same time`; when its date is another day, it
  adds `yesterday` or `tomorrow` (`−3 · yesterday`);
- the **sky** over the place, shown as the tile's tint: day, dawn or dusk (twilight), or night. Day starts when the
  sun's upper edge shows on the horizon, and twilight lasts until the sun is 6° below it. Screen readers hear the same
  word (`daytime`, `dawn or dusk`, `night`).

A country's tile shows its capital's time zone. A city's tile shows that city with its country's flag. The same place
can't be on the board twice: adding it again changes nothing.

The tiles fill the window in as many columns as fit, each at least 172 px wide and 62 px tall, with 6 px between them.
The board scrolls when the tiles don't fit. The clock the converter reads from has a highlighted border. When the board is
empty, it says so and asks you to search for a country or a city.

## Adding a clock

Type into the **Country or city…** field above the board. A list of matches opens under it, up to eight rows at a
time, and scrolls for more.

- A **click** on a match, or **Enter** (for the first match), puts its clock on the board at the end.
- **Escape** clears the field.
- When nothing matches, the list says **No country or city by that name**.

The search ignores capitals, accents and punctuation, so `sao paulo` finds São Paulo. It also matches on any of the three
languages' names of a country: English, Spanish and Galician. Countries come first. Within countries and within cities,
an exact name beats a name that starts with what you typed, which beats a word inside a name; then bigger cities come
first.

## Moving and removing clocks

**Right-click** a tile for its menu:

- **Convert from this clock** opens the converter on that tile (see below);
- **Move to the start**, **Move left**, **Move right** and **Move to the end** change its place on the board;
- **Remove** takes it off the board.

Hovering over a tile shows a **×** at its top right, which also removes it. If the converter is open, a click on a tile
converts from that tile instead.

## Converting a time

Press **Convert a time** above the board to read a time on one clock and see it on all the others. It opens on the
first clock, at that clock's time now, and the other clocks show what that moment is in their places. The
**Convert a time** button is hidden while the converter is open.

- Change the time with **−1 day**, **−1 h**, **−15** (minutes), **+15**, **+1 h** and **+1 day**. Each step moves the
  whole time and keeps the clock it is read on.
- Type a time into the picked-time field. These all work: `9:30`, `09.30`, `930`, `21:05`, `9`, and on a 12-hour
  clock `9:30 pm`, `9:30PM` or `9:30 p. m.`. A time that doesn't read gets the note **Type a time like 9:30, 21:30 or
  9:30 pm.**
- **Back to now** closes the converter.
- The converter's clock, time and date are kept when you close and reopen Deizar.

Two times don't always exist, or happen twice, because clocks change at night:

- **The spring gap:** when the clocks jump forward past the time you picked in that place, the note says the time
  doesn't happen there that day, and shows the time it is there instead (`02:30` gives `03:30`).
- **The autumn fold:** when the clocks go back and a time happens twice, the note says so, and the clocks show the
  first occurrence.

## Settings

Open **Settings** with the gear button in the board's header. It has four cards.

**Appearance.** **Light** or **Dark**. The default follows Windows' own light or dark setting, and the choice is
remembered. Below it, the clock format: **24-hour clock (14:05)** or **12-hour clock (2:05 PM)**.

**Language.** The button shows the flag and the name of the language in use. Press it for the list, **English**,
**Español** and **Galego**, and press one to change to it at once; Escape or a press elsewhere closes the list. The language changes the app and the country names. The first start
follows Windows' language; after that, your choice is kept. **Back to the clocks** returns to the board.

**Updates.** See [Updates](#updates).

**About.** Shows the app's name, its version, the author (Ran#, with the e-mail address), **Made by Breren** (linking to
the company's site), the licence: **PayBack License (PBL) 2.0: free for people, not for profit**. **Read the licence**
opens the licence text, and under it the third-party licences, each readable in place. The links are: **Source code**,
**All versions** (the releases), **What's new** (the changelog), **Report a problem** and **Write to the author**. If
Windows can't open a link, the app shows the address to copy into a browser.

## Updates

Deizar checks GitHub and GitLab for a newer release **every time it opens**, two seconds after its window shows, and
**once an hour** while it stays open. After a check that failed, or that found a release still being published, it tries
again a quarter of an hour later. A new version appears as a strip across the top of the window:

- **Update and restart** downloads the new version, checks it, installs it and restarts Deizar. The check covers the
  checksum and the signature of the file before anything is replaced.
- **Skip this version** hides that version. **Stop skipping …** in Settings › Updates brings it back.
- **Check now** runs a check at once. While it runs, the button reads **Checking…**; **Cancel** stops a download.
- **Check for updates automatically** turns these checks off. The button **Check now** still works.

An installed copy updates through its installer, silently, and reopens Deizar afterwards. The portable copy replaces
itself. A copy built from source never checks for updates.

A copy installed for all users asks for administrator permission for each update, while Deizar is still open. After a
no, Deizar stays open at the version you have and says the update wasn't installed. Two things to know about such a copy:

- If Windows asked for the password of another account, Deizar doesn't open again by itself after the update. Open it
  from the Start menu.
- If Deizar is open in another person's session on the same computer, the update and the uninstaller wait or stop
  without changing anything. Close it there first.

If you installed Deizar for yourself while an older copy is still installed for all users, the strip offers
**Remove the old copy**, which runs that copy's uninstaller (Windows asks for administrator rights). × hides the offer
until Deizar next starts.

## What is saved and sent

- **Saved, on this computer only:** your clocks and their order, the converter, the look, the clock format, the language,
  the window's place and size, and the update settings, in `%APPDATA%\Breren\deizar\settings.toml`. Uninstalling Deizar
  leaves this file. Every change is saved at once.
- **The log:** `%LOCALAPPDATA%\Breren\deizar\logs\deizar.log`. The previous log is kept as `deizar.log.1`. It can contain
  file paths, which include your Windows user name, so look through it before you share it. It is the first thing to
  attach to a problem report.
- **Sent over the network:** only the update check, a request to GitHub and to GitLab for the latest release, and the
  download of an update. Those requests carry no account and no personal data. Turn the check off in Settings ›
  Updates; the place names, time zones and flags are built into the app and are never fetched.

## Troubleshooting

| What you see | What to do |
|---|---|
| **Deizar couldn't open its window:** with a reason, in a message box | The reason is the system's. Check that Windows is 10 (1809) or newer, 64-bit, then start Deizar again. If it keeps failing, report it with the log. |
| **The settings file … couldn't be read, so Deizar started with its defaults** | The damaged file is kept as `settings.toml.bad` next to it, when the settings are next saved. Your clocks start again from the first-start board. |
| **The settings file … is from a newer Deizar** | The file was written by a newer version. Install that version again, or update Deizar; this copy starts with its defaults and doesn't overwrite the newer file. |
| **The settings couldn't be saved: …** | The folder isn't writable or the disk is full. The reason is named; fix it and make the change again. |
| **Your own country is wrong on the first start** | Remove that clock and search for your country. The first start chooses from Windows' region and your computer's time zone, and it doesn't change again on its own. |
| **No country or city by that name** | Try another language's name (Spanish or Galician for a country), or type less. Accents and capitals don't matter. |
| **`02:30` doesn't happen in … that day** | The clocks jump forward there at that time. The note gives the time it is there instead. |
| **Update check failed, or no update appears** | The check is made again a quarter of an hour after a failure. Press **Check now** later. Check the log for the forge's reason. |
| **Two copies of Deizar are open** | Deizar doesn't stop a second copy. Both save to the same settings file, so close one. |

**To report a problem,** see [Help](#help) and include the log file.

## Help

Report a problem or ask a question on the project's issue page: GitHub (`https://github.com/Ran-n/deizar/issues`) or GitLab
(`https://gitlab.com/Ran-n/deizar/-/issues`). The
[contributing guide](../CONTRIBUTING.md#reporting-bugs) says what to include. You can also write to the author at the
address in Settings › About.
