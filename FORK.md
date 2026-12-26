# What this fork adds

The settings are in *Settings → Bar* (what is on the bar, and where) and *Settings → Areas of the bar* (how each part looks and acts).

## The parts of the bar

| Name | What it holds |
|---|---|
| Folder shortcuts | Your folders of apps |
| Pinned apps | The Start button, pinned and open apps |
| Pills | Memory, processor, disks, network, AI limits, GitHub, screen time, wallpaper |
| Dynamic pill | Music, notifications, timers, what comes next |
| System tray shortcuts | Icons of programs in the background |
| System tray | Weather, network, sound, date and time |

Each has its own alignment (left, center, right), background (glass, shaded, colour, outline, none) and action under the pointer (highlight, zoom, rise). The pills share one look; open a pill to give it its own. Folders, pills, the Start button and the tray arrow can have another icon.

- **Arrange.** Drag the rows in *Settings → Bar*, or the parts on the bar itself.
- **Padding.** Blank space. Add as much as you like; right-click it to remove it.
- **Folders.** Press + in a folder to look for apps. *What is this folder for?* finds the apps that fit, and does so again when you install more. What you take out stays out. *Something else…* asks a model.
  A folder can also stand among the pinned apps: right-click it, choose *Put next to the Start button*, then drag it where you like.
- **Task Manager.** *Settings → General* installs [Argus](https://github.com/Ray-lea/Argus) with winget. Smooth then opens it in place of the Task Manager. Switch that off in the same place. Argus is not part of Smooth.
- **System tray shortcuts.** Click the arrow and pin the icons you want to keep in view. Each goes by the name of its program.
- **Weather in a corner.** *Settings → Areas of the bar → Weather → Show on the bar* takes it away from the clock and puts it at the far left. Drag it anywhere else you like.
- **Calendar.** Click the date and time.
- **Google Calendar** needs no sign-in: in the [settings of Google Calendar](https://calendar.google.com/calendar/u/0/r/settings), click your calendar, copy the *Secret address in iCal format*, and paste it in *Settings → Weather and accounts → Add a calendar*. Whoever has that address can read the calendar, so keep it to yourself.
- **Height** and **Full background** are in *Settings → Bar*. A lower bar first loses the space around the icons, and only then do the icons shrink.
- **Start** lists your apps with the folders Windows has, or as tiles. *Only useful apps* puts away Windows tools, helpers, and what you have not used for a month; one click on *Tools and rarely used* shows them. A right click on an app puts it away or brings it back. A model can sort too: it gets the names of your apps, and only when you press *Sort*. All of it is in *Settings → Start and search*.
- **Size on each screen** is in *Settings → General*, when you have more than one.
- **Alignment of a pill.** *Default* follows the Pills category; left, center or right is for that pill alone.
- **Spacing** sets how close the icons or pills of a category stand.
- **Any colour.** The last circle of every row of colours opens a colour wheel.
- **Right click on Start** offers Installed apps, Task Manager and more. Tick what you want in *Settings → Start and search*.
- **Settings** is a window with a button on the bar: drag it by its heading. Other windows can cover it, and it stays open until you close it.
- **Pop-ups** open above the bar, out of what you clicked, so the bar stays in sight.
- **Tray icons** on the bar can be dragged into another order. The open tray stays when you end an app from its menu; a click outside closes it.
- **Brightness.** The slider sets every screen. The clock at its end opens a slider for each screen and *By the time of day*: how bright by day and by night, and when each begins. A screen that takes no orders over its cable gets a dark layer instead, which screenshots leave out.
- **Edit a pill.** Right-click one to choose what it shows: the processor without its graph, or memory and disk with only a percentage. *Edit* leads to the rest of its settings.
- **Speakers and microphones.** The button at the end of the volume slider chooses which ones Windows uses. The arrow next to it opens the volume of each app.
- **GoXLR-Sonar bridge.** *Settings → Advanced* has a switch for it, off at first. While that bridge runs, the volume keys change nothing in Windows and the pill shows the bridge's overall volume. When it stops, the keys work as before.
- **The X on the music card** stops the sound and puts the card away until something plays again.

## Modes, themes and your own pills

- **Modes.** *Settings → Modes*. Each has its own bar, pinned apps and folders. Change it there, with a right click on the bar, or type "gaming mode" in Start. One of them can start with a game and end with it.
- **Themes.** *Settings → Appearance* saves the look as one file, opens such a file, or lets a model make one from your words. *Undo* brings the old look back. The file holds no apps, names or paths.
- **Your own pills.** *Settings → Your own pills*. A pill shows what an address answers or what a script writes first. For JSON, name the value with dots, such as `attributes.temperature`.
- **Let a model make a pill.** On the same page, write what it should show and press *Make it*. If it finds an address on the internet, Smooth calls it at once and tells the model when it fails, up to three tries. If it writes a script, you see all of it, and it runs only when you press *Try it* or *Save*.
- **Home Assistant.** Press *Add* next to it and end the address with the entity ID, such as `sensor.living_room`. Make a long-lived access token on your profile page there and paste it as the key. Windows keeps the key.
- **Local model.** A pill that shows which model is loaded in Unsloth, Ollama or LM Studio, how full the graphics card is, how fast the last answer came, and a button to stop it. *Settings → Bar* adds it.

## AI limits

- **Claude, Grok and Antigravity.** Switch one on in *Settings → AI limits*. Every 10 minutes Smooth starts its official program without a window and asks for the limits. That uses up nothing. The page has a button that installs the program with winget if it is missing, and one that signs in, once. The sign-in belongs to that program; Smooth never sees it.
- **Claude Desktop** has no way to ask it for limits, but it brings Claude Code along, and Smooth uses that copy. It may still have to be signed in once by itself. Limits come with a paid plan.
- **Codex** and **T3 Code** leave their numbers on this PC, and Smooth reads them there.

## AI models

*Settings → AI models* adds one in four steps: provider, test, name, save. It knows OpenAI and what works like it, Codex, Claude, OpenRouter, Ollama, LM Studio, Azure OpenAI, Groq, Together AI, Gemini and Unsloth.

- Windows keeps the key in its Credential Manager. It is not in the settings file and not in the log.
- Smooth asks a model only when you press a button that says so. For a folder it sends your words and the names of your apps. The answer panel says where a question goes.
- **Ask from the pill.** Click the dynamic pill and type: the field at the bottom is ready. *Settings → Dynamic pill* can put it away.
- **Conversations.** Each question opens the chat, with earlier ones on the left. *Settings → Areas of the bar → Pills → Chat with a model* puts a button for it on the bar. The last hundred stay in `chats.json` on this PC; *Settings → AI models* clears them or stops keeping them.
- **The chat in a window.** The button next to its X gives it a window of its own, with a button on the bar. Put it away with the same button or Escape; the X closes it. The pin keeps its button on the bar for good, so one click opens the chat.
- **The quiet pill** says what comes next: an event today, what is to do, or whom to ask. *Settings → Dynamic pill* can make it the date, a greeting or your own words.
- **Ask from Start.** Type a question and press Enter.
- **What you copied.** Right-click it: sum up, rewrite, translate. A picture or screenshot has *Ask about it*.
- **What you missed.** *Notifications* has *Sum them up*. Login codes are left out.
- **My day.** Type it in Start: weather, calendar and to-dos. This part needs no model. *Settings → Dynamic pill* can offer it each morning.
- **Plain words.** Type "mute, dark mode, 25-minute timer" in Start. Smooth knows these words without a model. A model may only suggest the same few things, and you confirm.
- Over plain `http://` it talks only to this PC and your own network.

## Updates

Copies built here look for new versions in this fork, not in the original.

`.github/workflows/follow.yml` runs each night and on every push to `main`:

1. It takes in the newest release of the original, `fursonek/smooth`.
2. If that release changes the same lines as we did, it is left out whole. Our own changes are still published, and the run ends red and names the files until somebody merges them.
3. It runs all tests, builds `smooth.exe`, pushes to `main` and publishes a release.
4. Smooth then offers the new version, as it always has.

*Settings → About* shows the day your copy was built and the version of the original it is built on. When the original has a newer one, the pill says so once and the page keeps showing it.

Version 0.5.0 of the original becomes 0.5.1001, 0.5.1002 and so on here, and 0.5.1 becomes 0.5.2001.

Two things of version 0.5.0 stay out, because this fork had its own first: its pinned tray icons with their page in quick settings, and its *Floating panels* switch. Panels always float here. The README of the original still describes both.

Changes to the original's own workflows are left out. `.github/upstream` holds the last commit taken in.

To settle a clash by hand, fetch the tag, run `git merge <tag>`, fix the files and push. The next run sees that merge.
