# Who gets the keyboard: activation tokens (T511)

**The design. The first part is being built** (below, "In two parts"). What is decided is D225, point 4 (the
owner): a window that opens without the person having asked for it opens without the keyboard and asks for
attention. It never takes the keyboard from where the person is typing. Everything else here is proposed.

Today every new window takes the keyboard when it opens, and an app that is already running has no way to
come forward. The protocol for both is `xdg-activation-v1`.

**(R)** marks what was read in the source or a public document. **(M)** marks what was measured. The rest is
design.

## The rule

**A token stands for the person's last press. It is good while that press is still the last one.**

A press is a key or a mouse button going down. A touch counts the same way once the compositor has touch.

- A modifier alone is not a press. Neither is a movement, a scroll or a release.
- A system key the compositor keeps (volume, brightness) is not one either, unless it gives the keyboard to
  another window.
- A press on a window's frame or on the desktop is one. It goes to no client, so it gives no token and ends
  those made before it.

This one rule gives "recent", "used once" and "void after input elsewhere". The compositor numbers the
presses and keeps the last one: its number, its client, its time, and whether it was used.

### When a token is good

All of these are judged when the token is used:

1. **The request named the press.** Its serial is one of a key or button event the compositor sent to that
   same client, from the last press on.
   - The press's own release counts, because a button acts when it is let go.
   - A release whose press is forgotten (the way out, Ctrl+Cmd) does not.
   - The serial of a focus event (`enter`) does not.
2. **That press is still the last one.**
3. **It was not used.** One press brings one window forward, however many tokens were made from it.
4. **The press is at most 10 s old.**
5. **The screen is not locked,** and was not locked since. (There is no lock yet.)

A client that does not answer (the stuck mark) gets no good token, as it gets no popup grab today.

### What every other request gets

The same answer, a token of the same form, which opens nothing. The client is told nothing about it, and the
protocol says so too **(R)**.

Such a token is remembered for 60 s all the same. A window activated with it is marked as asking for
attention, and nothing else happens.

### Secrecy

- The text is 32 random letters and digits from a generator made for secrets (about 190 bits) **(R)**.
- It is never written to a log, at any level. The library's type prints its text in a debug line **(R)**, so
  we never format it. The log says "a token", its press's number and the reason for a refusal.
- It is handed on in an environment or a bus message, never in a command line, which every user can read.
- Whoever holds the text can use it. What it is worth is one window coming forward, within 10 s, if the
  person has pressed nothing since.

## What a good token does

- **For a window that is open:** it is raised and gets the keyboard. A minimized one is shown again (once
  minimizing exists). If a dialog holds it (T664), the dialog comes forward.
- **For a window not yet shown:** the consent stays with the window. When the window first appears, rules 2
  to 5 are judged again. If they hold it takes the keyboard, and otherwise it opens as an unasked one.
- **While a menu or a move holds the input:** it waits for that to end, and is then judged again.
- **While a layer surface holds the keyboard** (the launcher): the window is raised, and gets the keyboard
  when the layer lets it go, as today.
- **While a button is held:** it waits for the release. A press on a window behind raises that window at the
  release (D213), and the window it asked for then comes over it. So a link pressed in a window behind never ends
  with the browser covered.

## What a window without one does

It opens at its usual place, **directly under the window that has the keyboard**, and asks for attention.

It is not put on top without the keyboard, for two reasons:

- It would cover what the person is typing.
- A click meant for what was there would reach the new window. The first click goes to the app (D213).

An open window that asks to come forward without a good token stays where it is and is marked.

### Asking for attention, with no dock yet

- The compositor keeps one mark for each window. It ends when the window gets the keyboard or closes.
- The shell's feed gets a new key: `{"attention":[{"app_id":"…"}]}`. A piece that does not know the key
  ignores it **(R)**. The strip can then mark the app's icon, and later the dock.
- The control socket says it for the checks.
- There is no sound and no banner. A mark says no more than "this window asks", and an app can only mark its
  own windows.

**A gap to know about:** under a maximized window, an unasked window cannot be seen at all until the strip
draws the mark. The look of the mark is a visual change, so it is the owner's design round. The two should
land close together.

### Who takes the keyboard without a token

| The window | Takes the keyboard |
| --- | --- |
| Any, when nothing has the keyboard (the first window, after a press on the desktop) | yes |
| A new window or dialog of the client that has the keyboard | yes, as today |
| A dialog whose parent is another app's window, and the parent has the keyboard (the file dialog, T625) | yes, unless the person is typing there. Then it opens above its parent, with the mark |
| The same, and the parent does not have the keyboard | no. It opens above its parent, with the mark |
| A popup | as today: only by its grab, with a press of its own |
| Any, while a layer surface holds the keyboard | no, as today |
| Any, while the screen is locked | never |

**Typing** is two or more plain keys in the parent within the last second. A modifier does not count, and a
shortcut sets the count to zero. The compositor keeps the count and the time, never which keys. This was
agreed with the file dialogs' design (`kit/docs/proposals/file-dialogs.md`, section 7).

Return sets the count to zero too, because it asks for something, as a shortcut does. Otherwise a command typed
in a palette and sent with Return would open its dialog without the keyboard. The cost, accepted: in running
text, a dialog that appears after a Return and before two more letters takes the keyboard.

The client's own windows do not get the typing test. Someone who presses Ctrl+N and types on at once would
end up in the old window.

## The values

All three are to be tuned, and are in one place in the code.

| Value | Proposed | Why |
| --- | --- | --- |
| How long a press counts | 10 s | See below |
| Typing | 2 plain keys in 1 s | Agreed with T625 |
| Tokens kept for each client | 16, the oldest dropped first | A client cannot fill the memory, or push out another's |

**10 s is more than the "few seconds" T511 asks for** (accepted by the kit coordinator). The next press ends
a token anyway, so the age only matters for someone who waits and touches nothing. For them a slow start
should still end with the keyboard in the new window. A first start takes about 0.8 s on the image in a
virtual machine (D225), and Firefox takes 3 s to show a window on the build machine **(M,**
`toolkits.md`**)**. A slow disk takes longer.

## Who asks for the token when something is launched

Whoever got the press.

| Who | How |
| --- | --- |
| The strip, later the dock | A layer surface with no keyboard. The press on it is recorded as its own **(R)**. It asks at the press and puts the token in the launch |
| The launcher | It asks at Return, before it closes. Its serials are forgotten when the keyboard leaves it **(R)** |
| The menu bar | It asks at the press on the item, and sends the token with the command. Until then an app's own new window is covered by the second row of the table above |
| A notification's button | The notification server got the press. It sends the token in the interface's `ActivationToken` signal, before `ActionInvoked` **(R)** |
| An app that opens a file or a link | The app. The portal's `OpenURI` takes it as `activation_token`, since version 4 **(R)** |
| One of our apps opening a second window | The app. Today each window is a process of its own, so a client of its own |
| A shortcut the compositor keeps | The compositor makes the token and sends it in the feed's key line. No such key launches anything today |
| The session, restoring apps (T426) | Nobody: no press, no token, no keyboard |

### What our own side must change

- **The renderer needs no change (R).** It names the last press or release of an ordinary window, and the last
  press or key of a layer surface. It has a call that gives a layer surface a token for a program it starts, and
  one that activates a window with a token handed to it. At its first window it reads `XDG_ACTIVATION_TOKEN` and
  removes it from the environment, as the protocol asks, so that what it starts does not inherit it.
- **The framework drops the token it is handed** (`take_token` in `launches.rs`) **(R)**. It must activate the
  window with it.
- **One call in the framework** gives the environment a started program needs for this, from a layer surface
  (the strip, the launcher). An app's author does not handle the token itself. An ordinary window that starts a
  program has no such call in the renderer yet: it is needed when one of our apps does.
- **The strip** starts apps through the image's `rouge-dev-app`, which must pass `XDG_ACTIVATION_TOKEN` on by
  its name alone. That file is under `os/`, so it is the OS coordinator's change.

## Other toolkits

**Measured** under our compositor with `test/toolkits/activation.py` (Fedora 44's packages, aarch64). Each was
started for a press in another app's window, then the same command again while it was open.

| Toolkit | Started with a token | A second start, handed to the open app | Started without one |
| --- | --- | --- | --- |
| GTK 4.22.5 | uses it | uses it | asks for its own, naming an input event, and uses that |
| Qt 6.11.3 (Widgets) | uses it | (has none of its own) | asks for its own with no event, and uses that |
| Firefox 162 | uses it | uses it | asks for its own, and uses that |
| Chromium 159 (`--app`) | uses it | **does not:** the open process asks for its own | asks for its own, and uses that |

- Each that uses the token does so before its window's first buffer. The window opens in front at once, never
  behind for a moment.
- A token an app asks for itself, for a press that went elsewhere, opens nothing. Its window gets the mark.
- From the start to the window: 69 to 720 ms.
- Electron was not run. It is on Wayland by default since [38.2](https://electronjs.org/blog/tech-talk-wayland)
  and uses the token it was started with
  ([change](https://ayakael.net/mirrors/electron/commit/c9c8f5b3a3038d3ed8bbe8e4533396df64ee1231)).

**Open: Chromium's second start.** Someone who presses the browser's icon while it is open would get the new
window behind, with the mark.

**The shape of an answer** (the kit coordinator's; for the second landing, if the figures ask for it). What
counts is the launch the shell made, not the client's word:

- A piece of the shell names the app X it starts when it asks for the token (`set_app_id`, part of the
  protocol). Only a name given by one of the shell's own clients counts.
- While that token is good and not spent, the first new window of app id X may spend it. Then it is gone.

**How is a client that only claims X's id told apart?**

- **A sandboxed client:** by the id its sandbox gave, once the compositor knows it (T609). The app id the
  client sets is not looked at, so an app sandboxed as Y never takes X's place.
- **A client with no sandbox:** it cannot be told apart for certain. Our launches put each app in a unit named
  after its id, which the compositor could read from the client's process. That stops a mistake, not an attack:
  a program of the same person can start a unit of any name.
- **Proposed, to narrow it:** the rule holds only for a client that already had a window of app id X when the
  press came. That is Chromium's case. A fresh start hands its token in, in all four toolkits, and needs no
  such rule. To take X's place, a program would have to show itself as X beforehand.

**What is lost if it is not told apart?** One window, once, for one press on X's icon:

- The other program's window opens in front with the keyboard, where the person expects X's. It could look like
  X and ask for a password. X's own window then opens behind, with the mark.
- It must open its window after the press and before X's, which took 0.1 s in Chromium's case. No client is told
  of another's press. A program with no sandbox can see X's second start among the processes; a sandboxed one
  cannot.
- It ends with the person's next press, and never happens while they type.

**An app started from a terminal** opens under the terminal, with the mark, and the keyboard stays in the
terminal. A shell does not make tokens, and the compositor cannot tell a program the person just started from
one that started itself. This is the visible cost of D225's point 4, for people who work in a terminal.

**X11 apps.** There is no Xwayland in the compositor yet. When there is:

- All X11 apps reach us as one client. So an X11 app can take the keyboard from another X11 app, and we cannot
  prevent it well: the time of the last input, by which X11 judges this, is the app's own claim **(R)**.
- Between X11 and the rest, the rules hold. A startup id that is one of our tokens is taken as one. A request
  to come forward without it gives the mark.

## For the table of globals (T609)

`xdg_activation_v1`: offered to every client, sandboxed ones included. Safe only with the rules above. Without
a press of its own a client gets a token that opens nothing, and is not told so. The most it can cause is a
mark on its own window. It learns nothing about other clients.

The global comes with step 2. Its commit is told to the OS coordinator, for the image test's list (T611).

## In two parts

Today every start gives the keyboard. If windows without a token lost it before our own starts carry one,
every app started from the strip would open behind the current window. So:

1. **Tokens are given and honored.** An open app comes forward, and a press in the strip works. A new window
   without a token still takes the keyboard, as today. An open window that asks with a token that opens nothing
   gets its mark.
2. **The rule for windows without a token,** once the strip, the launcher and the image's opener pass tokens, and
   GTK, Qt, Firefox and Chromium are measured. The feed's `attention` key comes with it.

## What the library gives, and what is ours

Smithay's `xdg_activation`, at our pin **(R)**:

- **It gives** the two protocol objects and their errors, the random text, a store of tokens (client, serial,
  surface, app id, time, and data of ours), and a call when a token is made and when a known one is used.
- **It does not** judge anything, end a token after its use, let it age, or limit how many there are. A token
  it does not know is ignored without a call. That is why refused tokens stay in the store, marked as opening
  nothing: it is the only way to hear that a window asks for attention.
- **Ours:** all of the rule, in one pure function (the last press, the request and the time in, a verdict with
  its reason out), what follows from it, the limits, the mark and the log.

`recent_input`, which judges popup grabs, stays as it is: presses only, and only its own rule.

## Type-ahead (T455)

Keys typed between a launch and its window go to the old window today, and here they also end the token. So
someone who presses Return in the launcher and types at once keeps typing in the old window. T455 would hold
those keys for the new window. A key that is held has gone nowhere, so it would not end the token.

## The checks

Unit tests on the pure function, one for each line below. The same under the headless compositor, with two
clients and input through the control socket. Each is seen to fail first.

**A token that works**

1. From a press, for another client's open window: raised, with the keyboard.
2. From the press's release.
3. From a key.
4. From a layer surface with no keyboard (the strip's case).
5. For a window not yet shown: it opens with the keyboard.
6. Used while a menu is open: applied when the menu ends.
7. Used while a layer surface holds the keyboard: the window gets it afterwards.
8. From a press on a window behind: nothing until the release, then the asked window over the pressed one.
9. A modifier, a scroll or a movement in between does not end it.

**A token that must be refused** (each: the keyboard and the order of the windows unchanged, a mark set)

10. No serial.
11. A made-up serial.
12. Another client's serial.
13. The serial of an `enter`.
14. A release after the way out.
15. A second use, and a second token from the same press.
16. A later key in any client, the asking one included.
17. A later press on another client, on a frame, on the desktop.
18. A press older than 10 s (the check sets a shorter time).
19. From a client that does not answer.
20. A text the compositor never gave: nothing happens, and there is no mark.

**A window with no token**

21. Opens under the focused window. The keys typed meanwhile all reach the old one.
22. Each row of the table of exceptions.
23. Typing: one key, two keys, a shortcut, Return, Return and then one letter, a modifier, and the second gone by.
24. The mark ends with the keyboard, and with the window.

**Limits and secrecy**

25. The refused request's answer has the same form as the good one's.
26. 1,000 tokens from one client: 16 are kept, and another client's token still works.
27. The log at its most detailed holds none of the tokens the check was given.

**The whole way**

28. A press in the strip on an app already open brings it forward. This is the case that
    started this work. With a bar and an app of the framework's own: kit's part `launch-token`. In the image it
    needs the `os/` change.
29. GTK, Qt, Firefox and Chromium, each started with a token and without, in `test/toolkits`.
