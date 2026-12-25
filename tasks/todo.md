# Bar features for this fork

- [x] A/C. Islands held in the right corner: clock and the middle pill, each with a setting
- [x] B. Start opens above the Start button (setting; click and Windows key)
- [x] D. Full background behind the bar (setting)
- [x] E. App folders on the bar
- [x] F. Notification-area icons on the bar, pinned one by one
- [x] G. Calendar in its own pop-up over the date and time, out of the home panel
- [x] H. Updates come from this fork; a workflow takes in releases of the original when they do not clash and pass the tests
- [x] I. Read through for malicious code
- [x] Polish texts, notes in FORK.md
- [x] fmt, clippy for Windows, tests
- [ ] Try it on a real Windows 11 PC
- [ ] First run of the workflow on GitHub

## Review

- Core tests pass. The Windows tests ran under Wine: shell 23 of 23, platform 26 of 27. The one that
  fails needs the SQLite of Windows, which Wine lacks.
- Still pictures of the new panels and of the bar were drawn under Wine and looked at.
- Not seen running: glass, movement, clicks, the full background, Start above its button.
- `.github/follow.sh` was tried on a made-up fork: a clean release, a clash, a merge by hand, changed workflows.

# Round 2: every part of the bar can be set

Names: Folder shortcuts, Pinned apps, Pills, Dynamic pill, System tray shortcuts, System tray.

- [x] Pop-ups grow out of the button that opened them, as the dynamic pill does
- [x] Tray arrow left of the icons, icons closer to the weather
- [x] A. Alignment: left, center, right, for each area and each pill
- [x] B. Background: glass, shaded, colour, outline, none
- [x] C. Icon: folders, pills, Start button, tray arrow
- [x] D. Add apps from inside a folder; folders that fill themselves by purpose, or by asking a model
- [x] E. Under the pointer: highlight, zoom, rise, in any mix, and the colour of the highlight
- [x] Arrange: drag rows between left, center and right
- [x] Padding, as many as wanted
- [x] AI models: provider, test, name, save; Unsloth on the list; keys in the Credential Manager
- [x] Polish texts, FORK.md
- [ ] fmt, clippy, tests, build on GitHub
- [ ] Try it on a real Windows 11 PC

Not done on purpose: no icon choice for the dynamic pill, the system tray and the wallpaper pill. Their icons show
what is going on, so a fixed one would hide it.
