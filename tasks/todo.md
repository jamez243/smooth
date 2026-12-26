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
- [x] fmt, clippy, tests, build on GitHub
- [ ] Try it on a real Windows 11 PC

Not done on purpose: no icon choice for the dynamic pill, the system tray and the wallpaper pill. Their icons show
what is going on, so a fixed one would hide it.

# Round 3: ten ideas and the height of the bar

Rules for all of it: a model hears nothing until you click or press Enter; the panel says where the text goes
(this house or outside); one panel shows every answer, so there is one way in and one way out.

- [x] **Height of the bar.** `bar.height` (28 to 72, 40 as before), a slider in Settings, Bar. Everything on the bar grows with it; panels stay as they are.
- [x] **A size for each screen** (`general.screens`), in Settings, General, when there is more than one.
- [x] **Every pop-up opens above the bar**, out of what it belongs to, so the bar and its clock stay in sight.
- [x] **One category open at a time** in Settings, Areas of the bar: opening one closes the others.
- [x] **Settings in a window of its own**: drag it by its heading, other windows go before it, it closes only when asked to.
- [x] **Settings stay where they were scrolled to** when something is changed.
- [x] **Any colour**: the last swatch of every row opens a colour wheel.
- [x] **Alignment of each pill**: Default (where the Pills category is), left, center, right.
- [x] **Spacing** within Pinned apps, Folder shortcuts, System tray shortcuts, and between pills.
- [x] **AI limits tell the truth about Claude**; Antigravity through its own command; Grok has only a web page.
- [x] "Home panel" is called Dynamic pill, and its focus timer says what it is.
- [x] **Right click on Start**: Installed apps is back, with a checklist of what else it offers in Settings, Start and search.
- [x] **Add folder** on a right click on the bar.
- [x] **A folder can stand among the pinned apps**, right after Start or anywhere between them; drag it there.
- [x] **Argus** looked through: a whole program of its own (AGPL-3.0, its own window toolkit), so it is not copied in. Smooth opens it as the Task Manager once installed.
- [x] **Google Calendar** by signing in to Google, with a client ID of one's own.
- [x] **Tray icons can be dragged on the bar** into another order, which stays.
- [x] **The open tray stays open** when an app is ended from its menu.
- [x] **An X on the music card** stops the sound and puts the card away.
- [x] **The answer panel** (`What::Ask`): question, answer, follow-up, copy, and where it was sent. Ideas 1, 2, 3, 6 and 7 use it.
- [x] 1. Ask from Start.
- [x] 2. Clipboard: sum up, rewrite, translate.
- [x] 3. Sum up missed notifications.
- [x] 4. Plain-word commands. Known words work without a model; a model may only pick from the same fixed list, and you confirm.
- [x] 5. Pill for the local model: name, speed, graphics memory, stop.
- [x] 6. Ask about a screenshot.
- [x] 7. Morning brief, with an offer in the pill if you switch that on.
- [x] 8. Modes: each with its own bar and pinned apps; by hand or when a game starts.
- [x] 9. Themes: save, open, or describe one. A theme file holds looks only: no keys, no apps, no paths, nothing that runs.
- [x] 10. Your own pill: a web address or a script. Asked only while the bar can be seen; keys go to the Windows vault.
- [x] Polish texts, tests, pictures, FORK.md
- [x] fmt, clippy, tests, build on GitHub, new download link

## Review of round 3

- All ten ideas and the requests that came in between are built.
- One panel holds every talk with a model, one form each makes a pill or a mode, and one parser reads every theme, whether from a file or from a model.
- Checked: 140 core tests, 36 shell tests under Wine, clippy, still pictures of the new screens, and two calls to small fake servers.
- Not checked on a real Windows 11 PC: dragging, the tray staying open, changing modes when a game starts, the file dialogs, the counter for graphics memory. No real model, Home Assistant or Google account was asked.
- Unsloth: whether its key is accepted for stopping a model is not documented clearly.

# Round 4: what the first days showed

- [x] **"Make it" did nothing.** Every end of it must be seen, next to the button: nothing typed, working, failed, done. One odd line from a model may not spoil the rest.
- [x] **Limits without a terminal.** Claude, Grok and Antigravity are asked in the background through their own programs, also the copy that Claude Desktop brings along. A button signs in.
- [x] **Google sign-in**: the file that Google gives is enough; each step has its link; each failure says why.
- [x] **Height** takes from the padding first and only then from the icons.
- [x] **Settings on the taskbar** and in Alt + Tab while open.
- [x] **Start**: a list with folders as in Windows, and "Only useful ones" by rules or by a model; hide and show by hand.
- [x] **What is under an open heading stands further in.**
- [x] **Argus** looked at closely: code, build, the finished program.
- [x] **Argus is installed by a button**, with winget, instead of a link.
- [x] fmt, clippy, tests; the build on GitHub gives the new download link

## Review

- One way to ask a program in the background serves all three AI services (`jobs::Service`). Claude's report was tried with the real program here, without a plan; the answers with limits are tested with samples from its published types, Grok's from its source, Antigravity's from its docs.
- winget and the sign-ins run in a window of their own: they may ask something, and Windows only shows its question for permission in front of a window.
- Not seen on real Windows: winget, the three sign-ins, the file dialog, the Settings button being clicked, minimised and closed.

# Round 5: a chat, and pills on request

- [x] **Quick settings without "In the background"**, as long as the bar has the arrow with the same icons.
- [x] **Weather by itself**, at the far left, so the tray icons move up to the network and the clock.
- [x] **Taller panels**: AI limits and sound use the whole height above the bar.
- [x] **Ask field in the pill's panel**, with the name of the model, ready to type in.
- [x] **Chat view**: earlier conversations on the left, the talk on the right, kept on this PC; a pill that opens it.
- [x] **A model makes a pill** from a few words; addresses are tried at once, scripts only after the user has read them.
- [x] fmt, clippy, tests; the build on GitHub gives the new download link

## Review

- The answer panel became the chat, so there is one place for every talk. A late answer goes to the conversation it belongs to.
- Text from the internet may lead the model to another address, never to a script.
- Tried with a stand-in for a model that first gave nonsense, then a dead address, then a script. No real model was asked.
- Not seen on real Windows: typing right after the click, the wheel over the list, a script from a model running.

# Round 6: every screen, a chat of its own, and our own updates

- [x] **The brightness slider moves every screen**, also those that take no orders over their cable; each can be set alone.
- [x] **Brightness by the time of day**, from a button at the end of the slider.
- [x] **Microphones** from a button at the end of the volume slider.
- [x] **No gap** between the tray icons and the network.
- [x] **Google Calendar the short way only**; what the sign-in left behind goes.
- [x] **Tray icons go by the name of their program.**
- [x] **The chat in a window of its own**, which can be put away.
- [x] **Something useful in the quiet pill** instead of the greeting, with a choice.
- [x] fmt, clippy, tests, pictures; the build on GitHub is green
- [x] **Published**: the fork makes its own releases, and the app updates from them.

## Review

- The slider only ever set the screen it was on, and gave up on a screen that did not answer over its cable. Now it sets all, asks up to three times, and darkens the rest with a layer.
- Settings and the chat share one kind of window, so what holds for one holds for the other.
- A program's name comes from Start if one app there points at it, else from what its file says of itself.
- The Google sign-in is gone from the code, and at the next start its keys go from this PC.
- Not seen on real Windows: the dark layer, screens over their cable, the chat window among others, the change of microphone.

# Round 7: version 0.5.0 of the original

- [x] **Merged by hand**, with ours kept wherever both do the same thing.
- [x] Taken: buttons for the player in the window preview, volume of each app, apps by screen, size of app icons, middle click closes, activity of the disk, the accent of Windows, and all that did not clash.
- [x] Left out: *Floating panels* (ours always float) and the pinned tray icons with their page (ours pin by program name).
- [x] **Speakers at the end of the volume slider**, with the microphones below them.
- [x] **The chat can be pinned** to the bar.
- [x] **Task Manager and Restart Explorer** first in the menu of the bar.
- [x] **Edit a pill by right-clicking it**: each part can go, as the graph of the processor.
- [x] **A notification stays within the height of the bar.**
- [x] Releases count on from 0.5.0 as 0.5.1001.
- [x] fmt, clippy, tests, pictures
- [x] The build on GitHub is green, and the release is out

## Review

- The old numbering would have made 0.5.1 out of 0.5.0, which the next version of the original may well be called.
- The notes of a release name our own changes only; those of the original come with its own notes.
- Not seen on real Windows: the buttons of the player, the volume of each app, tray menus on the bar, apps by screen on two screens.

# Round 8: news of the original

- [x] Ask GitHub for the original's newest release along with our own, and say once in the pill when it is newer than what we are built on.
- [x] *Settings → About*: that news with a link to it, the version we are built on, and the day this copy was built.
- [x] Tests, clippy, fmt, pictures
- [x] Pull request, green CI, merge, look at the release

# Round 9: the volume keys and the GoXLR-Sonar bridge

- [x] Read the bridge's volume from its shared memory, with tests: good, wrong magic, wrong version, stale, over 1000.
- [x] *Settings → Advanced*: the switch, off unless asked for, and what it needs.
- [x] While the bridge runs, the keys and the wheel over the bar change nothing in Windows; the pill reads the bridge every 16 ms.
- [x] Without the bridge, or with the switch off, everything as before.
- [x] Pull request, green CI, merge
- [ ] The real roller, on the real computer, with the bridge running and stopped

# Round 10

- [x] The volume mixer shows every app: the panel grows upwards instead of scrolling, up to the height of the screen.
