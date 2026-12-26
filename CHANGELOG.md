# Changes

Written for those who use Smooth: what they will notice, in plain words.

## Next

### Changed

- The open island at the top has three sections instead of everything in one: *Music and sound*, *My day* and *Tools*. It opens with the one that fits what it
  shows, and a dot marks another one where something goes on.

## 0.6.0

From 0.5.0, only this once: download `atualizar-smooth.cmd` of this version and open it, instead of the shortcut. It updates the Smooth that is installed.
Later versions come with a button under *Settings → Updates*.

### New

- A shelf for files: drop them on the island, and drag them into another program later, one by one or all at once. The files stay where
  they are, only their places are remembered, and one that has gone since is shown as such.
- Claude Code can tell you when it is done, asks something, needs your permission or stops with an error. The island at the top says so, also
  without music, and a question waits there until you look. A click brings its window to the front. Switch it on under
  *Settings → Notifications → Claude Code*; *Off* takes everything out of its settings again.
- <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>M</kbd> switches the microphone off and on, for every app at once, and the island at the top tells which of the two it is, over a game or video as well. A sign next to
  the clock stays while it is off. There is a button in the quick settings, too, and *Settings → Shortcuts* has other keys, or none.
- Connect headphones or a controller, and the island says so, with the battery if the device tells. The quick settings keep showing it.
- The sound output is closer: right-click the music, or click the volume while the pill shows it. The sound settings of Windows are one click from there.
- The island at the top is always there, also without music, and nothing it can do is hidden any more. Click it for the player, timer and focus, a line for
  reminders, what comes next today, and a tile each for the shelf, the microphone, the sound output, headphones or controller, the weather, the graphics
  card, Claude Code and Spotify. What is not set up yet leads to its setting.
- Next to the version, the settings show the commit a build was made from.
- It is there for more than the music: a running timer or focus, a reminder, what starts within the hour, and rain on its way. With
  music they stand next to it, without music they have it to themselves. Tucked
  away, switched off or moved elsewhere, it leaves all that to the pill, as before.
- Something you add with a time, such as *call Ana 15:00* or *take out the cake in 20 min*, now reminds you. It rings once and waits
  until you put it off for ten minutes or tick it off. An island that is hidden comes out for a minute.
- With nothing else to tell, the pill shows the next thing today, your own included. Rain, snow or a storm is announced when it is likely
  within three hours. *Settings → Notifications* switches both off.
- A timer goes on after Smooth is restarted or updated, and can be ended without opening anything.
- When a newer version is out, a small sign appears next to the clock. It opens *Settings → Updates*, with the version you have, the newest one
  and a button that puts it in place.
- *Settings → Updates* lists the other published versions too. Each one gets back the settings it had when you used it last.
- The side of the settings always shows which version is running.
- When Windows has an update waiting, a small island with two arrows appears. Click it to see what it is and how long Windows expects it
  to take, with a button to Windows Update. It asks only what Windows has already found and installs nothing itself. If you have used
  Smooth before, switch it on under *Settings → Bar → Windows updates*.
- Where the bar lies over the windows, it keeps to the page: open a panel at the side of the browser, a messenger for example, and the bar
  moves next to it instead of covering what you write. Its islands say less there if they have to, and none is left out.
  *Settings → Bar → Keep to the page*.
- The bar can stand at the left or the right of its edge, for when it covers what you write: *Settings → Bar → Along the edge*.
- The weather can have an island of its own, to be put anywhere: the temperature now, and the days to come when you click it. The clock no
  longer shows it then. *Settings → Bar → Weather*, once a town is chosen.
- An island for the graphics card, with its temperature and load. It comes from NVIDIA's driver; without one the island is not there.
  *Settings → Bar → Graphics card*.
- The pill tells when the graphics card stays hot, a disk is nearly full, memory runs short, or a program in the background keeps the
  processor busy. Limits, how long it has to last and when it is told again are under *Settings → Notifications → This computer*.
- With more than one screen, *Settings → Bar* says where the bar and every group of islands is: on every screen, on the main one, or on one of
  them. While a screen is not connected, its islands are on the main one.
- A companion in Node.js, for what will need a login or the network. For now it only says what time it is, to see that it works. It is off, it
  runs only while something needs it, and it needs Node.js 26 from its installer. *Settings → Weather and accounts → Companion*.
- Layouts: keep several arrangements of the islands, each with a name, and change between them in *Settings → Bar* or by a right-click on the bar.
- An iPhone can be let in, by its Shortcuts and your own Tailscale network: files and texts both ways, music, its battery, and with a permission of its
  own lock, sleep, restart and shut down, with 30 seconds to cancel. The guide is `docs/IPHONE.md`.
- Every group of islands can be smaller or larger than the rest, and what opens from it goes along. *Settings → Bar* has the choice.
- Fit windows: drag one to the top of the screen, and shapes come out: halves, thirds, quarters. Let it go on a part, and it goes there. Windows has a
  panel like this of its own; *Settings → General* leads to where that is switched off, and has the switch for ours.
- Arrange the bar on the screen itself: right-click it and choose *Arrange the bar*. Drag whole groups, with lines at the middle, the corners and
  the groups next to them, and choose their size and screen. Nothing is kept until you save; Esc has everything back where it was.
- Choose what the closed music island shows: cover, title, artist, sound wave, and buttons to pause and skip.
- Claude can look at this computer, if you let it: load, temperature, the hungriest programs, alerts and what starts with Windows, over the last
  24 hours. It can only read. *Settings → Weather and accounts → Claude* has the setup for Claude Code and Claude Desktop.
- The open player has a volume of its own. It is that of the app that plays, such as Spotify, and leaves the volume of Windows and of every
  other app alone. Drag it, turn the wheel over it, or click the speaker to mute.
- A heart in the player saves the song to your Spotify library, and takes it out again. For that you connect Spotify under *Settings → Weather and accounts*
  with an app of your own there, which needs Premium. Smooth first makes sure that Spotify is playing the song you see.
- The open player has shuffle and repeat, if the app that plays lets others change them. Repeat goes from off to everything to this song.
- With more than one app playing, a button with the icon of the app is in the corner of the player. It lists them all, to choose which one
  the island shows, or *Whichever plays* to leave it to Windows. The choice lasts until Smooth ends. A right click on the island has the same list.
- *Colour from the album cover* is also there with a right click on the music, and has a place of its own under *Settings → Appearance → Music*.

### Changed

- The updater renews the scripts too. The one of 0.5.0 cannot do that: download `atualizar-smooth.cmd` of this version and open it, only this once.
- Smooth asks GitHub for new versions, after its start and once a day. Nothing is downloaded until you press the button.
  *Settings → Updates → Look by itself* turns that off.
- `config.toml` has a `monitor` for each of `[[bar.groups]]` instead of `all_screens`. Older files are converted, and the one from before is kept
  as `config.before.toml`.

### Fixed

- Right after installing, the search finds Smooth and *Atualizar Smooth*. It took ten minutes before.
- `atualizar-smooth.cmd` from the downloaded files updates the installed Smooth, not the downloaded one.

## 0.5.0

The first version published by this personal fork. Put this one in place by hand; later ones come with `atualizar-smooth.cmd`.

### New

- The first start asks: full mode, or test mode, which lies over the middle of the Windows taskbar and leaves it as it is.
- `atualizar-smooth.cmd` fetches a new version when you open it, and only then. It keeps the one from before, and `voltar-versao.cmd` brings that back.
- The music has an island of its own, at the top of the screen. Click it and it grows into the player. It lies over
  the windows and takes no space from them. *Settings → Bar* can make maximized windows end below it, or make it leave while one is in its place.
- Turn the wheel up over the music, or right-click it, and only a small mark is left at the edge. Click the mark, or pull it, and the island is
  back. It stays that way after a restart. While something is full screen, both are gone.
- Drag an island away from the bar to give it a place of its own, at the top or at the bottom. It is drawn to the middle and the
  corners, and Esc puts it back. *Settings → Bar → Arrangement* puts everything back.
- The settings are a window now: drag them by their title or their side, also to another screen. They stay open while you work
  elsewhere, and only their X closes them.
- `restaurar-barra.cmd` brings the taskbar back even when `smooth.exe` is gone.
- What you copied is forgotten after seven days. *Settings → Privacy* has 1, 30 and never too. What you keep stays.
- *Clear everything* is also under Win+V and in the settings, asks first, and clears what you keep as well.

### Fixed

- Smooth starts on a fresh Windows too, without the Visual C++ runtime installed.

### Changed

- Brazilian Portuguese takes the place of Polish, also when you write a to-do: *dentista amanhã às 15h30*. The language no longer follows
  Windows: it is English until you choose another under *Settings → General*.
- The pill no longer shows the music, unless its island is switched off.
- `config.toml` has `[[bar.groups]]` instead of `edge` and `order`. Older files are converted.
- Smooth no longer looks for new versions and never replaces itself.
- Login codes are still offered in the pill, but no longer end up in the list. Those already in it are removed.
- The private addresses of calendars are protected for your Windows account.

## 0.4.1

### Fixed

- Maximized windows end where the bar begins. The space for the bar was not kept before, so it covered their edge.
- Pinned programs like Steam and Proton VPN have their icon back, and open with a click.
- Icons of programs in the background stay in the list. Some of them, Proton VPN for one, were gone after a moment.
- Windows of programs that run as administrator come back when you click them on the bar.
- Pins keep the order they have on the Windows taskbar, also when some of the programs are open already.
- Smooth no longer closes right after its start on some versions of Windows when there are a few notifications.
- The bar no longer waits for the Windows taskbar to answer. That could make it hang, most of all on older versions of Windows 11.
- Events that repeat every month show all their dates, and "the second Tuesday" or "the last working day" are understood.

### Better

- Win+B goes to the icons of programs in the background. The arrow keys move between them, and Shift+F10 or the menu key opens their
  menu.

Most of this comes from people who found the cause or sent the fix. Thank you @sakazux, @sh-ayu, @pyrosensei, @pabloescobar-reborn,
@sivasaiboggu and @MortezaFp!

## 0.4.0

### New

- Win+V opens what you copied: texts, links, colours, files, and pictures large enough to see. Type to search, and Enter puts it
  right where you were typing. What you need often can be kept for good.
- A screenshot flies into the pill and waits there for a few seconds. Drag it into a chat or a folder, or point at it for a closer
  look and draw on it. It goes away by itself and stays in the list. If you would rather not see it, there is a switch under
  *Settings → Notifications*.
- Everything in the list can be dragged out into any program.

### Better

- The bar no longer comes out over a game or a video in full screen when the pointer gets to the edge of the screen.

## 0.3.1

### Better

- A program started from Start, from search or from the bar has the keyboard at once. Before, you often had to click into it first,
  most of all with browsers.

## 0.3.0

### New

- The menu of an app in Start and in search opens the location of its file, and uninstalls it after a question. Apps from the Store
  also have a way to their settings there.
- The menu of an app on the bar opens the location of its file too.

### Better

- Menus over a panel are frosted, so that the text under them no longer shines through.

## 0.2.0

The first version to download, and the first that can replace itself with the next one.

### New

- Smooth looks for new versions. The pill says when there is one, a click shows what is new, and one more click brings it. If the
  new version does not start, the old one takes its place again.
- Windows can be moved by dragging their preview out of the bar, also to another screen.
- The agents of T3 Code can speak up in the pill when they need an answer. It is off until you switch it on under Notifications.
- Apps found by searching can be pinned to Start.

### Better

- Alt+Tab lays windows out wider than tall, so two or three of them are next to each other.
- A bar that hides comes back faster, and spreads out from where the pointer is.
- AI limits take less room: small rings on the bar, everything else after a click.
