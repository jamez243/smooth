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
