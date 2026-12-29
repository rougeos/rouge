# Notifications of apps: from the portal to the desktop

The design page of T1832, step 3 of [the proposal](../../../kit/docs/proposals/notifications-and-controls.md): an app's title and text, and a press opens the app. Buttons, an app's own actions and pictures are step 4. The look is approved and not repeated here.

- **Tried**: on 2026-12-26, with the portal's real front end (1.21.1 and 1.22.2; the image has 1.22.1) before a stand-in for this program, on a hosted machine. **Read**: in our code or documents, not tried. Everything else is **proposed**.

**What is built** is at the end of section 6.

**In short**

- A second program in this folder takes the notices, in a unit of its own. It asks `rouge-answers` about the app at each notice, and without a yes nothing is shown.
- The desktop's program fetches the notices over a private socket, and says with each call what it has stored.
- An app hears nothing of us: not whether a notice was shown, held, too long or refused.
- **Three things differ from the proposal** (agreed by the coordinator, 2026-12-26): no `kit-system` helper in between (section 1), the program stays for the session (section 2), and one app has a share of what is held, with the desktop's own notices counted apart (section 3).

## 1. The parts

| Part | Where |
| --- | --- |
| `rouge-portal-notices`, the program | `src/bin/rouge-portal-notices/`: `main.rs` the one task that has everything, `portal.rs` the front end's calls, `text.rs` an app's words made plain, `rules.rs` the limits and what is held, `answers.rs` the question, `desk.rs` the socket |
| What it shares with `rouge-portal`: reading past a message that is too long, sending with a time limit, "is this from the bus", the form of an app's id, the sign of life | `src/lib.rs`, with `src/bus.rs`, `src/app.rs` and `src/alive.rs`. What knows the dialogs is in `src/ways.rs` |
| Who connects | `rouge-peer` (`os/peer`), by its path. Ours, MIT; it needs only `libc`, which the lock file has |
| The desktop's side | the calls in `kit/packages/system`, the rows and rules in `desktop/apps/shell-notices` |

- **Why a second program of this package:** the shared code is one file. A crate of its own would be a second lock file and a second build for it. The two programs share no process, no memory and no limit.
- **Why no helper:** the framework already calls our services over their sockets (`serviceCall.ts`, as for apps and power; read). A helper would pass on the same JSON, for a process of about 5 MB.
- **What the two still share is the front end itself.** While one app sent 5,000 small notices a second, another caller there waited 2 ms, and 11 at the longest. With 600 a second of 500 KB each it was some 95 ms, and 124 at the longest (tried).

## 2. The messages

**The front end calls the program:** `AddNotification(app, id, notice)` and `RemoveNotification(app, id)`.

- **The app has its answer before we are asked** (tried): at once, also when the program is slow, fails, ends or never answers. So past a limit nobody is told, and our errors are fixed words: the front end writes them to its log (tried, 1.22.2).
- **Only the front end's calls are taken**, by who owns its name on the bus, as in `rouge-portal`.
- **The front end starts the program at its own start** and reads two properties (tried). **If the program does not get its name then, the front end gives its first answer to anybody after 25 seconds** (tried), so the file dialogs wait too. It offers no notifications then (tried), until it starts again (read). So it takes its name before it does anything else, needs nothing else for that, and its unit gives up after 5 seconds.
- **The order can change.** Of 300 notices that an app took back at once, without waiting for an answer, the taking back came first for 80 to 118. With the answer awaited in between, for none of 1,200 (tried). A taking back that finds nothing does nothing. To remember it would lose the notice of an app that takes one back and sends it anew. So a notice taken back in the same moment may stay until the person clears it.
- When an app ends, nothing comes (tried). Its notices stay, as they should.

**The program asks `rouge-answers`:** `Read(app)`, one call at a time, one for all that waits of an app. `yes`: on to the desktop. Not `yes` and `may_ask`: section 4. Everything else is dropped: a no, an error, an answer it does not understand, none in 5 seconds.

**The desktop's program calls `com.rougeos.AppNotices.Take(run, stored)`** on `$XDG_RUNTIME_DIR/rouge-portal/notices`, one call a connection.

- It says the last number it has stored, and of which run of the program. The program lets go of what is stored, and answers when there is something: at most 20 entries, the oldest first, each with a number. An entry is a notice (app, id, title, body, time, and whether the app wants it kept nowhere or without a banner) or "taken back" (app, id).
- One call is open all the time, so nothing polls. A second one meanwhile is refused. A call past 4 KB, one that is not there after 10 seconds and a fifth connection are closed without a word.
- An app without a yes can take back too. The desktop then hears its id and the notice's, and has nothing to show.
- A notice is told apart by app and id. The run and the number are stored in one write with the notices, and said with the first call after a start too. So nothing is shown twice, also after an end between storing and saying so.
- **What the desktop cannot store comes again**, all that came with it too. After the second failure it stores each by itself and leaves out the one that fails, with a line in the log. Where nothing at all can be stored, nothing is left out.
- An answer is under 500 KB. The framework reads up to 1 MB.

| | is slow | is gone | says nonsense |
| --- | --- | --- | --- |
| **The front end** | nothing waits for it | the program goes on, and takes calls from the next one | the call is dropped |
| **The program** | it must not be: its reading waits for nobody. If it stands still, its watchdog ends it after 30 seconds | the bus starts it at the next notice, the socket at the desktop's next call. What it held is lost | the desktop drops the answer and asks again, after 1 second, then up to 30 |
| **`rouge-answers`** | the question has 5 seconds. Then its notices are dropped, and those of other apps that waited as long behind it | dropped | dropped |
| **The desktop's program** | up to 100 are held, for 10 minutes from when they came | the same; the next one gets them | `BadRequest`, and nothing is let go |
| **The disk is full** | | the desktop keeps new rows in memory (T1781) | |

**The program does not end by itself.** The proposal had it end a minute after the last notice. But the desktop's open call would start it again, and a notice that comes while it ends could be lost. At rest it has 1 MB of its own and does not wake (measured).

**Who may connect to the socket:** the person's own programs outside a sandbox (`rouge-peer`). Sandboxed apps, other people and root's services are refused.

- **Can it tell the desktop's program from the person's others? Yes, by the session's control group.** The desktop runs in the session's scope, and apps under the person's service manager (read). A program there could move about under that manager, but not into a group of root's beside it, as the scope is (tried, in a Linux machine and not on the image).
- **It is not checked** (decided by the coordinator, 2026-12-26). The socket only gives notices out, so nobody can put one in. Another program of the person's could take them in the desktop's place, so that they never show. But it can also read the desktop's file of notices, or stop this program. The check would keep nothing safe, and a desktop started another way would silently have no notices. This is D183's line.

## 3. Limits and threats

20 notices a minute an app, replaced ones included, counted **before** `rouge-answers` is asked. 60 a minute in all, counted **after**, so an app that is not allowed uses up nobody's share. Past either, the newest of an app waits for the minute's end and those between are lost.

| What comes | What holds | Seen by |
| --- | --- | --- |
| A flood of one app | the 20. It costs the reading alone, and never waits for the desktop or `rouge-answers` | 5,300 at once, 300 of them of 400 KB: 6 MB at most, another app's notice still shown, the newest at the minute's end. Sent to the program directly, which is faster than through the front end |
| A flood of many | the 60. Held are at most 100 with the person's yes and 100 of all the rest (waiting, late, taken back), and 50 of an app over both: 2 MB. Where one of the two is full, the app that has the most there loses its oldest. So nothing without a yes costs one that has it its place. 256 apps counted at once; of one more nothing is shown until a minute has passed | five apps with 20 each while the desktop is away; in the rules' own tests 200 made-up apps beside 100 notices with a yes |
| Apps that fill the column | 50 an app, 500 in all. **The desktop's own notices are not counted and never go for an app's** | 500 rows of apps, then a low battery |
| A title of 1 MB (the front end passes it on, tried) | read past at 511 KB, the header counted. Else 200 and 2,000 characters, cut with an ellipsis, between two words where one ends near | lengths around each limit |
| Markup | becomes plain text. The front end refuses broken markup and passes sound markup on (tried); the program does not rely on it | tags, entities, broken ones sent to the program directly |
| Control and direction characters (passed on as they are, tried) | a title is one line, a body keeps its line ends, two in a row at most. Characters that force a direction go, those that a right-to-left text needs stay. The app's name is a text of its own, so no title can turn it round | a table of texts; a picture |
| Accents stacked on one letter | they stay, for languages stack them too. The title and the text are cut off at their own box | two pictures compared: nothing beside the words differs |
| Nothing to show | a word or a line of characters that are never seen is empty. No title and no text: dropped | the same table of texts |
| An id of another app | a sandboxed app cannot choose its id (read). A program outside one can claim any installed app's (tried), which D413 is to close | a call to the program from another name than the front end's |
| An id of the system | an app's row has no kind, and only a kind makes a notice the desktop's own. No app's id, title or priority gives one | an app that names itself after ours |
| An app that is not installed | not shown, by the desktop's list of apps. Its first value has the image's apps alone, so it says now when it is whole. Before that the desktop does not call `Take`. **So one folder of apps that never answers holds back the notices of all apps**; after half a minute the log says so. **A notice of an app that is not in the list yet**, as in the moment after its installation, is dropped and not held. The list has 1,000 apps at most: past that the rest have no notices | an id with no app; an app of the person's own, whose notices are still there after the desktop's program ended |
| Replaced a thousand times | the 20. What is held has one entry for each app and id, and beside it the app's newest that is past a limit. A banner comes again only when the last was seen. One that still stands changes its words in place and gets no more time | 1,000 with one id: the last text shows, in one row |
| Taken back a thousand times | 60 a minute an app; one entry "taken back" for each app and id. Past it, one that the desktop has may stay; one that is still held here goes in any case | 1,000 while the desktop is away: another app's notices are still held |
| The app is removed | its rows, banners and question go when the list of apps says so. A press on the question then saves nothing | on the image: also that an update does not look like a removal |
| The lock | no banner, no text. The notices are in the column after it (T1781's rule) | the same check with an app's |
| Do Not Disturb | the column only. "Urgent" from an app is normal | the same |
| Reading it elsewhere | no text in a log line or an error, no core dump, no swap. The log has an app's id and a count, once a minute. `transient` is a banner and never written to the file. So one that comes behind the lock, in Do Not Disturb or while the column is open is gone unseen: the app asked that it is kept nowhere | the journal and the file searched for a notice's words |

**A press** starts the app or brings it forward (`startApp`, with the press's token), and the notice goes. The app is not told which notice it was: that is step 4.

## 4. The first question

"Allow notifications from …?" is **a notice of ours with two buttons**: a kind of its own with the app's id, the name and the icon from the list of apps. It never takes the keyboard. It is once for an app, ever; `rouge-answers` sees to that.

- **Meanwhile** the program holds the app's newest 3 notices, for 10 minutes at most. `Take` gives an entry "this app asks", and the desktop draws the question.
- **The answer** is saved by the desktop (`Save`, `origin: "alone"`). Then it calls `Answered(app)`, and the program reads `rouge-answers` itself: a word on the socket is never the yes.
- **A no** drops what is held and everything after it. So does closing the question. The app is not told.
- **Not an answer:** sign-out, sleep, the end of the desktop's program. Behind the lock the question waits. If it stands longer than 10 minutes, a yes counts from the next notice on.
- **Before the owner's answers on T1733 all but this can be built.** Until then `may_ask` counts as a no. A yes saved in Settings, or by a test, shows the notices.

## 5. What the base must give

I write nothing under `os/`. The three unit files are in `units/` here; `portal.bst` installs them.

- **`rouge-portal-notices.service`:** the lines of `rouge-portal.service`, but for these.
  - `TemporaryFileSystem=` in place of `ProtectHome=`: it sees nothing of the person's folder, as `rouge-secrets` does.
  - No link and no `Restart=`: the bus and the socket start it when somebody needs it.
  - `Before=xdg-desktop-portal.service`, and not `After=graphical-session.target`: the front end waits for this start, so it waits for nothing itself.
- **`rouge-portal-notices.socket`**, linked in `graphical-session.target.wants/`. The service names it in `Requires=` and `After=`. No line takes systemd's own limit away: it ends a program that dies at every start with a call still waiting (seen: the call that waits is closed within a second, and the next one is refused at once). The desktop's program takes a socket where nobody answers for "gone", and asks again up to every 30 seconds. The bus starts the program and its socket again at the next notice.
- **`org.freedesktop.impl.portal.desktop.rouge-notices.service`** for the bus.
- **Last, and only after both outside readers: `rouge-notices.portal`**, with `DBusName=org.freedesktop.impl.portal.desktop.rouge-notices`, `UseIn=rouge`, `Interfaces=org.freedesktop.impl.portal.Notification;`, and `default=rouge;rouge-secrets;rouge-notices` in `rouge-portals.conf`.
- **`service-check`** knows one portal name for each service today. It needs a second one for `rouge-portal`, and `allowed-paths` the new files. (Agreed by the base's coordinator, 2026-12-26: one element, one folder, a unit of its own.)
- **The permission** is in the TEST image's list already (`org.freedesktop.portal.Notification`; read). A product image's is the base's to give, with the yes.
- **Nothing in `rouge-answers`.** By its rule this program is one of the person's own (read, and confirmed by the base's coordinator). To be tried once on the image.

## 6. The order

1. The shared half of `bus.rs` moves to `lib.rs`; nothing else changes.
2. The program, with its checks. No unit is installed, so nothing starts it.
3. The desktop's side, against a stand-in. Where there is no socket it does nothing.
4. **Both outside readers, on 2 and 3, before either lands.**
5. The base's units and bus name, without the `.portal` file. Then on the image: the socket, `rouge-answers`, the unit's limits.
6. The `.portal` file on the TEST image, with a real Flatpak app. A product image after that.
7. The question, once T1733's answers are there. It adds a call to the program, so it is read again.

**Built: steps 1 to 3**, and a watchdog for `rouge-portal` too.

- **Step 2** is checked by `test/notices.py` and `test/unit.py` ([README](../README.md), "Checks").
- **Step 3** is `rules.ts`, `appNotices.ts` and `start.ts` in `desktop/apps/shell-notices`, and `appNoticesService.ts` in `kit/packages/system`. Their tests are beside them, and `desktop/apps/shell-notices/test/notices.py` has the whole of it against a stand-in. Both halves are held to one answer, `test/taken.json` here.
- **What a flood costs the desktop's thread:** 20 notices at once into a table with 480 long ones take 50 ms, once a minute for one app (measured on a developer's machine).

## 7. Open

- Whether an app that replaces a notice may ask for a new banner (`show-as-new`). Until step 4: only as in section 3.
- Whether 20, 60, 3 and 10 minutes are right. They are guesses, to be corrected with real apps.
