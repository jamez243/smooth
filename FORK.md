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
- **Task Manager.** With [Argus](https://github.com/Ray-lea/Argus) installed, Smooth opens it in place of the Task Manager. Switch that off in *Settings → General*. Argus is not part of Smooth.
- **System tray shortcuts.** Click the arrow and pin the icons you want to keep in view.
- **Calendar.** Click the date and time.
- **Google Calendar.** *Settings → Weather and accounts* signs you in. Google asks for a client ID of your own:
  1. In the [Google Cloud console](https://console.cloud.google.com/apis/library/calendar-json.googleapis.com), make a project and switch on the Google Calendar API.
  2. Fill in the consent screen for *External* users and publish the app. While it is in testing, Google ends the sign-in after 7 days.
  3. Make an OAuth client of the type *Desktop app* and copy its ID and secret into Smooth.
  4. Press *Sign in with Google*. Google warns that it has not checked the app: it is yours, so go on.

  Smooth asks only to read. Windows keeps the secret and the sign-in in its Credential Manager.
- **Height** and **Full background** are in *Settings → Bar*.
- **Size on each screen** is in *Settings → General*, when you have more than one.
- **Alignment of a pill.** *Default* follows the Pills category; left, center or right is for that pill alone.
- **Spacing** sets how close the icons or pills of a category stand.
- **Any colour.** The last circle of every row of colours opens a colour wheel.
- **Right click on Start** offers Installed apps, Task Manager and more. Tick what you want in *Settings → Start and search*.
- **Settings** is a window: drag it by its heading. Other windows can cover it, and it stays open until you close it.
- **Pop-ups** open above the bar, out of what you clicked, so the bar stays in sight.
- **Tray icons** on the bar can be dragged into another order. The open tray stays when you end an app from its menu; a click outside closes it.
- **The X on the music card** stops the sound and puts the card away until something plays again.

## Modes, themes and your own pills

- **Modes.** *Settings → Modes*. Each has its own bar, pinned apps and folders. Change it there, with a right click on the bar, or type "gaming mode" in Start. One of them can start with a game and end with it.
- **Themes.** *Settings → Appearance* saves the look as one file, opens such a file, or lets a model make one from your words. *Undo* brings the old look back. The file holds no apps, names or paths.
- **Your own pills.** *Settings → Your own pills*. A pill shows what an address answers or what a script writes first. For JSON, name the value with dots, such as `attributes.temperature`.
- **Home Assistant.** Press *Add* next to it and end the address with the entity ID, such as `sensor.living_room`. Make a long-lived access token on your profile page there and paste it as the key. Windows keeps the key.
- **Local model.** A pill that shows which model is loaded in Unsloth, Ollama or LM Studio, how full the graphics card is, how fast the last answer came, and a button to stop it. *Settings → Bar* adds it.

## AI limits

- **Claude Code** tells its limits only while it runs in a terminal, and only with a Pro, Max or Ultra plan. *Settings → AI limits* says how far the connection has got.
- **Antigravity** is asked through its own command, `agy`, which signs in to Google by itself. Smooth never sees that sign-in. Off until you switch it on.
- **Grok** has no command or file that tells its limit, so there is only a button to its page.

## AI models

*Settings → AI models* adds one in four steps: provider, test, name, save. It knows OpenAI and what works like it, Codex, Claude, OpenRouter, Ollama, LM Studio, Azure OpenAI, Groq, Together AI, Gemini and Unsloth.

- Windows keeps the key in its Credential Manager. It is not in the settings file and not in the log.
- Smooth asks a model only when you press a button that says so. For a folder it sends your words and the names of your apps. The answer panel says where a question goes.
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
2. If that release changes the same lines as we did, the run stops and names the files. Nothing is changed or published.
3. Otherwise it runs all tests, builds `smooth.exe`, pushes to `main` and publishes a release.
4. Smooth then offers the new version, as it always has.

Version 0.4.1 of the original becomes 0.4.1001, 0.4.1002 and so on here.

Changes to the original's own workflows are left out. `.github/upstream` holds the last commit taken in.

To settle a clash by hand, fetch the tag, run `git merge <tag>`, fix the files and push. The next run sees that merge.
