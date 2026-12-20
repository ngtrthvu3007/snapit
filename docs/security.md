---
description: "How Snapit keeps your screen and computer safe, the December 2026 security review, known limits, and how to report a problem."
---

# Security

How Snapit keeps your screen and your computer safe, what we checked in December 2026, what we fixed and what's still open. You can check all of it in the [source code](https://github.com/ngtrthvu3007/snapit).

## How Snapit is built to be safe

- **No internet.** Snapit can't go online at all. No account, no update checks, no tracking. Its windows only load Snapit's own files.
- **Your screen stays in memory.** A capture is only kept in memory until you copy, save or cancel. Nothing is saved unless you save it or use **Copy screen**.
- **Only the access it needs.** Each Snapit window can do just its own job. Snapit never runs other programs.
- **Never replaces your files.** Saving never overwrites a file without asking you.
- **Downloads you can check.** Every release is built by GitHub from the public code, and comes with a `SHA256SUMS` file to check it.

## Review, December 2026

| What we found                                                                                                                       | How bad    | What we did                                                                                                   |
| ----------------------------------------------------------------------------------------------------------------------------------- | ---------- | ------------------------------------------------------------------------------------------------------------- |
| While building a release, a key that can change the project was left where other code could read it.                                | Medium     | Fixed. The key isn't kept anymore.                                                                            |
| On a Mac, another program could ask Snapit to take a picture of your whole screen, without macOS asking you.                         | Medium-low | Fixed. On a Mac, Snapit ignores those requests. Use **Copy screen** from the menu bar instead.                |
| Downloads had no way to check them, so you couldn't tell if a file was broken or swapped.                                            | Low        | Fixed. Each release has `SHA256SUMS`. See [Check the download](./install.md#check-the-download-optional).     |
| Snapit's internal picture address would answer any page, not just Snapit's own.                                                     | Low        | Fixed. Only Snapit's own pages can read it now. No outside page could reach it before either.                 |
| On a Mac shared by several people, another user can stop Snapit from starting. They can't see anything.                              | Low        | Still open, it comes from a part Snapit uses. If Snapit won't start on a shared Mac, restart the Mac.         |
| A warning about `glib`, a Linux part that Snapit's toolkit uses. Snapit doesn't use the affected bit.                                | Very low   | Still open, until the toolkit updates it.                                                                     |

Our package check finds no known problems, and Dependabot suggests updates every week.

## Things to know

- **Apple hasn't checked the Mac app yet.** That's why macOS asks you to click Open Anyway. Only download from the [Releases page](https://github.com/ngtrthvu3007/snapit/releases), and check `SHA256SUMS`.
- **Your clipboard is shared.** A copied picture stays on your clipboard until you copy something else. If you use a clipboard history app, it's kept there too.
- **Copy screen saves a file.** Those pictures go to your Pictures folder. Delete them when you don't need them.
- **On Linux ([Wayland](./install.md#setting-the-capture-key-on-wayland)), any program can run `snapit --capture-screen`.** Linux already lets normal apps take screenshots, so this gives them nothing new.

Every file and permission is listed in [What Snapit does on your computer](./your-computer.md).

## Reporting a problem

- **A security problem:** please tell us privately through [GitHub security advisories](https://github.com/ngtrthvu3007/snapit/security/advisories/new), not in a public issue. You'll hear back within a week.
- **Any other bug:** [open an issue](https://github.com/ngtrthvu3007/snapit/issues/new/choose). Every report helps, even a small one.
