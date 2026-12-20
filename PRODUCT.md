# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Everyday computer users on macOS or Linux who need to show someone what is on their screen: a bug, a chart, a setting, a receipt. They capture, point at the part that matters, and paste it into a chat, a ticket or a document. No technical background assumed.

## Product Purpose

Snapit is a tray app: press one key, the screen freezes, drag to select, mark it up, then copy it (Ctrl/⌘+C) or save a PNG (Ctrl/⌘+S). Success is a marked-up screenshot pasted somewhere in a few seconds, without opening an editor.

## Positioning

- Small on purpose: capture, annotate, copy, save. No upload, no account, no cloud, no extra features.
- Free and open source under the MIT licence; the code is on GitHub.
- (Inferred from the code, not ranked by the user) one app with the same keys on macOS and Linux; the screen freezes before you select, so menus and tooltips stay put; images at the screen's native resolution.

## Operating Context

Runs in the menu bar or tray and starts at login. Capture key: ⌘⇧2 on macOS, PrintScreen on Linux, changeable from the tray. On Wayland the user binds `snapit --capture` (and `snapit --capture-screen`) in the desktop's keyboard settings. Results go to the clipboard or a PNG in Pictures.

## Capabilities and Constraints

- Tools: pen, line, arrow, rectangle, highlighter, text; 8 colours plus a custom one; undo.
- Keys in the overlay: Ctrl/⌘+A whole screen, Ctrl/⌘+C copy, Ctrl/⌘+S save, Ctrl/⌘+Z undo, Esc cancel.
- Quick snapshot: `snapit --capture-screen` or tray → Copy screen copies the main screen and saves `Snapit_<date>_<time>.png` to Pictures; a desktop notification confirms copies.
- Multi-monitor: every screen freezes; selection on any one.
- Packages: universal .dmg (macOS 13+, not notarised yet), .deb and .AppImage. No Windows version.
- Currently a beta (1.0.1-beta).
- The landing page is static HTML in `web/`, built into `_site/` by `npm run site:build` (which replaces `__REPO_URL__`), docs under `./docs/`.

## Brand Commitments

- Name: Snapit. English only.
- Personal project by ngtrthvu; no other names or companies anywhere.
- Binding visual constraint from the user: minimal, neutral colours (white, grey, black).

## Evidence on Hand

- Demo recording of the real overlay: `web/images/demo.webm`, poster `web/images/demo-poster.webp`.
- Step frames from the same recording: `web/images/frozen.webp` (frozen screen), `web/images/demo-poster.webp` (selected and annotated), `web/images/result.webp` (exported PNG).
- Hotkey window: `web/images/hotkey.webp`. Favicon `web/favicon.svg`, share image `web/share.jpg`.
- No testimonials, user counts, reviews, press or benchmarks exist: do not invent any.

## Product Principles

1. One key to start, one key to finish.
2. Show the real thing: the actual overlay, never a mock.
3. Nothing leaves the machine unless the user pastes it.
4. Say only what the app does today.
