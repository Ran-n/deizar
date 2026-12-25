<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:39:58.041655
+ Revised: 	2026/12/25 03:45:43.280289
-->

# TODO

The planned work. Each item is self-contained: reading it alone is enough to
implement it fully, without asking anything. Work top to bottom unless an item
says otherwise. Ideas not planned yet live in `BACKLOG.md`.

| To do | Backlog |
|:-----:|:-------:|
| **4** | **0** |

Next item number: 5

## Index

- [1. Measure the test coverage and set the gates](#1-measure-the-test-coverage-and-set-the-gates)
- [2. Run the real-mouse tests](#2-run-the-real-mouse-tests)
- [3. Try an update of an all-users install](#3-try-an-update-of-an-all-users-install)
- [4. Close only Deizar when installing](#4-close-only-deizar-when-installing)

## Adding an item

- Write for someone who has never seen the conversation: what happens today,
  what should happen instead, and why each non-obvious decision was made.
- Be concrete: real file paths, names, sizes, colours, keys. No open "maybe";
  if the implementer must choose, say how to choose and how to check.
- Use the template below. Implementation is a numbered list of steps in the
  order to do them; Done when is a checklist.
- Number it with "Next item number" above, then increase that number.
- File order is priority: the first item is the next one to do.
- Numbers ascend in file order. Deleting leaves a gap; when adding at the top
  or moving an item breaks the order, renumber every item in file order (from
  the lowest number in use) and update every reference to them.
- Keep the Index in file order: one `- [<n>. title](#anchor)` line per item;
  update it whenever an item is added, retitled, moved or deleted.
- Keep the count table above the Index equal to the items here and in
  `BACKLOG.md`, in both files; update it whenever an item is added, deleted,
  promoted or parked.
- Screenshots go in `docs/todo/<n>-<slug>.png`, linked from the item.
- Split anything bigger than one sitting into items that ship alone.

## Implementing an item

1. Read the whole item and every file it names; check `git status` first.
2. If the code has drifted from the item, adapt and note it; if the item
   contradicts a newer decision, ask before building.
3. Do the Implementation steps in order.
4. Write the listed tests, plus any others the change needs.
5. Lint, format, update file headers and run the full test suite until clean.
6. For visible changes, run the app and check it in the states the item names.
7. Update the listed docs; write the changelog line when committing.
8. Tick every Done when line, with evidence.
9. Delete the item, its Index line and its screenshots; add follow-up work as
   new items (here if it's planned, in `BACKLOG.md` if not).

## Template

```markdown
## <n>. <short imperative title>

**Why:** what happens today and what is wrong with it.
**Goal:** the result, as the user will see it.

### Behaviour
- One bullet per case, edge cases included.

### Out of scope
- What this item deliberately doesn't change.

### Implementation
1. `<path>`: what changes and why.

### Tests
- `<test file>`: each case and what it proves.

### Docs
- `<doc file>`: what to change. Changelog: "<line>".

### Done when
- [ ] Checkable result.
```

---

## 1. Measure the test coverage and set the gates

**Why:** `MinLines` and `MinBranches` in `scripts/coverage.ps1` are 0, so the coverage step of
`scripts/release-check.ps1` can't fail. 0.1.0 was released without a measurement.
**Goal:** a drop in coverage stops a release.

### Out of scope
- Writing tests to raise the figure.

### Implementation
1. Run `.\scripts\coverage.ps1`, then `.\scripts\coverage.ps1 -Branches` (needs the nightly toolchain:
   `rustup toolchain install nightly --component llvm-tools-preview`).
2. `scripts/coverage.ps1`: set `MinLines` and `MinBranches` to the figures reported, rounded down, and correct the
   comment that says Deizar has never been measured.

### Tests
- Both commands pass with the new gates, and fail with a gate one point above the figure.

### Docs
- `docs/development.md`, "Coverage": replace the sentences saying the gates are still 0.

### Done when
- [ ] Neither gate is 0 and both commands pass.

## 2. Run the real-mouse tests

**Why:** the `desktop_real` tests take over the mouse, so no other run includes them, and they were not run for 0.1.0.
**Goal:** real clicks and dragging the title bar are known to work.

### Implementation
1. With nobody using the computer, run
   `cargo test -p deizar --test desktop_real -- --ignored --test-threads=1`.
2. Fix the cause of any failure.

### Tests
- `crates/app/deizar/tests/desktop_real/main.rs`: the existing tests.

### Docs
- None, unless a fix changes behaviour.

### Done when
- [ ] Every `desktop_real` test passes.

## 3. Try an update of an all-users install

**Why:** a copy installed for all users updates through an administrator prompt. That path has not been tried with a
real prompt, which automated tests can't answer. On GitHub runners, which grant or refuse the rights without
asking, both cases behaved as described below.
**Goal:** an all-users copy is known to update itself with one prompt.

### Behaviour
- The prompt comes while Deizar is open. Accepting it closes Deizar, installs the new version and reopens it.
- Refusing it leaves the old version open, which says the update wasn't installed.

### Implementation
1. 0.1.0 replaces only the program of an all-users copy, so start from the release after it: once a newer one exists,
   install that release with its installer, for all users (its default).
2. Update from inside Deizar: refuse the prompt the first time, accept it the second.
3. Fix the cause of anything that goes wrong, then uninstall.

### Tests
- By hand, as above; a fix gets a test in the crate it changes.

### Docs
- `docs/user-guide.md`, only if what the user sees differs from it.

### Done when
- [ ] Both cases behave as described, and `deizar --version` prints the new version.

## 4. Close only Deizar when installing

**Why:** `CloseApplications=force` in `packaging/windows/deizar.iss` has Setup close, by force, every program that has
`deizar.exe` open at that moment, such as an antivirus or a backup reading it. In BurnWarden's release build it closed
GitHub's own agent, which lost the runner and its log.
**Goal:** Setup closes Deizar's own running copies and nothing else.

### Behaviour
- A silent install or update over a running copy closes that copy and goes on, as today.
- With its window shown, Setup asks before it closes the copy; after a Cancel nothing has changed.
- Another program reading `deizar.exe` keeps running.
- A copy in another person's session still stops Setup with the message it has today.

### Out of scope
- The uninstaller, which asks the user to quit Deizar, and the waiting of the app's own update (`/WAITQUIT`).

### Implementation
1. `packaging/windows/deizar.iss`: set `CloseApplications=no` and close the copies in `PrepareToInstall`, as
   `CloseOwnCopies` does in BurnWarden 0.8.1's `packaging/windows/burnwarden.iss`: it lists the processes that run from
   the install folder in this session and names only those to Restart Manager, never the files.
2. Add the two new messages in English and Spanish, the languages Setup has.

### Tests
- `packaging/windows/test-installer.ps1`: reinstall while another program holds `deizar.exe` open for reading, and
  check that it still runs afterwards. It runs on GitHub's runners, never on a computer in use.

### Docs
- `docs/design-decisions.md` and `docs/development.md`, where they say how Setup closes a running copy.

### Done when
- [ ] The installer test passes on windows-2022 and windows-2025, the new case included.
