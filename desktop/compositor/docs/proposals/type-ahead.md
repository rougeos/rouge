# Typing before the window is there

A proposal for task T455. Its first landing is built: the keyboard for nobody, and what is typed
dropped (`src/opening.rs`). Keeping the keys for the window is not.

Claims are marked **(M)** measured in section 7, **(D)** read in a public document in December 2026,
**(R)** read in our source or the library's, **(E)** a judgement, not tried.

## 1. In short

Someone opens the launcher, types "term", presses Return and types on at once. Today those letters go
to the window they were in before. They also end the launch's claim to the keyboard
([activation.md](../activation.md)), so with the second part of that work the terminal would open
behind it.

**The proposal:** after a press in the launcher or the dock that opens an app, the keyboard belongs to
no window until the app's window is there, for 5 s at most. What is typed meanwhile is kept, and goes
to that window with its first picture. If no window comes in time, what was typed is dropped and the
keyboard goes back.

- **Only the shell starts this:** the launcher, the strip, later the dock. Never an app, and never a
  command typed in a terminal.
- **Kept keys go to one window:** the one that holds the press's token. Never to another, and never to
  a prompt of the system's.
- **It works with real programs (M).** Text typed while they started came whole, 8 times of 8, in GTK 3, GTK 4, Qt 6, a
  terminal, Firefox, Chromium and an app of ours. Electron lost it 3 times of 8 at the window's first picture and
  never from 100 ms after it.

## 2. What starts it

**A good token, asked for by the shell for a press on one of its own surfaces.** The shell's programs
have connections of their own **(R)**, so the compositor knows them without believing anything a client
says.

| The press | Starts it | Why |
| --- | --- | --- |
| Return, or a click, in the launcher | yes | The person said where they are going |
| A click on an app in the strip or the dock | yes | The same. The hand then moves to the keys |
| A key of the compositor's that opens an app (none today) | yes | The same |
| A link or a file opened from an app | no | See below |
| A command typed in a terminal | no | What follows Return is usually the next command |
| A notification's button | no | It may open nothing |
| Apps restored at sign-in | no | No press, no token |

**Why not every token.** Any app may ask for a token for each key it is sent. If that started a hold, an
app could stop its own typing for 5 s at a time, or have the next words typed in it delivered to
another program's window. An app that is open and in front gets its keys as today, and a key typed
after its request ends the token, as today.

It starts when the token is made. The launcher asks for it in its handler of Return, before it closes.
A key typed between the token and the closing counts already as typed for the app, though the panel is
still there. One typed between Return and the token goes to the launcher, and is lost.
If the launcher has read it by the time it asks, the token names that key: the hold begins, and counts as
typed for already. If it is still on its way, the token names a press that is over: nothing is held then, and
what follows goes to the window behind. That gap is an app's answer to one key, under 10 ms on an idle machine
([held-input.md](../../../../kit/docs/proposals/held-input.md)), and a person's next key comes later
**(E)**.

## 3. While it lasts

- **No window has the keyboard.** The launcher lets it go, and it does not go back to the window behind.
  That window is drawn as not active, with no caret, so the screen says that typing does not go there.
- This also takes away a flash. Today that window becomes active when the launcher closes, and stops
  being active when the new one opens.
- **What is kept:** every key's press and release, modifiers included, in order. Each keeps the
  modifiers it was typed with.
- **A kept key is no press** for the rule of tokens: it has gone nowhere. So it does not end the token.
- **Other windows that open meanwhile** do not take the keyboard. Only the window with this token does.
- The pointer works as always.

**Two keys are special, because nobody sees yet what they act on:**

- **Escape** ends it: the kept keys are dropped, Escape too, and the keyboard goes back.
- **Return, Enter or Space before any other key** is dropped. A second tap on Return must not press the
  first button of a window that nobody has seen. After a letter they are kept, since "ls" and Return is
  what this is for.

**The compositor's own keys** act at once and are not kept. Volume and brightness change nothing here.
One that takes the person elsewhere (another virtual terminal, the launcher again, later the switch
between apps) ends it.

## 4. How it ends

| What happens | The kept keys | The keyboard |
| --- | --- | --- |
| The window with the token has its first picture | go to it, right behind the keyboard | to it |
| The app was open, and its window is brought forward with the token | the same | to it |
| 5 s are over | dropped | back to the window that had it |
| Escape | dropped | back |
| A mouse button goes down anywhere | dropped | where that press puts it |
| The launcher opens again | dropped | to the launcher |
| A prompt of the system's takes the keyboard (a permission, a password) | dropped | to the prompt |
| The screen locks, the machine sleeps, another virtual terminal | dropped | as today |
| The launcher or the dock ends | stay | none, until one of the others |
| The window that had the keyboard closes | stay | none. If it goes back, to the window on top |

**Dropped means dropped.** They are never given to the window behind. Nobody watching sees where they
would land, and a Return or a Delete among them could do harm there. The emoji picker follows the same
rule (T876).

**After the 5 s** the token is as good as before, for the rest of its 10 s. If the person types nothing
more, the slow app's window still takes the keyboard when it comes. If they type, that goes to the
window behind and ends the token, as today.

**The app's window comes in two steps** in some programs: a splash first, then the real window. The splash
has the token, so it gets the keys, and they are lost there. Nothing tells the two apart for certain.

### The rules, as built

- **Who had the keyboard is noted once,** as the app is started: whether somebody had it, and which
  window. Somebody had it, also once that window is gone, or if it went under the launcher or a menu.
- **It is given back** to that window if it is on the screen, else to the next one. If nobody had it,
  as after a press on the desktop, nobody gets it back; nor does closing the launcher give it to anyone.
- **A window that nobody asked for** takes the keyboard meanwhile only if nobody had it. That the window
  that had it is gone is no reason.
- **A modal dialog** that opens meanwhile over the window behind does not take the keyboard either, whichever
  app it is of. Once the keyboard is given back, the dialog has it in that window's place. Nothing is raised.
- **Giving it back ends no press.** An app slower than the 5 s still comes forward by its token, if nothing
  was pressed since.
- **It counts from the token.** Under a prompt of the system's a token starts nothing. A menu of the
  launcher's own is the launcher.
- **After a menu,** whatever it was of, nobody has the keyboard: neither a window nor the surface of the
  shell that the menu hangs from.
- **One press starts it once.** Another token for the same press starts nothing, however it ended, and
  none does later than the 5 s after its press.
- **A press of a button** acts on what the person saw under the pointer, and ends it then. The window that
  had the keyboard gets it back only if the press gave it to nobody and was not on the desktop. It stays
  where it stands, under its dialogs: a dialog of its own that opened meanwhile is over it, as always.
- **An app that does not open:** the launcher may ask for its panel, to say so. It names the opening that
  the app was started at, and asks only once the feed has said that the panel is closed. The feed and the
  display's connection are two, and which is read first is not said. The panel comes with its next
  picture, or a moment later without one. It does not come once something was typed.

## 5. The 5 s

**5 s is proposed**, to be tuned. It is counted from the press.

| The program, from its start to its window **(M)** | Medians, ms | Slowest, ms | Starts |
| --- | --- | --- | --- |
| A terminal | 21 to 24 | 38 | 24 |
| Qt 6 (small) | 55 to 64 | 441 | 24 |
| An app of ours | 106 to 112 | 262 | 24 |
| GTK 3 (small) | 164 to 210 | 423 | 24 |
| Electron | 258 to 520 | 1,041 | 48 |
| GTK 4 (small) | 296 to 308 | 795 | 24 |
| Chromium, open already: a new window | 320 to 332 | 572 | 16 |
| Chromium | 518 to 552 | 989 | 24 |
| Firefox, open already: a new window | 282 to 627 | 1,198 | 48 |
| Firefox | 910 to 1,607 | 3,036 | 120 |

One median for each run of eight starts. A hosted machine, with two or three programs starting side by side, and most
files already in memory. Elsewhere: a first start on our image in a virtual machine takes about 0.8 s
([D225](../../../../decisions/D225-an-app-may-outlive-its-last-window.md)), and Firefox took 3 s on the build machine
([activation.md](../activation.md)). A slow disk was not tried.

**Too short is worse than too long (E).** When the time is too short, the kept letters are lost and those after them go
to the window behind: the fault this is for. When it is too long, it matters only if the app never opens. The person
then sees that nothing they type appears, and a click or Escape ends it.

- **500 ms,** the first idea, ends before Chromium's window and before our own first start.
- **3 s** would have missed Firefox's very first start in the last run, with nothing in memory yet.
- **10 s,** the token's own life, covers every start. But when an app fails to start, whatever is typed for 10 s would
  be gone.
- A program that fails to start is not told apart from a slow one by its window. The launcher may know sooner, and has
  its panel back to say so: that ends it (section 4).

## 6. What can go wrong

| | |
| --- | --- |
| **An app tries to get keys that are not its own** | It needs the token. That goes only to the program the person launched, in its environment. A program outside a sandbox can read another's environment, and can already do worse. One in a sandbox cannot **(E)** |
| **An app sends typed keys to another program** | It cannot start a hold (section 2) |
| **Keys land on a dialog that nobody has seen** | Possible in the app just launched, if it opens with one and the person typed a letter and Return. This is so for anyone who types ahead anywhere. The system's own prompts never get kept keys |
| **The person gives up waiting and types in the old window** | They lose what they type within the 5 s. That window is drawn as not active meanwhile, and a click in it ends the hold |
| **The keys stay somewhere** | They are held in memory only, cleared after use, and at most 256 of them. The log says how many, never which |
| **A stuck app** | The hold is about the window's first picture, not about the app's answers. After it the framework keeps the order against its own answers (T444) |

## 7. What was tried

A trial build of the compositor kept the keys from a program's start on, and gave them to its window in the same turn
as the keyboard, at its first picture. Real programs, headless, Fedora 44's packages on aarch64, Electron 45.8.2, on
hosted runners, 2026-12-23. Each program was started afresh, and the text ended with Return. "Right" means that the
program had the whole text and acted on the Return: a field, a shell's command, an address that was then asked for.

| | All at once, at the first picture | At a person's pace, on across the window's coming |
| --- | --- | --- |
| GTK 3, GTK 4, Qt 6: a field | 8 of 8 each | 8 of 8 each |
| A terminal: a command | 8 of 8 | 8 of 8 |
| An app of ours: a field | 8 of 8 | 8 of 8 |
| Chromium: an address | 8 of 8 | 8 of 8 |
| Chromium, open already: an address in a new window | 8 of 8 | 8 of 8 |
| Firefox: an address | 8 of 8 | 8 of 8 |
| Firefox, open already: an address in a new window | 16 of 16 | 8 of 8 |
| Electron: a field in its page | **5 of 8** | **4 of 8** |

- **Electron's page is not there yet at the window's first picture.** Of the text given 50 ms after it, 7 of 8 came
  whole; after 100, 200 and 300 ms, 8 of 8 each. The same letters are lost today for anyone who types as soon as
  they see such a window.
- **Firefox's start page matters.** On its own home page and on a blank one, the address field has the keyboard and got
  the text. Fedora's package opens a page with a search field instead. Text given 0.8 s or more after the window went
  there, whole. Text given at the first picture was not found again (8 starts).
- **Not proposed: waiting a little after every first picture.** 100 ms would cure Electron here. It would also make every
  other program wait, and put the letters typed in that time in the queue too. Which programs need it cannot be asked
  of them. To be looked at again if an app that many use needs it.
- **Not tried:** a slow disk, a machine under heavy load, an input method, a splash window, x86_64, LibreOffice, games, the
  launcher itself. In the trial every new window took the keyboard, as today, and no token was used.

## 8. How others do it

No system was found that keeps keys for a window that is opening.

- **Windows.** Keys go to the foreground thread's window with the focus. A program loses the right to come
  forward "the next time that either the user generates input", unless the input is directed at it, and
  its button in the taskbar flashes instead
  ([AllowSetForegroundWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-allowsetforegroundwindow),
  [SetForegroundWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setforegroundwindow))
  **(D)**. So typing ahead there should leave the new window behind **(E)**.
- **KDE.** Someone asked that typing not be split between two windows. The answers are about when a new
  window may take the focus, never about the keys
  ([bug 364689](https://bugs.kde.org/show_bug.cgi?id=364689), closed as intended) **(D)**.
- **X11.** A window says when the person last acted for it, and the window manager may use that for the focus
  ([`_NET_WM_USER_TIME`](https://specifications.freedesktop.org/wm/latest/ar01s05.html)). Nothing is said
  of keys typed before the window is there **(D)**.
- **Wayland.** The protocol for tokens says nothing of them either
  ([xdg-activation](https://wayland.app/protocols/xdg-activation-v1)) **(D)**.
- **macOS.** Apple's documents say that an app gets keys while it is active, and nothing of a launch
  ([Event Architecture](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/EventOverview/EventArchitecture/EventArchitecture.html))
  **(D)**. How it behaves was not tried, and is left open: nothing here depends on it.

So this is a bet of ours, and the reason to keep it to the shell's own launches.

## 9. The ways not chosen

- **Leave it.** Letters go to the wrong window, and once the second part of the tokens is there, the app
  opens behind because of them.
- **No window has the keyboard, and the keys are dropped.** The same as this proposal without the queue.
  Nothing ever lands in the wrong place, but the first word is always lost. It is a good first step.
- **At the end of the time, give the keys to the window behind.** Nothing is lost, and text appears in a
  window the person has left.
- **Hold for every token.** Section 2.
- **Let the launcher keep the keyboard and pass the text on.** It would need a way to type into any app,
  which no client should have.

## 10. How it would be built

- **The queue stands before the library's keyboard state (R).** The library can take a key in and pass it on
  later, but it would then send the modifiers of that later moment. So the keys are kept as they come from
  the device, and are put through the usual path at the end.
- To know its own keys meanwhile, the compositor reads them with a copy of the keyboard's state. That copy
  goes with the hold.
- **The rule is one pure function**, as for the tokens: what starts it, what each event does to it, and what
  ends it. The clock is given to it.
- It uses what the tokens' first part has: the press's number, the consent that waits for a window. It needs
  one thing of the second part, for the time of a hold only: a window without the token does not take the
  keyboard.
- **The launcher does not exist as a program yet (T143).** Until it does, only a click in the strip would
  start this.

**Two landings (E):** first the keyboard for nobody, with keys dropped. Then the queue. The first ends the
wrong-window fault. The second is the part that both outside readers must see, with the first beside it.

### The checks

Unit tests on the function, one for each row of sections 2 to 4. The same under the headless compositor, with
a piece of the shell and two clients, each seen to fail first:

1. Three letters after a launch reach the new window, in order, and no other client is told of them.
2. The same with Shift held for one of them, with a key still down when the window comes, and with letters
   typed on across that moment.
3. The same for a window that was open.
4. Each other row of section 4: no client gets a kept key, the new window included when it comes later.
5. An app's own token, and a command in a terminal: nothing is held.
6. A window without the token opens during a hold: it gets no keyboard and no key.
7. Return first, Escape, volume.
8. More than 256 keys. The log at its most detailed holds none of them.
9. Real programs, as in section 7.

## 11. To be decided

The kit coordinator's first word on each (2026-12-23):

1. **Whether to build it, and for the launcher and the dock only.** Yes, with the launcher (T143) and not before.
2. **The time.** 5 s from the press. To be put to the owner.
3. **What happens at its end.** Dropped, and the keyboard goes back.
4. **On for everyone.** Yes, with no setting. A setting would only bring back letters in the wrong window. To be put to
   the owner.

The second and the fourth can be felt every day, so they go to the owner, with the launcher in hand.
