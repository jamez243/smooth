# What this fork adds

Everything is off until you turn it on in *Settings → Bar*, except the calendar, which has moved.

- **Right corner.** Keep the clock, the pill, the background icons or the folders in the right corner. The rest stays in the middle.
- **Start above its button** instead of out of the pill.
- **Full background.** One strip of glass behind the whole bar.
- **Folders.** Make one in *Settings → Bar*, or right-click an app and choose *Add to a folder…*. Right-click a folder to delete it. Type in its name to change it.
- **Background icons.** Pin the ones you want on the bar; the arrow shows all of them. They come once Smooth replaces the taskbar.
- **Calendar.** Click the date and time. It is no longer in the pill's panel.

## Updates

Copies built here look for new versions in this fork, not in the original.

`.github/workflows/follow.yml` runs each night and on every push to `main`:

1. It takes in the newest release of the original, `fursonek/smooth`.
2. If that release changes the same lines as we did, the run stops and names the files. Nothing is changed or published.
3. Otherwise it runs all tests, builds `smooth.exe`, pushes to `main` and publishes a release.
4. Smooth then offers the new version, as it always has.

Version 0.4.1 of the original becomes 0.4.1001, 0.4.1002 and so on here.

Changes to the original's own workflows are left out. `.github/upstream` holds the last commit taken in.

To settle a clash by hand, fetch the tag, run `git merge <tag>`, fix the files and push. The next run sees that merge.
