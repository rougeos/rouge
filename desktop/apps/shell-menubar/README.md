# The menu bar

A part of the desktop's one program (T430; `desktop/apps/shell`, T809): the black band along the top of
the screen. The compositor starts that program from its piece file (`kit/docs/shell-surfaces.md`),
and `src/menuBar.tsx` is what it mounts. What the bar shows is in
`src/topBar.tsx`; the middle of the bar, the overlay of a system change, in `src/barCenter.tsx`
(T555, the design settled in T194), with its rules in `src/useCenterRules.ts` and what tells them
of changes in `src/useBarCenter.ts`. Its checks are `test/menubar.py`; its canvas entries are in `src/topBar.canvas.tsx`.

**Apps that do not answer** (T662; `kit/docs/proposals/app-states.md`, "The menu bar") have one button before what
stands at the bar's end, with their icons side by side and a menu with a section for each (`src/stuckAppsItem.tsx`,
`src/useStuckApps.ts`). The name and menu titles of the one in front are gray and take no press, and a menu of theirs
that was open closes. Its check is `test/not_answering.py`, its canvas entries are in `src/stuckApps.canvas.tsx`.

The middle shows Caps Lock, from the compositor's feed, and the default sound output's volume and
mute, from the system's values (`@rouge-kit/system`, `sound.output`), after their keys. It also
shows the display's brightness and the keyboard's light after their keys: each key asks the power
service (`com.rougeos.Power`) for a step, and the pill shows the level it answers. A change that no
key made (a slider on screen, an app) shows nothing, of the volume as of the lights. The
volume keys reach the bar on the feed (its piece file says `keys = system`), and the bar sets the
volume through the system's write; the pill shows the value read back, never the one asked. So the
bar needs the system helper (`desktop/system`), found as `packages/system/README.md` says. In the
workflow the build job builds it and hands it to the checks beside the native module; elsewhere
the checks' part builds it where cargo is (`kit/docs/ci.md`). Without it the volume stays unknown
and the keys do nothing.

What plays is in the middle too (step 3): the player the system shows (`player.current`; one
player, no chooser), as an item in the bar that grows into its panel under the pointer, with
previous, play or pause and next; the media keys press the same player. A press on the panel's picture or its title and artist brings the
playing app's window forward, or starts it, as its icon in the dock does (T2913); where the system does
not know the app they are no button. A press or a drag on the
panel's line goes to that place in the track, where the player can. The
line is then a slider for assistive technology, by its name. The keyboard does not get to it: the
bar never takes the keyboard (Control-Escape lends it only to open the system menu, or over an app in
full screen the app's), and the panel
stands under the pointer and is no menu. The item stays while the
pill shows; the panel and the pill are never out together: a change while the panel is out takes
its place, in the same shape, and the panel comes back after it if the pointer has stayed
(`src/useCenterRules.ts`). Beside the title, four small bars move with what the computer plays, low frequencies to high
(T1614): the sound helper's `sound.levels.4`, about 23 readings a second, the bars stepping to
each with nothing drawn in between (`src/useNowPlayingLevels.ts`). They are dots while paused or muted, and the design's still
bars with Reduce Motion, while the screen is locked and while there are no numbers. The sound is
recorded only while the bars can be seen to move: a song playing, its item in the bar (not the
panel or the new-song moment), the screen unlocked, motion not reduced, the output not muted. Under
a full-screen window the bar cannot know it is covered, and goes on. The numbers are written to no
log. The design is the prototype's (T313, T194) with the owner's changes
since; where the real data differs (no picture from the player yet, a stream's
unknown length, no artist, a button the player cannot use) the canvas entry "Menu bar: now
playing, real data" puts the two side by side.

What the bar never shows: a write that waits (the volume, a press on the player), one refused,
one unavailable (a tool or a player that does not answer within the helper's bound, 2 s), one
superseded, and nothing of a refusal's words. The pill and the panel show only what is read back.

While a game runs that has game mode, or has had it, the status begins with its sign (T1961;
`src/gameStatus.tsx`): faint while the mode is off, and with one row in its menu, the game, to turn the mode off for it and
on again. What the mode is and when it is on is the compositor's (`desktop/compositor/README.md`, "Game mode").

Before the status there is a dot for each of the screen's desktops while there are several (T629), from
the compositor's feed; a press on one goes there.

## The menus of the app in front

After the app's name stand the titles of its window's menus (D80, T2369; `src/appMenus.tsx`, `src/useAppMenus.ts`),
those that an app of ours gives to `useCommandRegistry`, in a sandbox or not (D489, T2981). They are read by a program of their own, and what is chosen runs in
the window it was shown for or nowhere: [the design](../../../kit/docs/proposals/app-commands-on-the-desktop.md), and
`@rouge-kit/shell-app-menus`. An app without menus has its name alone, and so has an app in a
sandbox whose package may not see the desktop's reader (the design, "Who may ask an app"), and most apps that are not ours (T2300).

A menu's rows are asked for as it opens. The title is lit at once and the menu comes with its rows, a few milliseconds
later. One that takes longer than 100 ms says "Loading…", and "Not Answering" if the app does not answer in a second.
From the system menu the arrows go on to them. The check is `test/app_menus.py`, with an app of its own and with Files; the canvas entry
is "Menu bar: the app's menus".

Where the bar is short of room the app's name is cut first, then the last titles. They have no other place yet, and go
under what plays in the middle.

## The icons of apps

An app from the store that shows a status icon has it at the start of the status (T2301;
`src/appStatusItems.tsx`), on a tile of the bar's own, so that none can be taken for one of the system's.
The system's helper says which there are (`statusIcons.items`; `desktop/system/README.md`), whose each is by
the app's sandbox, and never by what the app says. One that is "Passive" is not drawn. Its check is
`test/appIcons.py`; its canvas entries are in `src/appStatusItems.canvas.tsx`.

A press opens a menu with the app's name, Open and Quit, then the app's own rows. None needs anything of the
app. Open starts it, as the dock does. Quit asks an app that has a window to close it, as the dock does, so
that it can still ask about what is not saved; one with no window is ended: the service manager stops every
start of it, and kills what is left after 2 s. Force Quit is its row while Option is held.

Some apps only close their windows at that and go on in their icon. So once every window of one that was
asked has gone, with no question open, and it still runs 5 s later, it is asked to end as a program is
(SIGTERM) and never killed for it. Where the compositor says that a window stays (the person said no to the
app's question, say), or one comes back, or the person chooses Open, that is given up.

Where a row at the top of the app's own menu says that it quits (`Quit`, `Exit`, `Quit <name>` and so on, whole,
in the languages we ship), there is no Quit of ours. In doubt ours stays.

Force Quit takes Quit's place, so that no app can keep a person from ending it:

- the compositor says that the app hangs, or its menu is silent (at this opening, or the last);
- it was asked to end and goes on 10 s later, or the service manager could not end it, which the heading says.

A Quit of the app's own that was chosen and has not ended it 5 s later is not relied on again: ours is there.

The row is decided as the menu is first drawn and stays until it closes: rows that come later move and take
away nothing.

Eight are drawn, the newest first. Where there are more, an item before them says how many, and its menu has
them by their apps' names, each with the icon's own title, cut short, at the row's end: one picked there comes into the bar, in the first place, and the oldest that
had one goes into the menu. The helper takes 4 icons of an app, and 32 in all.

## How the person types

A person with a typing method (Korean; T1922) or a second layout (T2485) has an item for it before Bluetooth
(`src/typingStatus.tsx`): two or three letters of the layout, or the method's own letter, and on a press all of
them with a check on the one that is on. Two layouts of one code have their number behind it (US₁, US₂). The compositor says which there are and which is on (`typing` on the feed;
[shell-surfaces.md](../../../kit/docs/shell-surfaces.md)), so the item is true whichever way it was changed. A layout's
name comes in English, and is shown in the bar's language where the system has a translation
(`keyboardLayouts` of `@rouge-kit/system`). It is dimmed while the keys type plain letters all the same.
Everyone else has no such item. Its check is `test/typing_item.py`; its canvas entries are in
`src/typing.canvas.tsx`.

## Known limits

- Reduced motion: the level bars are still; the overlay's pill does not read the setting, so the overlay's pill grows as it always does, and what changes is only what the renderer does
  to moves under reduced motion; the prototype's own reduced form, a fade at its place, is not
  built.
- With no sound service, no output, or the volume not known yet, the volume keys do nothing
  visible: the prototype has no form for it. With no player shown, the media keys do nothing.
- The song's own picture (T677) is the one the system gives (`player.artwork`): the bar makes no
  network request and decodes no file a player names. A song with none, and every song until its
  picture has come, has a gradient picked by a hash of its title and artist. A web address is not
  followed yet (kit/docs/proposals/now-playing-artwork.md, step 2). Where the system knows no length or no position (T610: a stream, a
  player that does not say), the panel's lower row says the player's name.
- The panel's line takes no press in the running bar yet (T555): the system's player has no way to
  ask for a place in the track, so `canSeek` is false there and the line only shows where the track
  is. The canvas has it.
- A held volume key at the real tool's speed is not yet seen on real hardware. The checks hold one
  with the stand-in tool (30 to 60 ms a write, about a key's repeat: every step written and shown
  in order) and with half-second writes (the waiting steps replaced by the last, the words never
  going back). At the real 4 to 6 ms a write, each write should end long before the next repeat,
  one step shown a repeat: that is inferred, and is looked at in the laptop's trial.
- The surface's clear part is cheap enough (T555, T573; `test/frame_cost.py`, run by hand, since a
  timing figure on a shared runner proves nothing). A first reading on 2026-12-22 gave 3.4 ms a
  frame more for this 126 pt surface than for a 28 pt one on the CPU painter, at 2560 by 1600 and
  1.75 with a window moving under the bar's clear part. It was one round, and it was the day:
  five interleaved rounds the same evening gave medians of 5.03 ms for both (the rounds of either
  scatter by 1 to 2 ms), 0.30 against 0.57 ms for a frame redrawn whole with no window, and
  nothing on the GPU painter. So the compositor is not told which part of the surface is drawn:
  that work (T573) was built, measured and left on its branch, where it saved about half a
  millisecond on the bar's own frames on the CPU painter and cost about 0.8 ms on the GPU one.
  A later piece with a much larger clear margin measures again before it assumes either.
- The first pill after an empty shader cache is late (T577): the graphics driver compiles the
  pipeline of the content's blur at its first use, about 0.7 s of one core on the remote machine
  with software rendering (black on screen 0.75 to 0.8 s after the change, against about 0.2 s),
  and more on a hosted runner, whose cache is empty at every run. Every later process pays about
  70 ms once, at its first blur, even from the cache. The renderer's own warm-up of effects is
  refused on a software adapter, so T577 adds an opt-in to the renderer and names the effects the
  library draws. Until then `menubar.caps-lock-pill.on-time` is KNOWN where the cache is empty.
