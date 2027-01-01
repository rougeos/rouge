# An agent's own desktop

Design for task T1927; nothing here is built. An agent uses the person's own apps on a desktop that the person does not
see, and never disturbs them. That is decided, and not weighed again:
[D437](../../../../decisions/D437-an-agent-uses-the-persons-apps-without-disturbing.md). What an agent may do is
[spec 38](../../../../specs/38-agents-use-apps.md), part e. This page is the compositor's part.

## 1. What a person sees

You ask an agent to find three trains for Friday, and go on writing a letter in the same browser (at first Firefox).

- **Nothing happens on your screen.** The agent opens a window of your browser, signed in as you, on a desktop of its own.
  Your pointer, your keyboard and your windows stay yours.
- **The menu bar shows the agent's name** while it uses one of your apps. One key stops every agent at once.
- **To look, open the agent's app.** It shows the agent's desktop, small and live. The agent does not notice.
- **To step in, zoom until it fills the screen.** Now you are on that desktop and can use it like any other. The agent
  stops and sees nothing, and goes on when you leave.
- **What you type there stays.** When you have left, the agent can read it, a card number too, but no password field.
- **Some things wait for you:** a password, a question of the system, an app with one window. The agent's app says so.
- **At first it can't use** a map, a drawing, something to drag or a button with no name, and can't attach a file itself.
- **When the agent is done, its windows close.** One with something unsaved stays, and the agent's app shows it. A locked
  screen changes nothing. Signing out ends the agent's work.

What it cannot hide: the pages it visited are in your history, and if you quit the browser, its window goes too. **Two
questions are the owner's** (section 9); the lines above on looking and stepping in follow my picks.

## 2. Marks and words

**(R)** read in our source, **(M)** measured in the trial of section 13, **(D)** public documentation, linked there,
**(E)** an estimate. What has no mark is proposed here. **[OS]** is the base system's side. **The service** is the
system's service for agents (T1928). **An act** is one use of a control by an agent. **In sight** and **the row** are the
words of [several-desktops.md](several-desktops.md): a screen has a row of desktops and shows one.

## 3. What it is in the compositor

**A desktop that is in no screen's row.** Its windows are kept as those of any desktop out of sight. Most of it exists:
`placed.rs` keeps the windows out of sight in lists by desktop, and asks no row whether it has that desktop (R).

| | For | Against |
| --- | --- | --- |
| **In no row (taken)** | Swipes, dots and "go to a desktop" look in the rows, so they never find it. No pointer, key or click reaches a window out of sight (R) | What goes through *all* windows still finds them: the table below |
| Last in the row, marked | A visit is free | Each place that reads the row has to leave it out. One that forgets shows it |
| A screen of its own | Room and scale of its own | Every app is told of one more `wl_output`. The pointer can go there (`in_screens`), and it takes one of eight places (`SCREENS_MAX`) (R) |
| A compositor of its own | Nothing shared | A running browser speaks to one compositor, so its second window can't go there (D437) |

- **One for each agent at work,** so that an agent's pictures and window lists never hold another's windows.
- **Its size and scale are the main screen's,** and follow them. The room is as if the bar and the dock were there, so
  nothing moves on a visit. There is always a main screen: the last one is only darkened as it goes (R, `backend.rs`).
- **An app is told** only what any app out of sight is told: no screen, the main screen's scale, `suspended` (section 7).

### Every place that goes through all windows

`Comp::windows()` gives the windows of all desktops. These are its callers, all but the test socket's, and their
neighbors, read on 2026-12-27 (R). "As it is": what it does for a hidden desktop is right for an agent's.

| Place | What it does today | For an agent's window |
| --- | --- | --- |
| **A new window, and coming forward** | | |
| `state.rs`, `map_if_ready` | Puts the window in sight, then moves it out in the same turn | **Change:** asks first whose it is, and puts it straight on its desktop. It is never in the list in sight |
| `activation.rs`, `opens_in_front` | In front if nobody has the keyboard, or if a window of the same app has it | **Change:** never, asked before anything else |
| `placing.rs`, `place` | The next free step among the windows in sight | **Change:** among those of its own desktop |
| `desktops.rs`, `go_along` | A dialog goes to its window's desktop, from another app too | As it is, but for the system's own questions (section 6) |
| `desktops.rs`, `open_where_asked` | To the desktop where the person pressed | **Change:** not asked |
| `dialogs.rs`, `stack`, `raise_group` | Order within one desktop. All other windows are told that they are not active | As it is: an agent's window is never the active one |
| `desktops.rs`, `go_to_window`; `state.rs`, `focus_after_loss` | Go to the window's desktop, or nowhere if that is in no row; the next window in sight | As they are |
| `state.rs`, `focus` | A window out of sight gets no keyboard, and asks for attention | **Change:** no attention. The service is told |
| **What a person counts** | | |
| `apps.rs`, `seen_with` | An app's windows, for the dock and Force Quit, on any desktop | **Change:** counted apart. An app with only an agent's windows is not open in the dock. Force Quit lists it, with the agent's name. The feed has one more state beside "in front" and "in sight", "only an agent has it open", for the memory guard, the updates and the restart |
| `apps.rs`, `apps_told`; `feed.rs`, `asking` | The title of a program's top window; apps that ask for attention | **Change:** never an agent's |
| `feed.rs`, `feed_focused`; `desktops.rs`, `desktops_told` | The window with the keyboard; the main screen's row | As they are |
| **What comes back** | | |
| `restore.rs`, `entries_open`, `restore_window_goes` | Note every window, to open it again after a restart | **Change:** left out |
| `restore.rs`, `record_opened` | "Nothing is done yet" is: no window at all | **Change:** no window of the person's |
| `sessions.rs`, `session_window_leaves` | Keeps a named window's place as it goes | **Change:** not kept, or the person's next window opens where the agent's was |
| **Menus and grabs** | | |
| `scale.rs`, `end_menus_on`, `dismiss_popups` | Close the menus of every window of a screen, out of sight too: at a change of desktop, at the lock | **Change:** leave an agent's menus, or the person's swipe closes them |
| `mode.rs`, `release_input` | Takes the input back from an app and closes the menus of its windows | **Change:** called for one side, it leaves the other's menus and grab |
| `menus.rs`, `popup_grab_allowed` | A menu needs a press, and a window in sight | **Change:** section 5 |
| `state.rs`, `move_request`, `resize_request`; `menus.rs`, `drag_asked` | Need the serial of a press that is held | As they are: there is none |
| **Screens, scale, lookups, frames** | | |
| `scale.rs`, `each_surface`, `lay_out_again`, `refit_to_usable`; `app_scale.rs`, `refresh_factors`; `mode.rs`, `mode_refit`; `scale.rs`, `change_screen`; `backend.rs`, `remove_screen`; `render.rs`, `forget_shown`, `answer_frames`; `state.rs`, `none_active` | Every window is told, or laid out again | As they are |
| `screens.rs`, `window_screen`; `surface_screen`; `state.rs`, `window_for_surface`, `window_of`; `not_answering.rs`, `client_named`; `dialogs.rs`, `holder`, `belongs_to`, `let_go`, `place_over`; `grabs.rs`, `resize_commit`; `sessions.rs`, `session_names`, `name_had_no_more`; `apps.rs`, `apps_ask`, `launch_taken`; `feed.rs`, `feed_is_mapped` | Find one window, its screen, its name or its app | As they are |
| `not_answering.rs`, `stuck_started`, `answered` | All windows of an app that does not answer | As it is: a browser hangs for both. The service is told |
| `render.rs`, `answer_away` | A callback a second | **Change** while a picture is asked for (section 7) |
| `frames.rs`, `frames_prepare` | Prepares the title bars of a screen's pass, in one list | **Change:** a list of its own for a picture |
| `awake.rs`, `keepers_shown` | Only a window in sight keeps the screen on | As it is |

What asks for windows *in sight* never finds an agent's (R): what is under the pointer, `decorations.rs`, `leaving.rs`,
`grips_show.rs`, `carried.rs`, full screen in `mode.rs`, `scanout_check.rs`, each screen's pass.

**Against the next forgotten place:** `windows()` becomes two names, `windows_of_all` and `windows_of_the_person`. A new
caller has to choose. The overview (T801) and an app switcher, not built yet, take the second.

## 4. Which windows are on it

**The start says it.** The service asks the compositor for a token for this agent, and starts the app with it, or hands it
to the app that is open. It is made by the compositor itself, as `press_token` does (R, `activation.rs`), but its record
names the agent's desktop and no press. So it opens nothing in front, whoever shows it. The first rule that fits decides:

| | The new window | Goes to |
| --- | --- | --- |
| 1 | It is a dialog of another window, by its app or by a handle | That window's desktop (R, `go_along`). One of another app over an agent's window is held back (section 6) |
| 2 | It shows an agent's token, once, within 60 s (E: a cold start is slow) | That agent's desktop |
| 3 | It shows a token of the person's press | The person's |
| 4 | No token, and its app was not running before the agent's start | The agent's, until the person first opens that app |
| 5 | No token. An agent acted in this app less than 10 s ago, and the person has pressed nothing in the app since | The agent's |
| 6 | Anything else | The person's, as today |

- **Rule 4** knows the app by its sandbox's name, as `named_for` does (R), or by the process that was started.
- **Rule 5** is "who acted last in this app". The compositor keeps each app's last press (R, `Presses`), and the service
  says when an act begins and ends, also one that the app declares. 10 s is a press's life today (R, `PRESS_LIFE`). **It
  is no rare case:** in all five toolkits, a second window opened after a named press showed no agent's token (M).
- **A token on a window that is already open:** an agent's moves nothing, and the service is told whose window it is.
  **The person's press wins:** when they open an app whose one window the agent has, it comes to them.

**Where rule 5 is wrong,** and what it costs:

| What happens | The window goes to | The harm |
| --- | --- | --- |
| The agent presses "New Window". The person types in the same browser, and then it opens | The person, in front, as any window of the app they are in | A window that they did not ask for. The agent has none |
| The person presses "New Window" a second after the agent's act, or a mail opens a window minutes later | The person | None: it is right |
| The agent's page opens a window after 15 s | The person: in front if they are in that app, else behind, asking for attention | As in the first |
| A calendar opens a reminder 5 s after the agent's act in it | The agent | **The person misses it.** So the service hears of each window that no token explains, and the agent's app shows it at once |

In doubt it is the person's: a window too many can be closed, and a window that nobody sees is not missed. **The agent
learns it** from the act's answer: "a window of this app opened with the person", with no title and no picture. By itself
it may do nothing with that window (D437). It can start again with a token, or ask the person.

- **An app that opens its last windows again.** Those that it names as windows of the person's last session
  (`sessions.rs`) are the person's, and stay out of sight until the person first opens the app.
- **Which starts show their token (M, T1296, `docs/activation.md`).** With the app open, GTK 4, GTK 3 (by the older
  variable: set both), Firefox and Chromium do. Chromium's `--app` doesn't: rule 5. Qt 6 opens a second program, GLFW
  reads none: rule 4.
- **While the person has the app open,** a start may land as a tab in their window, and there is no standard way to ask
  for a new one. So [OS] starts it only where the app's desktop file names the action `new-window`. Else, and in an app
  with one window only, the agent uses what the app declares, or asks for the window. Firefox names it
  ([D](https://github.com/mozilla-firefox/firefox/blob/main/python/mozbuild/mozbuild/repackaging/desktop_file.py)) and
  Chromium too ([D](https://github.com/flathub/org.chromium.Chromium/blob/master/org.chromium.Chromium.desktop)).
  Chromium's takes no page, so there the agent has to type the address (piece 8; not tried). T1928 counts the others.

## 5. How the agent acts there

**No second seat, and no pointer at first.** For an app that declares nothing, D437 says "buttons by name only" (rule 4).
The owner said there too that we "might also want to do it in a way where they can click around without moving the user's
cursor, nor moving the user's input focus". So names come first, with text into a field that has a name, and a pointer is
a later step (below). The compositor is needed for text in Chromium, menus and pictures.

**What works by name in a window that nobody sees (M).** The keyboard was in another window all the time.

| | GTK 4 | GTK 3 | Qt 6 Widgets | Firefox | Chromium |
| --- | --- | --- | --- | --- | --- |
| A button's own action | yes | yes | yes | yes | yes |
| A text set in a field | yes | yes | yes | yes | **no way to** |
| A row of a menu or list box | no: it has no name in the tree | yes, open or not | no: not in the tree. The menu itself opened in some tries only, in sight too | only in a window that has the keyboard | yes, open or not |
| Keys to that one app (below) | no: its field takes no focus by name | yes | yes | yes | yes |

- In sight or not, told `suspended` or not: no difference, but for Firefox's list box.
- **"Done" can come early.** GTK 4 answers at once and does it 0.25 s later, Qt 0.1 s. A second press in that time is
  lost, in sight too. So the service waits for what changed, and not for the answer.

### Text where none can be set

Chromium and Electron give no way to set a field's text (M for Chromium; spec 38), so an agent can't fill in a form there.

- **Keys to that one app (my pick, piece 8).** The compositor tells the app: the keyboard is in this window; the keys; it
  has left. If the person is in another window of that app, also that it is back there. No other app hears of it, and our
  own record of who has the keyboard does not change. Against it: for a moment the app is told something untrue.
- **A second seat,** as for two people at one computer ([D](https://wayland.app/protocols/wayland#wl_seat)): a second
  `wl_seat` with a keyboard, clipboard and menus. Every app would see it (our filter knows interfaces and not objects; R,
  `globals.rs`), and about 90 places in 25 files name the one seat (R). How toolkits cope is not known.

**Tried (M):** the person and the agent typed by turns in two windows of the same app, three turns. The person's text was
whole in all five toolkits, the agent's in Qt, Firefox and Chromium. GTK 3 kept only the last turn (I assume that it
selects all as it gets the focus). **Not tried:** a key held down, an input method, a shortcut or a menu of the person's
at that moment. So in the app that the person types in, it waits for a pause of 2 s (E).

- **Only plain text,** into a field that the service has focused by its name, never a password field. There is no word for
  a shortcut or a single key. A character with no key goes by a keymap for that moment ([text-insert.md](text-insert.md),
  section 13); in Chromium that fails for emoji only.

### Menus

An app's menu asks for a grab. Ours is refused without a press in a window in sight, and that closes the menu at once (R,
`state.rs`, `grab`; [D](https://wayland.app/protocols/xdg-shell#xdg_popup:request:grab); M). **Proposed: a menu that holds
no input.** On an agent's desktop the menu is shown and nothing is grabbed. In the trial it stayed open in GTK 3 and GTK
4. **But it helped to choose a row in none of the five,** so it is a late piece, for our own apps' menus and for pictures.

- **It ends** when its app closes it, at the service's `close-menu`, with its window, when its app hangs, at the stop key.
- **Neither side ends the other's.** It is in no grab and not in our record of the person's (`client_grab`), and
  `end_menus_on`, `dismiss_popups` and `release_input` leave it (section 3).
- **`finish`** (T1592, on its way) finds a menu by the person's grab only, so an agent's goes as its app takes it away. A
  person's goes early when another grab is given, and an agent's is given none. Not known: if an app closes one itself.

### A pointer of its own, later

A map, a drawing, dragging, hovering and a control with no name need one. It would go as the keys do (piece 8): to that
one app's `wl_pointer`, at a place in the window, and ours does not move. **Not tried.** It needs:

- **A picture first,** to know where to press (piece 5), and the surface that is at that place in a window out of sight.
- **The person's pointer left alone** when it is over another window of that app: the app is told that it is back there,
  the cursor that it asks for is not shown, and the agent waits while the person holds a button in that app.
- **No move, resize or drag and drop.** They need a press that our own pointer holds (R, `move_request`, `drag_asked`), so
  an agent's is refused as it is. Dragging inside a window, as on a map, would work.
- **The owner's word:** rule 4 says names only. A place has no name, so nobody can tell what a press there does.

## 6. What must never happen

Each is a check in `headless-check.py` with a test client, first seen red with the fault beside it. Each runs twice: with
the person's window in the same app, and in another.

| Never | What the check looks at | The fault that turns it red |
| --- | --- | --- |
| **Takes the keyboard** | A window opens on the agent's desktop while keys are typed. Every key arrives on the person's side, in order | `opens_in_front` is not told of agents |
| **Comes to the front** | It asks to, with its own token, with none, and right after the person's key in that app. The order in sight and the row stay | Its desktop is put in the row |
| **Is seen for one frame** | No frame of 2 s has a pixel of the window's color, which nothing else has. Also while the row moves | The window goes through the list in sight, and a frame is drawn there |
| **Is in a picture of the screen, the overview, a dock's preview** | The same color, in each as it is built | The picture takes all windows |
| **Shows in the dock, the switcher, the menu bar** | The feed's lines are the same before, during and after, but for the state "only an agent has it open" | `seen_with` counts it |
| **Changes or reads the clipboard** | An act makes the app copy, then paste, while the person's window of that app has the keyboard. The copy stays the person's, and the paste is empty | The rule below is left out |
| **Goes full screen over the person** | It asks to. The scene and the bar stay | `front_fullscreen` takes all windows |
| **Holds the pointer** (in a game too, once T1672 offers it) | It asks for a move, a resize, a drag and a menu with old serials. The pointer has no grab | The serial is not looked at |
| **Keeps the screen on, counts as the person** | It asks to, and acts go on. The screen goes dark on time | `keepers_shown` takes all windows; an act calls `person_input` |
| **Closes the person's menu,** or theirs an agent's | One open on each side. A swipe, the lock and an act each end only their own | `dismiss_popups` takes all windows |
| **Sees what the person does on its desktop** | A visit with typing in it. Each word of section 8 says no, one that is under way too, and nothing is said unasked but that they came | `picture` does not ask who is there |
| **Comes back after a restart** | The record has none of the agent's | `entries_open` takes all windows |

- **The clipboard's rule.** An app may copy while it has the keyboard, and the compositor can't tell which of its windows
  did (R, `pasted.rs`). So while an act is under way, and until the person next presses something in that app, a copy is
  not taken and a paste gets the empty answer. The act's answer says so.
- **Sound is not the compositor's:** a stream belongs to a program, not to a window. An app that only the agent has open
  gets a stream that is not connected [OS], let go when the person opens it. It is no mute: the sound server may remember
  one. **In a browser that both use, the person may hear it.** I know no way but its own mute button.
- **The system's own questions** (an app wants the camera) **and file dialogs** would land over the agent's window, unseen
  by the person and open to the agent. A choice in a file dialog gives the app that file (D239), so it is a permission
  too. The compositor holds both back and tells the service that one waits. It shows when the person comes, or presses it
  in the agent's app. It knows a question by its connection (R, `shell.rs`, `try_spawn`). **That holds as long as every
  question is drawn by a piece that the compositor started,** a rule for the dialog that is not built yet (T1734). It
  knows a file dialog as another app's over that window (R, `is_of_another_app`; Files, D509). Later the service can
  answer that itself, from the agent's own folders [OS].

## 7. Pictures, and what the desktop costs

**While nobody looks we draw nothing:** the windows are in no screen's pass. What is left is the apps' own work.

**Told `suspended` ([D](https://wayland.app/protocols/xdg-shell#xdg_toplevel:enum:state)), but not for a picture.** From a
button pressed by name to the app's new buffer, one run each (M):

- **With a callback a second, as today:** GTK 4 0.26 s, GTK 3 0.09 s, Chromium 0.14 s, Firefox up to 0.93 s, told or not.
  **Qt never while told,** and 4 ms after that is taken back.
- **Not suspended, a callback each 16 ms:** 0.02 s, but for GTK 4 (0.26 s) and Qt (0.1 s), which wait by themselves.
- **At rest and for an act** nothing is lifted. The app's code ran each time, and only Qt stops drawing when told.
- **For a picture** the compositor lifts it, for that one window: no longer `suspended`, 60 callbacks a second. It takes
  the picture once no new buffer has come for 100 ms, or after 1 s. It says `suspended` again 2 s after the last picture,
  so that an agent that looks often does not switch the app on and off (E, all three).
- **For the live picture** (section 9) it stays lifted while that is in sight. **Not looked at:** a film on a page.

**The picture.** The scene code can draw one desktop's windows, for the row's cards (R, `render.rs`, `desktop_half`), and
the test socket draws a scene into a buffer and reads it back (`snapshot`). New are one window alone, and its title bar.

- **Only the service's one connection can ask** (section 8), at most 2 a second for each agent (E). None is sent unasked.
- **One pixel for a point,** no larger than asked. 1200 by 800 is 3.8 MB. It is packed on a thread of its own (piece 5).

**Left out of it, also on that desktop:** a window hidden from captures, by its mark (T1139), its shape filled. A password
field: ours by the same mark, in another maker's app an area that the service names from the tree. A question of the
system over that window (section 6). All else: other windows, the bar, the lock.

**Memory.** A hidden window holds its app's buffers, two or three of its size (E). No picture is kept. A live one holds
the size that it is shown at, 33 MB for a whole screen at 4K ([several-desktops.md](several-desktops.md), section 6).
**Not known:** what ten hold in the card, and an agent's share (Q64).

## 8. The line to the service

**Who may ask.** One program: the piece whose file says `agents = yes`, started by the compositor. That counts only in the
image's folder, `/usr/share/rouge/shell.d`. A file in the machine's folder, which is read too (R, `pieces.rs`), can
neither be this piece nor take its place. It gets one end of a socket pair at its start, as the menu bar gets its feed (R,
`shell.rs`, `feed.rs`). There is no path to connect to, and no agent, environment or app has a way to it. **The form** is
the feed's: a line of JSON each way, a request of 4 KB at most, 64 waiting at most, each answer with its request's number
(E). A line that is not understood ends the right to ask until the next start.

| The service says | The compositor answers |
| --- | --- |
| `desk` *environment's id, name* | A number, the same again for the same id. The marks show the name. Both come from the service, never from the agent |
| `token` *desk* | A token for one start, good once and for 60 s |
| `windows` *desk* | Of each: number, app and instance by its sandbox (the process only where there is none), title, size, whose dialog it is, whether its app answers, whether it is hidden from captures, whether a token explains it |
| `begin` *window, or app for an act that it declares* | Go on; or no: neither this agent's nor given to it, a question waits, the app does not answer |
| `end` | What changed: windows that came, went, or opened with the person; a menu; a copy not taken. After 10 s without it the compositor ends the act and says so (E) |
| `picture` *window or desk, largest size, areas to cover* | A descriptor with the picture, its size, and what was left out |
| `type` *window, text* | Done, or no (section 5) |
| `nudge` *window*, `close-menu` *window*, `close` *window*, `leave` *desk* | Done. The first changes its size by some points. A desktop goes with its last window |

**Unasked it says:** a window came, went, or is now the person's; an app asks to be seen; the person came or left; a
question waits; and **stop**. **It never gives** a title, a number or a picture of a window that is neither on that
desktop nor given by the person, also of an app that both use. **While the person is on that desktop** `token`, `windows`,
`begin`, `picture` and `type` say no, and a picture under way is thrown away. What came and went is told afterwards.

**What we ask of the service [OS]:**

- **Read only its own window's tree.** One browser's tree has the person's windows beside the agent's. The sandbox's
  instance finds the app (the process on the tree's bus is the proxy's), then title and size the window. The size was the
  compositor's in GTK 4, GTK 3, Qt and Firefox, and in Chromium up to 42 points more (M). When two fit, `nudge` shows
  which one follows (not tried). When that fails too, it reads none and says so.
- **Read no tree while the person is on that desktop,** and listen to none of its changes: they carry what is typed.
- Say `begin` before each act, `end` after it, and do nothing when `begin` says no. Give tokens to its own starts only.
- Keep the computer awake while a call is under way, by the ordinary hold against idle (D430). The screen may go dark.

## 9. How the person sees it

**For the owner, question 1: how do you get to see an agent's desktop?** From the agent's app, by zooming on it (D437):

| | What you do and see | For | Against |
| --- | --- | --- | --- |
| **A. A live picture in the agent's app** | A small picture of the desktop, which grows with the agent's window. You can only look | Nothing moves on your screen, and the agent goes on. Several agents side by side | You can't press anything in it |
| **B. A visit** | You press on it, and that desktop comes like any other. A swipe brings you back | You can do there all that you do on a desktop: type a password, finish a form | You leave what you were at. Your keyboard and pointer are there, so the agent has to give way (question 2) |

**My pick: both, as one movement.** A to look; zoomed until it fills the screen, it is B. A comes first, useful alone.

**Question 2: what does the agent do while you are on its desktop?** Looking at the picture never stops it.

| | For | Against |
| --- | --- | --- |
| **It stops when you arrive, and goes on when you leave (my pick)** | One rule, easy to learn. Nothing moves under your hands | You can't watch it from there. The picture is for that |
| It goes on, and stops in a window only while you type or press there | You can help in one window while it works in another. The rule for your own windows (D437) | You both work in the same few windows. A page changes as you read it |

**What it can read of your visit.** While you are there, nothing: no picture, no list of windows, no text. (With the
second answer that holds only for the window that you use, as it goes on in the others.) After you leave, with both
answers: what you typed into an ordinary field is still there, and it can read it. Only password fields are left out.

- **Better than a sentence, as a later step:** a field that you typed in is left out of the tree and of pictures until its
  page or window changes. The compositor knows only the window that got your keys, so the service has to hear which field
  had the focus. About 100 lines, mostly the service's (E; not tried). It ends where the next page shows the number again.
- **How A is drawn.** The agent's app marks a place in its window and names the desktop. The compositor draws it there
  itself, 30 times a second at most (E). The app never has the pixels, and no other app can ask. Windows hidden from
  captures are seen: it is the person's own screen, and no picture leaves it.
- **How B works.** The desktop joins the end of the row while the person is on it, and a swipe reaches it only then. All
  rules of a desktop in sight hold. As they leave, it leaves the row. A window that they opened there goes with them.

## 10. The mark, and the key that stops everything

- **In the menu bar:** a line of the feed names the agents at work and the app that each one uses.
- **On the person's own window,** when they ask for it there, or in the agent mode (D437). They name it by a press on it,
  and the service hears of that window only. The compositor draws the mark outside the app's pixels, so no app can hide or
  copy it. It comes with the first `begin` and stays 2 s after the last act (E). While the person types there, `begin`
  says no until 2 s after their last key or press (E).
- **The key** (which one, and the marks' look, are a design round) is decided in the compositor's `key_input`, before any
  app, as the system keys are (R, `keys.rs`). First the compositor stops by itself: no `begin`, token, text or picture.
  Then it says **stop**, and the service cancels what is under way. If it hangs for 1 s, the compositor starts it anew.
  Acts that an app declares run over a line of their own, which the compositor does not see: that line closes with the
  service, and the app's side takes that as stop (T1952). Windows stay. Behind the lock the key does nothing.

## 11. Beginnings and ends

| | What happens |
| --- | --- |
| **An agent works, and is done** | Its desktop is made with its first window. At the end each window is asked to close, as by its close button. The desktop goes with the last one |
| **Something is unsaved** | The app asks, in a dialog on that desktop, and the window stays. The agent's app says so, and the person goes there. Nothing is ended by force |
| **The person quits the app,** or it crashes | The agent's window goes too. The service is told, and does not start the app again for that task unasked |
| **The screen is locked** | Everything goes on (D437). Questions wait |
| **Another person is in front** | It goes on behind, with that session's smaller share. The card may be used for drawing there (M, T1940) |
| **The computer sleeps all the same** (the lid, a low battery) | Everything stands still. An act that was under way is "not known" after waking |
| **The person signs out** | The agents stop first. Then their windows are asked to close, before the person's. One with something unsaved is shown, with the agent's name, and holds a sign-out that the person chose, as theirs would. When the system ends the session, it does not |
| **The compositor restarts** | All windows are lost, the person's too (spec 34), and the service ends with it. No agent's desktop comes back. When only the service restarts, windows stay, and the new one is told what there is |

## 12. The pieces, in order

Each lands by itself, and until 7 and c are there no agent gets a desktop in a person's image. Lines are estimates,
without the checks (E). Pieces 1 to 5 are driven by the test socket.

| | Piece | Where | Lines | Needs | Its check |
| --- | --- | --- | --- | --- | --- |
| 1 | **A desktop in no row:** made and let go, a window put straight on it. The two names of section 3 | `desktops.rs`, `placed.rs`, `state.rs`, `control.rs`, each caller of `windows()` | 300 | | The several desktops' long random run with an agent's among them. Section 6: keyboard, front, one frame, full screen, pointer, screen on |
| 2 | **What a person counts and gets back** | `apps.rs`, `feed.rs`, `restore.rs`, `sessions.rs` | 200 | 1 | Section 6: dock, restart. The feed, but for its new state, and the record are the same with an agent's windows and without |
| 3 | **Whose window:** the token, the six rules, the person's press on an agent's window | `activation.rs`, `state.rs` | 250 | 1 | Each rule and each wrong case of section 4. `test/toolkits/activation.py` with an agent's token |
| 4 | **Acts:** begin, end, the clipboard's rule | `state.rs`, `pasted.rs` | 150 | 3 | The trial's `away.py`, made a check. Section 6: clipboard, "counts as the person" |
| 5 | **The picture,** with what is left out | `render.rs`, `frames.rs`, `backend.rs` | 300 | 1, T1139's mark | To the pixel the same as the window in sight. A window over it on the person's side, and a marked one, are not in it. At rest no frame and no wake-up |
| 6 | **The line** | new `agents.rs`; `pieces.rs`, `shell.rs` | 400 | 2 to 5; both outside readers have read sections 6 and 8 | A made-up service that sends each word wrongly, too long, too often, and never ends an act. No other client reaches it, and no file in the machine's folder becomes it |
| a | **[OS] Starts** with the agent's token, in the sandbox and by the bus, and only where the app names `new-window` | the service (T1928) | | 6 | Firefox and Chromium from Flathub, open on the person's side: the new window is the agent's |
| b | **[OS] Acts by name,** in its own window's tree only (spec 38, piece 7) | the service | | a; the tree opened to sandboxed apps, which is T1928's question to the owner | Two windows of one browser with the same title and size: it reads its own or none. A form filled in Firefox while the person types there |
| 7 | **The stop key and the marks** | `keys.rs`, `feed.rs`, `decorations.rs`; the bar in `kit/` | 250 | 6, a design round | The key, with a service that hangs. Nothing is done after it |
| c | **[OS] Sound, sleep, signing out** | the service, the session | | b | An unsaved window at a sign-out that the person chose is shown, and nothing is lost. The computer stays awake while an act runs |
| 8 | **Text by keys to one app** | `agents.rs`, `layout.rs` | 200 | 6 | The trial's typing by turns, with a held key, an input method and a menu of the person's. Their text is whole |
| 9 | **The live picture** (question 1, A) | a new protocol, `render.rs`; `kit/` | 400 | 5, the owner's answer | The app has no pixels of it. Another app that asks gets nothing. Out of sight it costs no frame |
| 10 | **The visit** (question 1, B; question 2) | `desktops.rs`, `row.rs`, `swipe.rs` | 250 | 9 | The random run with visits. During one each word of section 8 says no, and the service reads nothing. After it, all of section 6 again |
| 11 | **Menus that hold no input** | `menus.rs`, `mode.rs`, `scale.rs` | 200 | 4 | Section 6: menus. An app of ours, its menu opened and a row chosen by name |
| 12 | **A pointer of its own** (section 5) | `agents.rs`, `pointer.rs`, `render.rs` | 300 | 5, 8, a trial, the owner's word | A map moved and a place pressed in all five toolkits, while the person's pointer works in the same app |

- **If only one thing is built now:** pieces 1 and 2. The overview and the captures need the same two names.

## 13. What was tried, and what is not known

**The trial (M),** 2026-12-27: throwaway code on `kit/t1927-trial`, never for `main`, on hosted arm64 runners, under our
compositor with no screen, drawing on the processor. GTK 4.22.5, GTK 3.24.52, Qt 6.11.3 (Widgets), Firefox 162.0.2,
Chromium 159.0.8154.112. In each a small window of our own, out of sight and in sight, driven by its accessibility tree.

- **Runs:** 52088696867 (185 cases: buttons, texts, pictures, second windows; one try each) and 52090299286 (menus, the
  grab refused and kept; typing by turns; the desktop in no row).
- Asking for a field's focus by name made GTK 3 and Chromium ask to come forward. With the person in the same app that
  stands on their own last key, and it went through while the hidden desktop was in the row. In no row it did not.

**Not tried:** Electron. Apps from Flathub in their sandbox. An app of ours. A graphics card. Two seats. Qt Quick. Long
lists. A real page, with a film or a sign-in. How often an app opens a window without a token.
