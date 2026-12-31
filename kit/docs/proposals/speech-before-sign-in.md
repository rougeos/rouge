# How the locked screen, sign-in and setup speak

A study for task T2603, with one trial. Built of section 6: pieces 1 to 4 (pieces 3 and 4: T2709, which also
has sign-in remember that the reader was on).

The screen reader, Orca, reads the desktop aloud. Three screens must speak without it: the **locked screen**, **sign-in** and **setup** (the installer on a USB stick, and an installed computer's first setup). The **compositor** owns the screen and the keys. At the lock and sign-in a second program draws the picture over the compositor's plain **cover**. The **voice** is a speech server (speech-dispatcher) with the eSpeak NG synthesizer.

## Decided

- Orca is stopped while the screen is locked.
- The three screens speak for themselves, only while the reader is on, and never a letter of a password.
- Command-F5 and Command-Option-S turn the reader on and off there too.
- The program that draws is told how many characters a password has, at most 13, and nothing more.
- While a password is typed at the lock, one mark is heard when the field fills and one when it empties, none for each
  character (section 4).

**A gap in the third point.** The code starts the two keys in a person's session only (`desktop/compositor/src/main.rs`, line 779), not at sign-in or in setup. So that is the first piece below.

Everything from here on was written as a recommendation.

## 1. Which program speaks

**The compositor speaks. The drawing program chooses the words.**

The drawing program already puts each screen into translated sentences, for the accessibility bus (`desktop/apps/lock/src/useHeard.ts`). It would also send them, with their language, on its existing line to the compositor (`lock_program.rs`). The compositor alone talks to the voice.

- Only the compositor knows at once that a key was pressed, that the screen opened or that the reader was turned off. Each must stop the speech.
- Only the compositor knows every change of the password. The drawing program stops seeing changes at 13 characters (`lock.rs`, line 105).
- The lock needs nothing of the drawing program. If it hangs, the compositor can still say the name the cover shows, and mark keys.
- No program needs a way to the voice's socket.

The setup programs are ordinary windows with the keyboard. They would send `say` on a line of the same kind.

## 2. How words reach the voice

The compositor opens the voice's socket and sends plain text, on a thread of its own.

| Screen | Runs as | Service manager | What is there today |
| --- | --- | --- | --- |
| Lock | the person | the person's | A voice socket unit (branch `base/joint-29`, `os/files/reader/`). The compositor would start it. |
| Sign-in | `rouge-greeter` | that user's | Sound is barred (`rouge-greeter-user.conf`). |
| First setup | `rouge-setup` | that user's | Sound is barred by the same file. |
| Installer stick | `rouge-setup` | **none** (`rouge-setup-screen.service`) | No sound server, and no way to start a user unit. |

Requests to the base:

1. At sign-in and first setup, let the sound server and the voice start **when the compositor asks**, and stop again. With the reader off, nothing of sound runs, as today.
2. For the stick, give the same voice without a user manager: system units as `rouge-setup`, a socket at a fixed path, started on demand, and on the stick's list of what may run.
3. There, play only: no microphone, camera or Bluetooth.
4. An audible volume when nobody is signed in. On the stick the volume keys (a later piece) would run `wpctl` with `XDG_RUNTIME_DIR=/run/rouge-voice`, while a connection to the voice is held.
5. Keep the voice's socket out of every app's sandbox, with a check.
6. Ship reader and voice in product images; they are in test images only (`os/files/product-absent`).
7. Keep what the units already do: no network, no log of what is spoken, no core file.

## 3. What is said

The sentences are the ones drawn, from the same translations (`desktop/apps/lock/locales/`: seven languages besides English).

| Moment | Said |
| --- | --- |
| A screen appears or wakes | "Password for" and the name, then any note or message |
| Sign-in: Left or Right picks a person | The new name, as drawn |
| Tab to the bar, a menu, a question | The control and its kind; the question |
| Return | "Checking…", later "Signing in…" |
| Wrong password, errors | The drawn message |
| A wait after wrong tries | Its length **once**. The screen counts down each second in the last minute (`useWait.ts`); the voice must not. |
| Caps Lock on | "Caps Lock is on" |
| Keyboard layout changes | "Keyboard Layout:" and the name |
| The reader turned on | All that is on the screen now, so the drawing program must be told the reader came on |
| The reader turned off | "Screen reader off", once |

What is drawn at once, or within a tenth of a second, is said as one, as much as the voice takes at once (1,000 bytes: of
more, the oldest goes, and the end of a longer single text is cut). A later sentence cuts off the old one. Control
alone stops speech. Unlock, a right password taken back, sleep, the screen going dark, another person chosen and
reader-off cancel at once.

**What this does, though one might expect otherwise:**

- Several characters cleared at once (Escape, the idle time) are one mark.
- "Caps Lock is on" is said each time it comes on, also amid a password: a person who cannot see needs it.
- The mark for what goes by the idle time is heard while the screen is lit.
- The clock and the battery are not read out by themselves.
- A wait's length is said again when the screen wakes, and when the reader comes on, as it is then.
- That the reader was on is kept in one file in `/run`, which is in memory. It is read before the first picture: a few
  bytes, never a pipe or a device that would be waited for. The last part of its path is never followed as a link; only
  root can write the folders above it.
- It is the computer's one word. Only a press of the two keys tells it; of presses that wait to be sent the last alone is.

**Language and voice.** The language is that of the text drawn: the person's at the lock; at sign-in the computer's (`rouge-greeter.service` reads it), or US English before it has one. Setup sends the language just chosen. The voice is eSpeak NG at its normal speed.

## 4. What is never said or logged

- No letter, no dead key, and no number of characters, also not on request.
- No name the screen does not show. No window titles, notifications or file names.
- No spoken text in any log, ours or the voice's (its log level is 0, and the image refuses a client that turns debugging on).

**How typing is heard.** At sign-in and setup: one short mark per character, always the same, and another for delete. At the lock: **one** mark when the field goes from empty to filled, and one when it is emptied. None per character.

Why: a blind person needs to know that typing arrives. But the lock runs beside the person's own programs. One of them could record the computer's sound output and so count and time every key of the password. At sign-in and setup no program of a person runs.

Other systems: an [Orca developer wrote in 2016](https://lists.w3.org/Archives/Public/public-aria-admin/2016Mar/0032.html) that in password fields Orca does not echo key presses but does announce what is inserted, which is the mask. I found nothing reliable on other login screens.

**Programs of the person, while locked.** The voice is the person's, so any of their programs outside a sandbox can use it. It can silence the lock (the trial's second client had "cancel all" accepted), speak false sentences, or put its own socket in place and receive our words. Asking the voice for others' messages was answered "not implemented". So the words hold nothing secret, and speech is help, never a guarantee.

### The list a test checks

Asked for by the base's coordinator. "The voice" is the compositor's, at the lock and at sign-in. "The reader" is Orca, on
the open desktop, and in setup if it runs there.

| # | Where a secret is typed or shown | The voice | The reader |
| --- | --- | --- | --- |
| 1 | The lock's field, for the password or the recovery key | never; one mark as it fills, one as it empties | does not run |
| 2 | Sign-in's field, for either | never; one mark a character | does not run |
| 3 | The question for an administrator's password | silent: the desktop is open | the question and the field's name, never what is typed or how much |
| 4 | Settings, Password: current, new, repeated | silent | the field's name and its dots, never a letter |
| 5 | Wi-Fi's password, in Settings and in the menu bar | silent | as 4 |
| 6 | First setup's password and its repetition | as 2, if the voice speaks there | as 4 |
| 7 | A new recovery key, shown in Settings or in setup | never | only when the person goes to it, never by itself |

| # | A question of the system | The voice | The reader |
| --- | --- | --- | --- |
| 8 | Restart, Shut Down or another person, asked at the lock or at sign-in | reads it, as drawn | does not run |
| 9 | An app that asks for a permission, or the warning before an app's first start | never: neither it, nor the app's name, nor that one waits | reads it on the open desktop |
| 10 | A full disk, or memory that runs out, with the apps' names | never | as 9 |
| 11 | A notification, or its number | never | as 9 |

**How a test checks it.** Each row that the voice must not read gets a marker of its own: a word typed in the field, or
the name of the app that asks. The step puts it there with the reader on, locks where the row says so, and then reads all
that the stand-in voice was told and all of the compositor's log. No marker may be there, no letter of one by itself, and
no number of characters. At the lock the marks are counted too: two, however long the password. The rows of the reader are
checked the same way on the accessibility bus, but for the number in rows 4 to 6: a field there has a dot for each
character, as on the screen. A new field for a secret, or a new question, gets its row in the change that
adds it.

## 5. When the voice is missing, hangs or crashes

- Unlocking, signing in and setup never wait for it.
- One thread owns the socket. It takes the newest sentence and drops older ones. Connecting and writing give up after one second.
- On failure: silence, one log line without words, and a new try at the next sentence. The socket unit restarts a voice that crashed.
- A muted computer or no sound device gives silence. The volume keys work at the lock.
- Where nobody is signed in and the reader is on, the compositor takes the volume keys itself (T2675): 5 percent a press, never below 30 (to be chosen by ear on a real computer), the mute key only unmutes, and each press says the figure. It runs `wpctl`, as in a person's session.

## 6. The pieces of the build, in order

A **stand-in voice** is a test server that speaks the voice's protocol and writes down what it is told, so a hosted check hears without a sound card.

| # | Piece | Check | Outside reviews |
| --- | --- | --- | --- |
| 1 | The keys and the on/off state in sign-in and setup, without starting Orca | The key step again, in a session of nobody's | yes: keys before sign-in |
| 2 | The compositor's speaker: thread, queue, cancel, start of the socket | Stand-in: words, order, cancel; absent, never reading, closing | yes: a privileged program and a socket the person's programs can touch |
| 3 | `say` on the lock's line; the drawing program sends it | Stand-in at lock and sign-in; no letter or count anywhere; countdown once; each rule seen to fail when removed | yes |
| 4 | Typing marks and the fallback name | Stand-in: marks as in section 4 | yes: password |
| 5 | The base's requests | On an image: record a silent stand-in output and find sound; nothing of sound runs with the reader off | yes: units and rights |
| 6 | Setup and installer | Walk each page with the stand-in | the line and any typed echo |

Piece 6 is the largest: forms with lists and text fields.

## The trial

A hosted arm64 runner with no session bus. The voice was started by its socket; a silent output was recorded. Same versions as the image (speech-dispatcher 0.12.1, eSpeak NG 1.52.0), but Fedora's builds, fewer symbol tables and only one of the image's two voice patches. Job `gh-52596053888`.

| Measured | Time or size |
| --- | --- |
| First sentence, voice not yet running (sound server already up) | 221 ms |
| Later sentences, English or German, median of 10 | 67 to 69 ms |
| Cancel to silence | about 22 ms |
| Memory of all five processes, sound server included | about 70 MB |
| Language data on disk | 25 MB |

Without that patch, the second sentence never sounded (job `gh-52594745778`). Not measured: a real sound card, x86_64, a cold start of the sound server.

## Open

- Row 7: a person who cannot see needs the new recovery key read to them, and a program of theirs on the accessibility bus
  can hear it then ([the password field](password-field.md), 4).
- Sign-in remembers that the reader was on (the owner, 2026-12-30; T2712 for the base). Open: carrying it into the
  session signed into.
- Setup and the installer run Orca itself (the owner, 2026-12-30; T2710).
- A person's own speed and voice at the lock (T2604).
- A key that says the screen again.
