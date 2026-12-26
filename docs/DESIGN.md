# How Smooth works

This is the map: what the parts are, which rules hold them together, and the reasons that cannot be read from the code.

## Rules

1. **The taskbar can always be brought back.** Everything that touches it is written so that the program may die on the next line.
2. **Nothing runs when nothing happens.** The program sleeps in `GetMessageW`. There are no frames, no polling for things that can
   announce themselves, and what must be polled (processor load, for example) is polled only while it is on screen.
3. **What moves is moved by the compositor.** The program says where things should end up; Windows' own compositor gets them
   there, on its own thread and at the refresh rate of each screen. A busy program does not make a movement stutter.
4. **What can be decided without Windows is decided in `core`** and has tests.
5. **No guest code in other programs.** No injection, no hooks inside other processes, no changed system files.

## Crates

```
motion   springs; no dependencies            ┐
shapes   colours, palettes, rectangles       ├ MIT or Apache-2.0, usable on their own
compose  glass, text, small moving parts     ┘
core     settings, dates, search, parsers, which button belongs to which window
platform windows, keys, sound, media, network, notifications, taskbar, tray
shell    state, views, input, and the loop that ties them together
```

`compose` knows nothing about the shell, `platform` draws nothing, and `core` has no Windows in it.

## One screen

Each monitor has a pair of windows covering all of it:

- the **showing** window has no redirection bitmap, holds the tree of visuals and lets every click through;
- the **input** window is invisible and has a region cut to the islands and panels, so clicks elsewhere reach whatever is below.

One pair per screen, however many islands there are, is what makes a pill able to grow into a panel without any window being
resized. Neither window ever takes part in Alt+Tab, Win+Tab or “show desktop”.

Above the painted content come live window pictures from the window manager (`compose/thumbs.rs`).

## Glass

A `Glass` is a backdrop, a tint, a rim, a shadow and content. All of them are tied by expressions to **five numbers in one property
set**: x, y, width, height, corner radius. The springs run on those numbers. The parts cannot drift apart while the shape
changes, because none of them has a size of its own.

Three backdrops: *live* (blurred windows behind, from the host backdrop brush), *wallpaper* (a blurred picture painted once, the
cheapest that still looks like glass) and *solid* (also used when Windows is told to show no transparency).

The live backdrop shows what is behind the *window*, never the glass below in the same window. So a menu, which opens over panels, has a second
blur between backdrop and tint that takes care of those (`Glass::over`).

## Movement

`motion` describes springs by angular frequency and damping, and keeps an exact model of each one that runs. When a movement is
interrupted, the model supplies the position and the velocity at that moment and the next spring starts from there. This avoids asking
the compositor, whose answer would be a frame old.

Measured, because the documentation says otherwise: what the Windows spring animation calls `Period` is `1/ω`, not the time of one
oscillation.

Three things move on layers of their own, so that they never have to know about each other:

- An island sits in a *carrier* (`compose/play.rs`) that takes it over the edge of the screen and back. All islands set out from the pointer: the delay grows
  with the distance to it, and what is close starts smaller and is damped less, so it swings further. That is why the bar looks fullest where the
  pointer is. A carrier that is called back halfway turns around where it is.
- An app icon is two visuals. The outer one glides along the bar and grows under the pointer, by an expression; the inner one is squashed by a click
  and hops.
- The highlight of a button is squeezed, and a round light clipped to the button spreads from the click. It is thrown away afterwards.

To put a moving value somewhere *at once*, start an animation of a millisecond (`glass::put`). Stopping the old one and setting the value looks right
and is wrong now and then: the compositor skips a value it believes to be there already, and does not know where an animation has left it.
For the same reason a spring from a value to the same value is not started at all.

If Windows is set to show no animations, values jump and only short fades remain.

## Painting

A view is a function `fn(&mut Ui)`. It draws itself and, in the same pass, records what it is made of: clickable spots with their action and
accessible name, and things that must move (progress, wave, caret, running text). The record is then used for hit
testing, keyboard focus, hover frames and screen readers. There is no tree of widgets that could disagree with the picture.

Everything that changes has a topic (a bit). A message sets bits, and a surface repaints if it cares about one of them. Long lists are
painted in strips, only near what is visible.

Direct2D draws into composition surfaces. The device is WARP, Windows' software rasteriser: the pictures are small and
rarely change, and on the computer this was written on the driver of a hardware device alone took the program from 31 to 110 MB. The blur, the springs and the blending are done by
the compositor on the graphics card either way. The device can be lost at any time, so everything on it can be rebuilt.

Icons are taken straight from the files they are in. The usual way, `IShellItemImageFactory`, leaves every icon it has touched in a list of the shell's, at
256×256 and for as long as the process lives, which made 48 MB for some 230 apps.

## The loop

```
wait → window procedures write events into a queue → events and messages from
threads change the state and set topics → repaint what cares → publish names
for screen readers → wait
```

A window procedure only writes down what happened. Nothing re-enters the program halfway through a change, which is what makes one
mutable `App` possible without locks.

Four things learned the hard way:

- wait in `GetMessageW` with a timer, not in `MsgWaitForMultipleObjects`: the compositor sends out changes from inside `GetMessageW`;
- `GetMessageW` handles *sent* messages without returning, so an event written down there is followed by a posted one;
- the dispatcher queue controller must live as long as its thread;
- do not touch the compositor in a tick that changes nothing, because every touch makes it draw a frame.

Slow work (files, network, icons, sound, media) lives on other threads and answers with messages.

## Keys

The low-level keyboard hook has a thread to itself and only runs a small state machine (`platform/keys.rs`, tested key by key). If the hook did
not return within the time Windows allows, it would be removed without notice, so nothing else may happen there. The machine also compares
its idea of the held keys with the real one, since key releases disappear behind the lock screen and administrator prompts. And a release always
goes where its press went: if Windows saw Ctrl go down and not come up, it would stay down for every program.

The keys for the microphone are not the hook's business: `RegisterHotKey` has Windows itself tell us. So they keep working while a game runs, when the
hook is gone. `core/shortcut.rs` refuses what other programs live on, such as Ctrl+C. In test mode they are not taken.

## Microphone, headphones, controllers

Programs choose their microphone themselves, so all of them are muted, where Windows keeps the switch. `core/mic.rs` remembers which ones we switched off:
one that was off before stays off, one plugged in meanwhile joins them, and one switched on elsewhere ends the silence. The island says what Windows
answers, never what was asked for, and as the notice is `urgent` it does so over a full screen, too. When Smooth ends, nothing is switched back: better muted by mistake than heard by mistake.

`core/gear.rs` makes one list of three sources: Bluetooth (a `DeviceWatcher` for paired devices, which searches for nothing), XInput (asked after Windows
says that some device came or went) and the outputs that are worn on the head. Batteries are read when something is connected and when the quick settings
open, not in between. Headphones with a USB receiver of their own tell their battery only to the program of their maker, and so do controllers for PlayStation.

Windows has no documented way to choose the sound output for others. `platform/audio.rs` uses `IPolicyConfig`, the interface behind the sound settings of
Windows. If it is gone one day, the list jumps back to the old output, and the button to those settings is right below.

## Handing on the keyboard

Start needs the keyboard, so its window is the one in front when something is launched from it. Windows lets a program we start take over from there,
but takes that right back at the next key, and the release of Enter is one. A browser that is running already never had it. The new window would then
lie on top without the keyboard. So whoever starts something says so (`App::expect`), and the first window that is new, or that flashes because it may
not come forward, is brought to the front by us. If the keyboard has moved on in the meantime, nothing happens. If no window comes, the keyboard
goes back to where it was before Start.

## What was copied

`core/stash.rs` keeps the list, `shell/clips.rs` does everything with it. Pictures are saved the way they were copied, each in a folder
of its own, so that the file can have a name that says something wherever it is dragged to. The folder is named after the
picture, so the same one is never there twice. There is room for 60 pictures and 150 other things; what is kept for good does not count.

Pasting is a short wait rather than an action. The thing goes on the clipboard, the window from before gets the keyboard back, and Ctrl+V is only
pressed once that window has had it for a moment and *every key is up*. An Enter still held down would repeat in the other window, and in a chat that
sends the message. If the window does not come, or runs as administrator, it stays with copying, and the pill says so.

A picture counts as a screenshot if it comes from a program that takes them, or right after the keys for one. It then flies from
the pointer to its place in the pill. While the editor of the Snipping Tool is in front, each stroke copies the picture again;
only the last version is worth keeping, so it replaces the one before.

Windows runs a drag in a loop of its own until the button is let go. That loop has a thread for itself (`shell/take.rs`), which borrows the state of the
mouse from ours, or the bar would stand still for as long. Only copying is offered, so no program can take the file out of the list.
The picture on the pointer is ours: Windows draws one only over programs that ask for it, and none on the way there. It leans back from the way it
goes, and a screenshot that nobody took flies back into the pill.

## The shelf

`core/shelf.rs` keeps a list of paths and nothing else: no file is copied, moved or deleted, and what is dragged out is offered for copying only.
So a file can go away while it is on the shelf. Nobody watches for that. A thread looks when the shelf is opened, because a drive that is
asleep may take seconds to answer, and what is not there is shown as gone and left out when all are dragged. It is not taken off the
list, because the drive may come back. A full shelf takes nothing more, rather than dropping something that was put there on purpose.

While something is dragged, a hidden window of OLE holds the mouse, in every program. Windows reports that through the same kind of event that
tells about windows (`wins::watch`), without anything of ours in the other program. The class of that window is not documented, so a
test makes a real drag and compares. If the end is never reported, a look at the mouse button every half second, only during the drag, finds out.
The island at the top comes out for as long as that lasts (`Live::Drop`), as there has to be something to drop on, and stays while files wait (`Live::Shelf`).

## Taskbar

1. `hide` writes the current state of the taskbar to `taskbar.txt`, then sets it to hide itself and hides its windows. While the file
   exists there is something to put back.
2. The guard process waits for the main one to end, for whatever reason, and puts it back. It is started by an intermediate process that ends at once,
   so it does not belong to the process tree of the main one and “End process tree” does not reach it.
   If Explorer is down at that moment, the guard keeps trying for ten minutes.
3. If both die, the next start (or `smooth --restore`) finds the file.
4. If Explorer restarts, it broadcasts `TaskbarCreated`. The new taskbar is hidden again.

Whoever asks Explorer for something waits for its answer. That is what the thread `taskbar` is for: the interface only ever leaves a
request there and goes on, even if Explorer never answers. On the way out it waits two seconds, and leaves the rest to the guard.

An edge with a group that never hides is reserved as an ordinary app bar, so maximised windows end there. One that hides by itself reserves
nothing. An app bar is a window: the bottom belongs to the visible one, the top to the input one.
A second copy of the program (`--strip`, gone at once) says where the strip is: Windows hands the rectangle over in shared memory, but only
between two processes, and the first `Shell_TrayWnd` it finds is our own.

## Groups

Islands stand in groups, `[[bar.groups]]` in `config.toml`: an edge, a part of it (`align`), a distance from there (`offset`), and the islands in
order. The group with the apps is the bar itself. It takes its place first; the others move aside to the nearest free one on their edge, and
one that finds none is left out. `hide` is the group's own rule, without it that of the bar counts. The sums are in `core/layout.rs`.

A dragged island changes places in its row at once. Further from the edge it comes along with the pointer, and an outline shows where it would
go; the settings change only when it is let go. Apps, clock and pill stay together. The music is there only while something can be played, except at the top, outside the bar.

A group is on every screen, on the main one, or on one that `monitor` names by its model and where it is plugged in: what Windows numbers changes. One that
is not connected is stood in for by the main one, and nothing is written, so everything is back in its place once it is. `layout::screen_of` decides.
Only screens with a group have the pair of windows. Whatever opens goes to a screen that has the island it belongs to.

A group that never hides has the windows end next to it, or lies over them (`float`). The music does the latter. On its own it can also be `tucked`: the
island shrinks to a mark at the edge, which stays whatever `hide` says and goes only when something is full screen. The mark is the island itself, painted
as a line, so the same springs take it there and back.

A group can have a `size` of its own. Places on the screen, `offset` among them, are in the units of the general size for every group; only what is on the
glass is in the units of the group. `Surface::inward` and `outward` go from one to the other, and `Cx::at` is what a larger or smaller piece is painted
with. A panel is as large as the island it belongs to. Menus, tips and the settings keep to the general size.

The groups and the rule for hiding are a layout. The one in use is `[[bar.groups]]`, so whatever changes the bar changes it and nothing else. The others
wait in `[[bar.layouts]]`. Using one makes the two change places, so no layout is ever there twice.

The bar can be arranged on the screen itself (`shell/arrange.rs`). Meanwhile `State::edit` has the groups as they were, and the settings in memory are the
draft, so everything is drawn, measured and moved by the same code as ever. Only `App::save` knows the difference: it writes the groups as they were until
the user saves. So a crash, or another change that is saved in between, never keeps half of a draft. All groups are shown, their islands only choose their
group when pressed, and the buttons take the place of the settings window. `layout::aim` has the lines that draw a group. A game, something full screen on
the screen with the buttons, and a change of screens end it as Cancel does. The keyboard does it too: arrows move the group, Enter saves, Esc cancels.

The volume in the player is that of one app, the same as in the volume mixer of Windows. Windows names what plays by an app id and what sounds by a
program, and `core/player.rs` puts the two together. If they do not fit there is no slider, rather than one for the wrong app. The mixer does not
announce changes to us, so it is read every 0.9 seconds, and only while the player, the pill's panel or the sound settings are open. The wheel changes this
volume only over the slider, because over the closed island it tucks the music away.

The heart needs Spotify's own service (`shell/spotify.rs`, `core/spotify.rs`), with the client id of an app the user has made there. There is no secret in the
program, so the sign-in uses PKCE and comes back to a port of this computer that is open only meanwhile. Windows tells what a song is called, not which one it is
for Spotify, and the account may be playing on a phone. So a click first asks what is playing, and saves only if title, artist and length agree. The
library is never read: that would take one more permission and a question for every song. So the heart is full only for what was saved just now.
After 180 days Spotify wants a new sign-in; the sealed one is then thrown away and the pill says so.

Shuffle and repeat are there only if the player says that others may change them. A click asks for the opposite of what the player says at that moment, and the
button changes when the player announces it, so it never claims what did not happen. Which app is shown is up to Windows until one is chosen. A
chosen app that stopped and names no title makes way for another, or the island would go and take the way to choose with it; it is tried again
whenever the players or the current one change.

## The settings

Panels close when the keyboard goes elsewhere, and there is only one at a time. The settings are not one of them: they have a layer of their own
under the islands (`Slot::Window`), are dragged by anything in their frame that is not a control, and only their X closes them. Dragging moves the
glass and paints nothing again. The place is kept until Smooth ends. In front of something full screen they show only while they have the keyboard.

## Beside a panel

A bar that lies over the windows covers what is at their lower edge, and a messenger at the side of the browser has its text box there. Browsers made
from Chromium keep an empty child window over each page (`Chrome_RenderWidgetHostHWND`), so `wins::pages` can read where the pages are, without
their content and without going into the browser. Nobody promises that this window stays; without it the bar is in the middle, as ever.
`layout::beside` picks the widest part of the edge with one page only (a panel can lie next to the page or on top of it), in the first window from the front that is as wide as the screen, and `Ctx::room` is the part of the edge the
bar gets. With two windows side by side the bar does not follow the active one: it would jump with every click.
The islands of the bar have three sizes (`Ctx::tight`). They say less before any of them is left out.
It is looked at when a window or a page of the front window changes its place (`wins::FOLLOW`), and every two seconds with everything else.

## Updates of Windows

The island is there only while something waits (`State::present`). `platform/updates.rs` asks the Windows Update Agent with `Online` off, so the
answer is what Windows itself found last, without the network and without an administrator. Signatures of Defender and what is only offered do
not count. It looks 45 seconds after the start, every three hours, every half hour while something waits, and when the icon of Windows Update
comes, goes or says something else. No interface gives the expected time to programs. That icon tells it to people in its tooltip, so its words are shown
as they are; without the icon, as in test mode, the panel points to the page of Windows Update.

## This computer

`platform/gpu.rs` reads the graphics card through `nvml.dll`, which comes with NVIDIA's driver. It is loaded when first needed and from the
system's folder only, and only functions that read are called. Without the library, or after an error, it is not tried again for ten minutes.
Smooth never shows the temperature of the processor: that takes a kernel driver, which anti-cheat programs do not like.

The islands of the weather and the graphics card are there only while there is something to show (`State::present`). So that the one of the
graphics card can come, `App::demand` asks for one measurement every ten minutes while there is no answer.

`core/watch.rs` decides what is worth a word: a rule has a limit, a time it has to stay beyond it, and a time before it is told again. A break
between two looks, sleep for example, starts the time again. `Tick::Watch` measures once a minute, and not at all when every rule is off. The
list of processes is read only when the rule for them is on and no game runs. The program in front is never told about. What is found during
a game, in full screen or while it should be quiet waits until that is over. Nothing of this is written down or sent.

## The companion

What needs a login or the network runs in Node.js, apart from Smooth (`docs/COMPANION.md`). `core/companion.rs` has the messages and what is wrong
with them, `platform/companion.rs` the process and the pipe, `shell/companion.rs` keeps it running. That thread sleeps until there is a message or
something was not answered in time, and there is no process at all while every integration is off.

## The iPhone

`companion/src/iphone` answers HTTP on one address: that of this computer in the user's Tailscale network, which encrypts the way. No Tailscale, no
server; the companion looks for it once a minute. It knows who may come in and puts files into the one folder it may write to. Everything else it asks
of Smooth with a `data` message, and Smooth answers with the action `answer`. What may be asked is the list in `core/phone.rs`, and `shell/phone.rs`
does it. Whether a phone may switch the computer off is decided there, not in the companion. Sleep and the like wait 30 seconds in the pill
(`State::leaving`); if the computer slept in the meantime, nothing happens. `examples/iphone.rs` is a trial of Bluetooth and no part of Smooth.

## What Claude may see

`shell/share.rs` writes `now.json` once a minute and adds a line to `history.jsonl`, with the measurement `Tick::Watch` makes anyway. Claude starts
`companion/src/mcp.ts` itself. That process reads those two files, and Node.js lets it do nothing else: no network, no writing, no other folder.
So nothing asks Smooth for anything, and a server that is wrong cannot do more than show those files. They hold names of programs, never
command lines, folders or titles. See `docs/CLAUDE-MCP.md`.

## Hiding

What a screen shows of each group is one of three things (`Side` in `shell/overlay.rs`): all of it, only the pill, or nothing.
A pure function decides, from whether the group is unwanted there (a full-screen window, the setting, a window that
reaches it), whether the pointer called it back, whether something of it is open, and whether the pill has something to say.

- A pill that comes out alone takes the middle itself, and slides to its place in the row
  if the rest of the bar follows.
- With nothing to show, the window is hidden too, so the system can hand the screen to a video or a game directly.
- The input window keeps a thread of two pixels along the edge: all of it for the bar, for another group only as wide as that is, so that the
  buttons of a maximised window stay within reach. Touching it lights up the place at once, and 30 ms later the bar comes out
  from there. It leaves once the pointer is 80 units away.
- What is full screen has the edge to itself, without the thread. A video has buttons down there, and in many games the pointer wanders about
  unseen while the mouse turns the view.
- The space between an island and the edge belongs to the island. The pointer that called the bar is right there, so it already points at something,
  and the edge is easy to hit.
- To notice windows that come close, Smooth listens to the end of every move, and to changes of place only from the thread of the window in
  front: listened to globally, they are reported for everything that moves, the pointer included. A look every two seconds catches the rest.

## Moving windows

A preview dragged out of the bar becomes a card of its own (`Overlay::haul`). It follows the pointer without a spring, on every
screen it touches, so between two screens each shows its part. The outline is where the window will go; no outline means that
letting go changes nothing: over the bar, over the place the preview came from, or on the same screen for a maximised window.

`wins::landing` works that out from the window as it is now, and `wins::move_to` does it. An ordinary window keeps its size,
corrected for the scale of the other screen, and its invisible edges do not count. A maximised one has to be restored first:
Windows keeps it on its screen otherwise. Everything is posted, never sent, so a program that hangs cannot take the bar with it.

The live picture is moved, not registered again, or it would blink with every step of the mouse.

## Fitting windows

A window that somebody drags to the top of a screen finds shapes there: halves, thirds, quarters. It goes to the part it is let go on. The panel of Windows
is not changed, that would take code inside Explorer; ours is another one, and *Settings → General* says so while the one of Windows is still on.

Windows reports that a window is taken and let go (`EVENT_SYSTEM_MOVESIZESTART` and `END`), to change its size as well: `core/fit.rs` tells the two apart by
where the window was taken. Only in between does Smooth look where the pointer is, every 30 ms, because the mouse belongs to the other program. So the panel
is never clicked, and is no part of the input window. At the very edge nothing changes: letting go there maximises, as ever. What stands at the top leaves
while the shapes are out. The window is placed 40 ms after it was let go, since its program is still busy until then. No program is entered: `SetWindowPos` from
outside does it, which is why windows of an administrator stay where they are.

## Notification-area icons

Programs send their icons to the window of class `Shell_TrayWnd`. Smooth has one of the same name in front of Explorer's, reads each request, and
passes it on unchanged, so Explorer stays up to date and takes over without a gap when Smooth ends. The layout of those requests is
not documented by Microsoft; the notes of the [ManagedShell](https://github.com/cairoshell/ManagedShell) project (Apache-2.0) were the source.
The parser accepts any bytes without panicking.

## Limits and faces

Plan limits are read, never asked for. `core/usage.rs` turns each source into the same accounts: the files T3 Code refreshes in
`~/.t3/caches` (only the limits; the rest of those files is left alone), the sessions Codex writes down, what Claude Code hands to its status
line, and files or addresses in a format of our own. The same account from two sources is one account, with the newer numbers. An
account T3 Code has not refreshed for a day longer than the others is a leftover and is not shown. Numbers, bars and rings say what is left, unless the settings ask for what is used.

The agents of T3 Code come from its database, `userdata/statev2.sqlite`. It is opened read-only and only for the length of one query (3 ms on a
database of 1.2 GB), because T3 Code replaces the file when it tidies up, and only after its write-ahead log has changed. The query asks for
titles and states, never for messages. `core/agents.rs` decides what they mean, by the rules T3 Code applies itself. A database this does not
understand is the same as none.

Claude Code tells by itself, through its hooks (`core/claude.rs`). Its own settings file is the only place that says which: there is no second switch in
`config.toml` that could disagree. A hook starts `smooth.exe --claude-hook <what>`, which sends the running copy one message with that word, the name of the folder and
the processes it was started from, and ends. One of those processes has the window a click leads to. What Claude Code hands to the hook (the last answer is
in there) is thrown away unread. The hooks are `async`, so Claude Code never waits for them, and the news of a permission comes some six seconds after the question,
only if nobody has answered. A task that ends while its window is in front is not told about.
The end is a notice for a moment. A question stays (`State::asks`) until its window comes to the front or is gone, Claude Code tells something new from there, or
it is taken away; if the window is in front already, nobody could say when it is answered, so that too is a notice.

Windows gives other programs the words of a notification but not its picture. That is in the original text, which Windows keeps in
`wpndatabase.db`; it is opened read-only, with the SQLite that comes with Windows, and only when there is a new notification. If that ever stops working, the icon of the app
is shown instead.

## What goes on

`State::live` names the one thing that goes on (`Live`), the first of its list that applies. Its place is the island at the top (`Island::Music` in the
code, since the music was there first), or the pill if that island is off, tucked away, or not alone at the top (`Bar::on_top`). It is never in both.

A new kind needs a variant of `Live`, its rank in `State::live`, and what it looks like in `views/bar.rs`: on its own (`live`), next to the
music (`beside`) and in words (`told`). If it has to have the island to itself, `Live::alone` says so. For something to say once there is no
need for that: `App::notice` takes a picture, two lines and what a click does, and lets a hidden island out.

At the top, outside the bar, the island is always there, or its mark (`Bar::at_top`): what comes and goes is not found by those who do not know of it. With nothing
to tell it shows a few signs (`idle`), and a click opens the same panel whatever it says, except where it asks something. The panel shows the player, and below
it what goes with it. It has sections (`Section`), so that only what belongs together is seen at once; `parts` (`views/home.rs`) says what is in each,
`State::section_first` with which one it opens, and `State::busy` which of the others gets a dot. The tiles there (`views/tiles.rs`) are never left out: one without anything to show says so, and leads to
the setting that changes it. The graphics card is measured for them only while their section is open.

## Reminders

An event of one's own asks when its time comes; `core/remind.rs` decides which one and when. The clock is looked at once a minute anyway, so nothing
else has to run for that, and “in ten minutes” means the full minute after. It stays on show, before the timer, until it is
answered. `App::remind` only notices that it is a new one: it rings (not during focus) and lets a hidden island out for a minute. What waited for
twelve hours is dropped, or a holiday would end with a pile of them. Events from calendars at an address are only announced, as there is no way to tick them off.

The forecast of rain comes from the hours that are fetched for the weather panel. An hour that is not where the clock says it should be means an old
forecast or a town in another time zone, and nothing is said.

## Uninstalling

Windows has a list of apps and a list of uninstallers, and nothing that ties one to the other. `core/removal.rs` does, by the name without its
version, the program the entry shows as its icon, and the folder. A folder that holds several entries proves nothing, and two entries that fit equally
well are none. Then, and for everything without an entry, the menu leads to *Installed apps* in the settings of Windows.

Packages are removed by Windows directly, games by Steam, and the rest by their own uninstaller. Quite a few of those ask nothing, so Smooth does, and
names what the entry says: “Git”, not the “Git Bash” that was clicked. As uninstallers copy themselves elsewhere and end at once, the end of the
process means nothing. An app counts as gone when its entry is, and only then do its pins go.

## Updating

The program only asks GitHub which versions there are (`core/release.rs`), after the start and once a day, and shows it. `atualizar-smooth.cmd` does the rest, when somebody opens it or
presses the button in *Settings → Updates*, with the `curl` and `certutil` of Windows. A script can be read before it is run,
and a second unsigned program that downloads others could not.

- Everything that can fail without a trace comes first: the list of sums, the download, the comparison. Smooth runs on until then.
- `smooth.exe --quit`, then wait until the guard is gone too: by then the Windows taskbar is back. If it does not end, nothing is changed.
- The old program is copied to `smooth.anterior.exe` and `config.toml` to `config.anterior.toml`, because an older version may not understand newer settings.
  The new one is then moved over the old one in one step, so there is always a `smooth.exe`.
- The user says whether it started well. No answer from a program could say that the bar looks right.
- The download gets the mark a browser would leave (`Zone.Identifier`), so Windows checks it as it checks any other. A file that is gone or cannot be read is
  taken as the virus scanner's decision: the script stops, and does not try another way.
- The sum comes from the same place as the program. It finds a broken download, not somebody who can publish in this repository. Publishing is therefore
  only done by hand (`release.yml`), and the job that may write runs nothing from the repository.
- A copy of the script in another folder works on the installed Smooth. Otherwise it would update the downloaded program and then start that.
- `/version X.Y.Z` takes another published version. The settings are kept as `config.X.Y.Z.toml` when a version is left, and a chosen version gets its own back.
- The scripts are not inside the program: one that carries scripts and writes them to the disk looks like what virus scanners search for. The updater
  renews them instead, itself last, each compared with the published sums. The one of 0.5.0 cannot, so a newer one has to be downloaded and opened once;
  until then the settings say so when another version than the newest is chosen (`install::updater`).

`install::refresh` only corrects the version *Installed apps* shows. `.github/update-test.ps1` tries all of this with a stand-in for the program.

## The first start

`shell/first.rs` asks, with a dialog of Windows itself, before anything is hidden: full mode or test mode. It also shows where `restaurar-barra.cmd`
is. Only “full mode” is remembered (`general.full_mode`), so a copy the guard starts again after a crash, or one that starts with Windows, does not
ask. `--try` and `SMOOTH_TEST` never ask.

The guard is the same file as the program. A virus scanner that takes the file ends both at once, and nobody is left to put the taskbar back. That is
what the script is for: it has to work with nothing but what Windows brings, so it must never call `smooth.exe`.

## What is kept, and for how long

`Stash::expire` forgets what is older than `feeds.clipboard_days` and not pinned. One timer waits for the next one to get too old, and looks at the clock
once a day at the most. Login codes are never put on the list. The addresses of calendars open them to whoever has one, so `platform/secret.rs`
seals them with DPAPI. The settings hold only the sealed text, and an address that cannot be sealed is not added. One written into `config.toml` by hand is
sealed at the next start.

## Files

In `%LOCALAPPDATA%\Smooth` (or the folder in `SMOOTH_HOME`):

| | |
|---|---|
| `config.toml` | settings; a wrong value falls back alone, an unreadable file is kept as `config.broken.toml`, the last one of an older version as `config.before.toml` |
| `todos.json`, `events.json`, `stash.json`, `shelf.json`, `screen.json` | your data; of the files on the shelf only the paths |
| `timer.json` | the running timer, so that a restart does not end it |
| `stash` | the pictures that were copied |
| `config.X.Y.Z.toml` | the settings version X.Y.Z had when it was left |
| `config.anterior.toml` | the settings from before the last update, for `voltar-versao.cmd` |
| `spotify.txt` | the sign-in to Spotify, sealed with DPAPI |
| `taskbar.txt` | there only while the taskbar is hidden |
| `iphone.log` | when a paired phone asked for what kind of thing, without contents |
| `claude` | how the computer is doing, for Claude to read; there only while that is switched on |
| `claude.json` | the last plan limits Claude Code reported |
| `crash.txt` | the last panic, if there was one; it is not sent anywhere |

Every file is written next to the old one and then swapped in, so a power cut leaves either the old or the new version.

## Trying things

- `smooth --try` starts beside the taskbar and takes no keys.
- `smooth --render <view> out.png [light] [pt] [scale=1.5] [wall=picture.jpg]` paints one view with made-up data and no window: `bar`, `home`,
  `month`, `notes`, `start`, `search`, `clips`, `clips-pictures`, `shot`, `quick`, `wifi`, `sound`, `weather`, `switcher`, `settings-look`, `widget-ai`, `pill-timer`, `menu-clear`…
- `smooth --render layers <folder> <view>…` takes views apart: the content without the glass, icons on their own, and `layers.json` with where it all goes.
  Views can have a value there, such as `pill-volume:0.4` or `search:timer 10`. Pictures and the film are put together from these.
- `SMOOTH_HOME` is the data folder. Two copies with different folders can run at once.
- `SMOOTH_SCREEN=1` uses that monitor only, counted from 0; `1,2` uses both. `SMOOTH_TEST=1` is for automatic checks: the program takes neither the focus nor the clipboard.
- `cargo run -p smooth-platform --example probe -- <part>` prints what the platform layer sees.

## Left out on purpose

- An assistant to chat with: not before 1.0. It needs keys, a renderer for answers, and a good reason to be in a shell.
- Updates from inside: a shell should not restart in the middle of something, nor trust a download with its own place.
- Replacing Win+Tab and virtual desktops: Windows has no public interface for them.
