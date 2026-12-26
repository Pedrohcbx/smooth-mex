<p align="center"><img src="docs/images/banner.webp" width="100%" alt="The bar over three wallpapers: its glass takes their colours while the pill shows music, a message and the volume"></p>
<h1 align="center">Smooth</h1>
<p align="center">A shell for Windows 11: a floating bar of glass islands, and one pill that grows into whatever you need.</p>

![Dark theme: quick settings, home panel and Start above the bar](docs/images/dark.jpg)

Smooth takes the place of the taskbar, the Start menu, Alt+Tab and the quick settings. It is one native program
written in Rust, drawn by the compositor that Windows itself uses. No browser engine, no background service, no account.

> **This is a personal fork** of [fursonek/smooth](https://github.com/fursonek/smooth). It never updates itself without a click, asks before it takes the place of
> the taskbar for the first time, and comes with a way back that does not need the program: [`restaurar-barra.cmd`](docs/RECUPERAR.md).
> What the code reaches is written down in [docs/AUDITORIA.md](docs/AUDITORIA.md) (in Portuguese).

> **State: 0.6, early.** It runs, and it is careful with your taskbar, but it has been used on very few computers so
> far. `smooth --try` starts it over the middle of the normal taskbar, which stays as it is.

## What it does

**The bar** has one island per thing: apps, date and weather, memory, processor, disks, network, AI plan limits, GitHub
activity, screen time, wallpaper, waiting updates of Windows. Drag islands and apps to reorder them, or an island away from the bar to give it a place
of its own. Icons grow under the pointer, windows show live
previews that can be dragged to where the window should go, a program that wants you turns amber. It appears on every
screen, at the bottom or at the top, and always in the middle, whatever is on it. It can hide by itself, always or only
while a window reaches it: touch the edge of the screen and it comes out from under the pointer, spreading to both
sides.

**It answers to the touch.** Icons give way when pressed and hop when they open something, until its window is there. Buttons
light up from the point of the click, islands rise to meet the pointer. There is a calm style without the bounces, and
three speeds.

**The island at the top** has the music, with the cover and a live sound wave, and what goes on right now: a timer, a reminder, what starts within
the hour, rain on its way. It is always there, also without music. Click it and it opens in three sections: *Music and sound* with the player, the volume of
the app that plays, the sound output, microphone, headphones and Spotify; *My day* with timer and focus, a line for a reminder, what comes next and the weather; *Tools*
with the shelf, the graphics card and Claude Code. What is not set up yet says so and leads to its setting. Once you have connected Spotify, a heart there saves the song to your library.

**The pill** in the middle shows what matters now: what comes next today, a
notification, a volume change, a microphone or camera in use, a login code to copy. Click it and it becomes the home panel:

- player with seeking, timer and focus mode;
- stash: the last things you copied, ready to be dragged out again into any program;
- to-do list, notifications, calendar. “Dentist at 3 pm tomorrow” is enough to add an event. When its time comes, it reminds you, and
  waits until you put it off for ten minutes or tick it off. “Take out the cake in 20 min” works too.

**The shelf** takes files you need somewhere else in a moment. Drop them on the island, open the other program or folder, and drag them
out again, one by one or all at once. The files stay where they are: only their places are remembered.

**What you copied** opens with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files, and pictures you can actually see.
Type to search, arrows to choose, and <kbd>Enter</kbd> puts it right where you were typing. What you use often can be kept for good.

**A screenshot** flies into the pill and waits there for a few seconds. Drag it straight into a chat or a folder, or point at it for a
closer look and draw on it. If you do nothing, it goes away by itself, and is in the list if you need it later.

![The clipboard list and a screenshot in the pill](docs/images/clipboard.jpg)

**Start and search** open with the Windows key: apps, Steam games, settings, files, sums, a few words with a meaning
of their own (`timer 10`, `yt lo-fi`, `gh rust`), and the web. A right click on an app pins it, runs it as administrator, shows where
its file is, or uninstalls it.

**Alt+Tab** shows live windows. Type to filter, press a number to jump, Delete to close.

**Fitting windows.** Drag a window to the top of the screen and let it go on one of the shapes there: halves, thirds or quarters.

**AI plan limits** of all your accounts are one small mark on the bar, a ring for each that empties as the plan is used,
quiet until little is left. A click shows how much of every limit is left, when it starts over, and whether it will last at
this pace. The numbers come from what other programs keep on your computer: [T3 Code](https://github.com/pingdotgg/t3code)
(every account you use in it), Claude Code, Codex, or [any file or address of your own](#limits-from-anywhere).

**Agents.** If you let several of them work in T3 Code, the pill can tell you when one is done, has a question or needs your
permission, and a click opens that thread. It can do the same for Claude Code, where a click brings its window to the front. Both are off until you
switch them on under *Notifications*.

**Quick settings** hold Wi-Fi, Bluetooth, sound output, the microphone, the battery of headphones and controllers, a volume for every app, brightness (external monitors too), power
mode, colour picker, night light, and the icons other programs keep in the notification area.

![Light theme: weather, home panel and Start](docs/images/light.jpg)

Colours follow the wallpaper. There is a dark and a light theme, English (the default) and Brazilian Portuguese, keyboard control everywhere, names
and values for screen readers, and no movement when Windows is told to show no animations.

| Keys | |
|---|---|
| <kbd>Win</kbd> | Start and search |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>B</kbd> | focus the first notification-area icon in quick settings. Use the arrows to choose one and <kbd>Shift</kbd>+<kbd>F10</kbd> or the Menu key to open its menu |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied; <kbd>Ctrl</kbd>+<kbd>Enter</kbd> copies it without pasting, <kbd>Ctrl</kbd>+<kbd>P</kbd> keeps it, <kbd>Ctrl</kbd>+<kbd>Tab</kbd> shows only pictures, texts or files |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>M</kbd> | microphone off and on, for every app; other keys under *Settings → Shortcuts* |
| middle click on an app | new window |
| drag a window's preview | move the window there, also to another screen; <kbd>Esc</kbd> puts it back |
| right click | menu; <kbd>Shift</kbd>+right click on a notification-area icon ends its program |

Each of these can be handed back to Windows in the settings.

To show the bar on the main monitor alone, turn off *Settings → Bar → On every screen*.

## Your taskbar always comes back

Replacing a part of the system is only acceptable if it can never leave you without one.

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When Smooth quits, crashes or is killed, even together with its process tree, that one
  puts the taskbar back. After a crash it also starts Smooth again, unless it had been running for less than a minute.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.
- If all else fails: `smooth --restore`.
- That second process is the same program, so whatever removes the program, such as a virus scanner, may take both. For that there is
  `restaurar-barra.cmd`: it ends Smooth and starts Explorer anew with nothing but what Windows brings. [How to use it](docs/RECUPERAR.md).

## Getting it

Versions are under [Releases](https://github.com/Pedrohcbx/smooth-mex/releases): `smooth.exe`, three small scripts and their SHA-256 sums. Keep them in the
same folder. Every build in between is the artifact `smooth-x64` of a run under *Actions*.

```
smooth.exe --try        over the middle of the Windows taskbar, which stays; no keys taken
smooth.exe              the real thing; the first time it asks whether to run in full or in test mode
smooth.exe --install    copies it to your programs, with a shortcut
```

The file is not signed, so Windows may warn about it the first time. To build it yourself, get [Rust](https://rustup.rs) and the
Visual Studio C++ build tools, and run `cargo build --release`; the program is then in `target\release`.

`--quit` ends it, and `--uninstall` (or *Installed apps* in Windows) removes it. Settings, to-dos and the rest live in
`%LOCALAPPDATA%\Smooth`; `config.toml` can be edited by hand.

Needs Windows 11 on x64. So far it has run on one build of Windows, 26300.

**Updates** wait for your click. Smooth asks GitHub after its start and once a day whether there is a new version, and shows a small sign next to the clock.
*Settings → Updates* has the button, the list of all published versions to choose from, and the switch that turns the question off. The button opens
`atualizar-smooth.cmd`, which does the rest; after `--install` it is also in Start, as *Atualizar Smooth*. It fetches the release while Smooth keeps running, compares its SHA-256, keeps the version from before, swaps the two and asks whether
the new one started well. If not, it goes back at once; `voltar-versao.cmd` does the same later. Settings changed since the update are lost on the way
back. All of these scripts are plain text. If a virus scanner objects to a file, stop there and make no exception.

Smooth starts with Windows only after you switch that on under *Settings → General*.

## What it costs

Release build, Ryzen 7 9800X3D, Radeon RX 7900 XTX, Windows 11 build 26300, December 2026:

| | |
|---|---|
| Program file | 3.1 MB, nothing beside it |
| From starting it to seeing the bar | 120–150 ms |
| Private memory, one 1080p screen | 25 MB; 36 MB after Start has shown its apps |
| Private memory, three screens | 37 MB |
| Processor while nothing is touched | 0.4–0.9 % of one core (of sixteen), with the memory, processor and disk islands on |
| The guard process | under 1 MB |

The interface sleeps between events, and the compositor moves things at the refresh rate of each screen without it. Processor
time at rest comes from reading the load for the islands every two seconds, and from the sound wave while music plays.

## Privacy

There is no telemetry and no account of ours. One question is on from the start, and can be switched off: whether there is a new version. Everything else goes over
the network only after you switch it on. This is all of it, always encrypted:

| What for | What is sent, and where |
|---|---|
| Weather | what you type to find your town, to `geocoding-api.open-meteo.com`, then its coordinates, to `api.open-meteo.com` |
| GitHub activity | the user name you enter, to `github.com`, for its public contributions page |
| Saving songs to Spotify | the sign-in happens in your browser at `accounts.spotify.com`, which Smooth then asks for a key, and for a new one when it is needed. A click on the heart asks `api.spotify.com` what is playing and saves that song. Nothing is sent without a click |
| Calendars | a request to each `.ics` address you add |
| AI plan limits | a request to each `https://` address you add, if any |
| Telling you about new versions; off under *Settings → Updates* | a request for the list of releases of this fork to `api.github.com`, 40 seconds after the start and once a day |
| Updating, only when you press the button or open `atualizar-smooth.cmd` | a request for a release of this fork to `github.com`, which sends it on to `release-assets.githubusercontent.com` for the files |
| An iPhone, if you let one in | nothing goes out: the companion listens on port 41780, only at this PC's address in your own Tailscale network, for the phones you have paired. Buttons there open `nodejs.org` and `tailscale.com` in your browser |

Web searches and links open in your browser.

Login codes are found by looking at notifications on your computer. They are offered in the pill for a moment and never written down. The clipboard list, pictures included, is
a folder on your computer and nothing else. It can be switched off, leaves out what password managers mark as private, forgets what is older than seven days
(or 1, 30 or never) unless you keep it, and can be cleared at once. It is not encrypted. The addresses of your calendars are: only your Windows account can read them. AI plan limits come from files T3 Code and Codex keep on your computer and from the
status line of Claude Code, which you can connect in the settings; Smooth never signs in anywhere for them. If you let Claude Code tell you when it
is done, Smooth adds hooks to its settings file, after making a copy of it, and *Off* takes them out again. A hook passes on what happened (done, a question,
a permission, an error), the name of the folder and which window it is in, and nothing else. Nothing of it is written down. The pictures of
people in notifications come from the list of notifications Windows keeps.

## Limits from anywhere

*Settings → AI limits → Something else* takes the path of a JSON file or an `https://` address. Whatever can write this
can put a limit on the bar:

```json
{
  "name": "Budget",
  "windows": [{ "label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200 }]
}
```

`used` is a percentage unless there is an `of`. `resets_at` is a date or Unix seconds, `minutes` is how long the limit runs; both
may be left out. For several accounts, give a list of these, or `{"accounts": [...]}`. The file is read again every few minutes.

## Known limits

- Virtual desktops and Win+Tab stay with Windows.
- Night light and casting have no public interface, so those tiles open the page Windows has for them.
- While a program that runs as administrator is in front, Windows keeps its keys from normal programs, so the Windows key and
  Alt+Tab behave as usual there.
- Some parts have only been tested with made-up data, because the computer they were written on does not have the hardware:
  battery, laptop brightness, joining a Wi-Fi network.
- Not tried at all: touch screens, input method editors, games in exclusive full screen, ARM64.

## The code

| | |
|---|---|
| [`crates/motion`](crates/motion) | springs that can be interrupted at any moment |
| [`crates/shapes`](crates/shapes) | colours, palettes from a wallpaper, rectangles |
| [`crates/compose`](crates/compose) | glass, shadows, text and springs on the Windows compositor |
| [`crates/core`](crates/core) | everything decided without asking Windows; fully unit-tested |
| [`crates/platform`](crates/platform) | windows, sound, media, notifications, network, taskbar |
| [`crates/shell`](crates/shell) | the program |

[docs/DESIGN.md](docs/DESIGN.md) explains how it works and why. [CONTRIBUTING.md](CONTRIBUTING.md) says how to change it.
The film and the banner above are code too: see [`film`](film).

## Licence

The program is free software under the [GNU GPL, version 3](LICENSE). `motion`, `shapes` and `compose` can be used in anything, under
MIT or Apache 2.0. Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0.

Smooth is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
