<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:16:51.347958
+ Revised: 	2026/12/27 14:23:59.754408
-->

# Changelog

All notable changes to Deizar are listed here, newest first. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Each release's section is also the notes of its release page.

## [Unreleased]

## [0.3.0] - 2026-12-27

### Changed

- Changed the check for updates to run every time Deizar opens, two seconds after its window shows, and every hour while it stays open; it was once a day, so a new version could go unsaid for a day
- Changed the wait after a failed check from an hour to a quarter of an hour, also after finding a release whose files are still being published
- Changed the language choice in Settings to one button with the flag and name of the language in use, which opens a list of the languages
- Changed the flags of English and Galician to the standard drawings
- Changed the buttons that open the languages and the licence to tell a screen reader whether what they open is showing
- Changed the dependency check to ignore the advisory RUSTSEC-2026-0724, about a Linux library that is never part of Deizar

### Fixed

- Fixed an update waiting behind an error box of Windows' when administrator permission is refused by a rule of the computer: Deizar now says so itself

## [0.2.0] - 2026-12-25

### Added

- Added the download button, a badge per forge, the main screenshot and a closer look at the search and the converter to the README

### Changed

- Changed the checks to run on the PC before each push; GitHub runs them only for pull requests and by hand
- Changed the installer to propose installing for all users, which needs administrator permission; installing only for one user is still offered. A copy already installed keeps the way it was installed when it updates

### Removed

- Removed Codeberg as a place for the code, releases and issues: they are on GitHub and GitLab. What was already there stays, but is no longer updated

### Fixed

- Fixed the test of a crashed release source failing on a busy computer
- Fixed an all-users copy replacing only its program when it updates: it now runs the installer, as a copy for one user does, so the shortcuts and the uninstaller are renewed too
- Fixed Deizar closing before the administrator prompt of an update: it now asks while it is open, and after a no it stays open and says the update wasn't installed
- Fixed an update or an uninstall going ahead while an all-users copy was open in another person's session: both now stop and say so
- Fixed an all-users update opening Deizar as the administrator whose password was given, instead of the person using the computer: it now stays closed in that case
- Fixed an update's failed installer sometimes being reported only at the second start after it
- Fixed the time converter's buttons, **Back to now** included, running past the edge of a window narrower than about 850 px: they now take three rows there
- Fixed the converter's date being cut when the place has a long name
- Fixed the two release keys being listed the wrong way round: the README and the app called the signing key the backup key; both were accepted, so downloads and updates of 0.1.0 are not affected

### Security

- Fixed the administrator step of an update keeping its files in the user's own download and temporary folders, where another program of that user could redirect them and so gain administrator rights. Those files now stay in Deizar's program folder, and the step installs exactly the bytes whose signature it checked. Copies installed for one user were not affected

## [0.1.0] - 2026-12-23

### Added

- Added the board of clocks: one tile per place, with its flag, its time in a 24-hour or 12-hour format, its name, and how far it is from the computer's time
- Added the day, dawn or dusk, and night tint of each tile, from the sun's height over the place
- Added a first start that puts the computer's own country first, then the United States, Brazil, the United Kingdom, India, China, Japan and Australia
- Added search for countries and cities in English, Spanish and Galician, ignoring capitals, accents and punctuation
- Added moving, removing and converting from a clock through its right-click menu, and removing it with a × on hover
- Added the time converter, with steps of 15 minutes, 1 hour and 1 day, typed times, and notes for a time that doesn't exist or happens twice in a place
- Added Light and Dark looks, which follow Windows' setting by default
- Added a choice of 24-hour or 12-hour clocks
- Added English, Español and Galego, which follow Windows' language on the first start
- Added a daily check for a new version on GitHub and GitLab, with a setting to turn it off
- Added in-app updates: the download is checked against its BLAKE3 checksum and its minisign signature before it is installed, then Deizar restarts into the new version; an installed copy updates through its installer, and a copy installed for all users asks once for administrator rights
- Added an offer to remove an older copy installed for all users when Deizar is installed for the current user
- Added the About section, with the version, the author, the company, the licence, the third-party licences and the project's links
- Added a per-user installer with a Start menu entry, an optional desktop shortcut and an uninstaller, which keeps the settings
- Added a portable program, one file that installs nothing
- Added saving of the board, the converter, the look, the clock format, the language, the window's place and size, and the update settings in `settings.toml`
- Added a log file in `%LOCALAPPDATA%\Breren\deizar\logs`
