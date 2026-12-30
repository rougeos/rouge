# Files on a share: calls that never hold up an app

**State: a plan, agreed by Kit, the base system and Apps on 2026-12-28; nothing is built** (T2381). It belongs to the base
system's design of shared folders (T104). What a trial on our image showed is in section 10.

A share is a folder of another computer, attached under `/run/rouge-shares/`. When that computer goes away, a call on the
share waits in the kernel, for seconds or without an end. This page says how an app goes on meanwhile.

How each line is known: **seen** (tried on our image, Linux 7.4, against a test server; Samba), **read** (in the source of
Linux 7.4, or in our own code), **assumed**. Numbers called *goals* are not measured.

## The plan in short

- **Work on a share runs in a small process beside the app, one for each connection.** The app's own process never makes a
  call there.
- **An app writes the same code for Home and for a share.** The file package decides from the path alone which way a call
  goes.
- **A call for looking ends as `interrupted`** when the server does not answer. A save never ends early: it says "not there
  yet" and goes on.
- **After one interruption, further calls end at once,** without asking anybody, until the server is back.

## Why a process, and not a thread

| | Node's own threads (today) | Threads of our own in the app | A process of its own |
| --- | --- | --- | --- |
| Four waiting calls | Home stands still too (seen) | Home goes on | Home goes on, answered after 1 ms (seen) |
| The app is quit | It does not end while a call waits (seen) | The same (assumed) | It ends; the process is left behind |
| Closing a file that was written to | Waits for the server (read) | The same, on that thread | The same, in that process |
| Cost | nothing | a little memory for each thread | some megabytes for each app that uses the share |

It is one for each app and not one for the whole session. It then has exactly the app's rights, needs no check of who asks, and a
fault in it harms one app.

## 1. Who starts it, and when it ends

- **The program** is ours, in Rust, over `kit_core::fs`, and comes with the framework: `kit-share-files`. It is no
  [helper of an app](../app-helper.md): no app declares it.
- **`@rouge-kit/fs` starts it** at the first call on a connection, with an empty environment and `/` as its folder. The key is the
  number of the connection in the base's state file, which stays the same over an interruption.
- **It ends:**
  - when nothing is open and nothing was asked for 30 s, so that it does not keep "Disconnect" from working;
  - when the state says `disconnecting`: it closes what it can at once, then ends. After 5 s the base calls the folder `busy`;
  - when there is a state file without the connection's number. **No file is "not known":** the process stays, and new calls are
    refused;
  - with the app, by the kernel's signal at the end of a parent.
- **It is always ended by `SIGKILL`,** also by itself. That does not end every wait (below).
- **If it crashes,** calls for looking are `interrupted`, changes are `notKnown` (section 3), and the next call starts a new one.

**An ended process can stay until the server is back.** Seen on our image, 12 runs with the server gone; killed, or ended by itself:

| The process | |
| --- | --- |
| Has written and holds the file open, waits for "is it safe?", or ends by itself after writing | Stays, 12 of 12 each, until 1 to 3 s after the server was back |
| The same, but closes the file in another thread first | Stays, 12 of 12 |
| Waits in `close` alone | Stays in 3 of 12; otherwise it went after 0 to 23 s |
| Waits to read | Went after 0.02 s in 8 of 12, after 7 to 12 s in 3, and stayed once |

What it had written was at the server afterwards each time. What follows from it, each seen once:

- **The app's unit** took 20.7 s to stop with such a process in it. So outside a sandbox the process gets a unit of its own. In a sandbox it
  cannot, and the next start of the app must not wait for the old sandbox.
- **Sign-out waited for it, and sleep did not come:** Linux gave up after 20 s. A unit of its own does not help there, and neither does
  anything else in Kit. Only the base system can end such a wait, and what waits to be written may then be lost.

**Proposed, because a kill gains nothing here:** an app that is quit during a save leaves its process to finish: "is it safe?", then the new
file's name, then it ends by itself. Killed in the middle, the data would still arrive, but the file would never get its name (assumed).

## 2. How a call and a file's bytes pass

- **A call is one message** over a pair of connected sockets (`SOCK_SEQPACKET`): a number, the operation, the names. The answer has
  the same number. Long lists come in several messages.
- **Bytes go through shared memory:** four pieces of 1 MB, made at the first read. The process reads into a piece, the app
  copies it out. A piece that belongs to an interrupted call is not used again until that call has really ended, since it may
  still be written to.
- **A copy passes no bytes to the app.** The process gets the folder on the computer as an open handle, copies, and says how
  far it is, as `copyWithoutReplacing` does.
- **An open file of a share never comes into the app's process.** One exception: a handle that only leads to an item (`O_PATH`),
  which the file dialog passes on. To open one asked nothing of the server (seen), and to pass it on or close it should not either
  (assumed); to look at it does (read), so the app does not.
- **At most four calls for looking and one long copy run at once, and 64 wait in line.** Past that a call is `busy`.
- **A call that has not begun can still be taken back.** Both sides mark it in shared memory, so only one of "begun" and
  "taken back" can be true.

## 3. How a call ends

### Looking: a list, a file's facts, a read

1. After **2 s** without an answer, the package reads the state file.
2. If the state is anything but `connected`, the call ends as `interrupted`.
3. If it is `connected`, the server is there and slow; a NAS may have to start its disks first (assumed). The app is told
   `isSlow`, to show it, and the call goes on. After **30 s** it is `interrupted` as well.

An error by which the kernel says that the server is gone ("host is down") is `interrupted` too. A list that comes in parts counts from
its last part.

The base system asks the server itself, over a connection of its own that touches no file. So a server that does not answer is
`interrupted` in the state after 2 s, and one whose files are only slow stays `connected`.

### Changing: a rename, a removal, a new folder

| End | What the app may say |
| --- | --- |
| `done`, `failed` with a code | As today |
| `notBegun` | Nothing was done. It may be tried again |
| `notKnown` | It may have been done or not. **Never repeat it by itself.** Read the folder again when the server is back |

**A removal whose answer was lost can say "no such file" although it did the removing itself** (seen, after 40 s without an answer). So
after an interruption that error is `notKnown` and not `failed`.

After `notKnown` the call goes on in the process. Its real end is told once, later, if there is one (`result.later`).

### Saving

**A save has no limit in time.** The trial saw 63 s until the server confirmed one; an earlier end would be a wrong answer. So a save
tells its state, and the app goes on:

| State | What is true | What a person sees, as an example |
| --- | --- | --- |
| `saving` | Under way | nothing for 2 s |
| `waiting` | The server has not confirmed it | "Not saved on studio yet" |
| `saved` | The server has confirmed it (`fsync`), and it has its name | "Saved" |
| `failed`, with a code | No room, no right. The old file is as it was, but not where the app could only write into the file itself | the reason |
| `notKnown` | The wait was ended by force, or the process was lost | "This may not have been saved" |

- **The app keeps its own copy of the text until `saved`,** in its database on this computer (D501). It may be closed before that,
  and offers the document as not saved at its next start.
- **How it writes:** a new file beside the old one, `fsync`, then the old one's name. So the old file is whole until the new
  one is confirmed. Where an app has one file and not its folder, it can only write into the file itself.
- **`fsync`'s "input/output error" on a share is `notKnown`,** not `failed`. After 8 saves ended by force it came each time, and the server had
  all of the file in 3, a part in 2 and nothing in 3 (seen). A file that is written in place can so be left half new and half old.
- **After `notKnown` the package compares by itself,** once the server is back, and tells the app the result:
  - It only reads, on the same connection and the same file, and compares with exactly what was sent. It never saves again.
  - It reads past this computer's memory. What is remembered here proves nothing about the server.
  - The same: `saved`, for that version of the text alone. Newer changes stay not saved.
  - Not the same: the app keeps its copy and lets the person look at both. Not to be told: it stays `notKnown`.

## 4. Further calls are refused at once

The package keeps one gate for each connection, in the app's own process:

- **It closes** when the state is not `connected`, when there is no state file, or when a call was `interrupted`. Each further call then ends as `interrupted`
  without a message to the process. A change is `notBegun`.
- **It opens** when the state goes back to `connected` with a new `since`; or when one of the calls left waiting returns with an answer
  of the server. If none is left, the process makes one small call and waits for it.
- Nothing is asked again and again, and at most the calls of section 2 are ever left waiting.
- `usePlace(path)` gives an app the state for its window ("Not reachable right now"). It reads the state file and never the share.

## 5. What an app writes

```ts
const files = filesAt(folder); // Home, a disk or a share: the same calls
const list = await files.list(folder, { signal });
switch (list.kind) {
  case "listed": return show(list.entries);
  case "interrupted": return showNotReachable();
  case "failed": return showError(list.code);
}
```

- **Which path is on a share** is told from its beginning, `/run/rouge-shares/<user ID>/`, and by the state file, never by a look at
  the disk. Links in Home that lead to a share are read one step at a time on this computer, and stop there.
- **`node:fs` must not be used for a path a person chose.** `watch` and the calls that end in `Sync` are worst: they run on the thread
  that runs the app (Node's design). A check of the source can find these.
- **A share does not tell of changes made by others** (assumed). Files reads the folder in front again when its window comes to the
  front.
- **Pictures and previews:** their helpers take an open file. For a share, the process reads the file into memory first, up to a
  limit, and gives that. A PDF of 500 MB cannot go this way. Until the limit is measured, a large file has no preview and says so.
- **Rename and Move stay off on a share,** for files and folders (Apps, by D505, 2026-12-28), until one operation does the whole rename and
  refuses a name that is taken. None does today:
  - The system's rename that is asked never to replace lost a file in 942 of 1,000 tries of two at the same moment (seen).
  - The server's own request for it lost one in 152 of 1,000, with Samba, which looks first and renames then (seen by T104).
  - A rename in several steps, by a second name for the same file, was refused: it can remove another person's file, or leaves names behind.

  Files says why it is off, and offers a copy where that is safe.

## 6. In a sandbox, and outside

| | Outside: Files, the desktop's own programs | In a Flatpak |
| --- | --- | --- |
| Where the process runs | beside the app | in the app's sandbox, with its rights and no others |
| The path | under `/run/rouge-shares/` | stage 1: a single file, by the way that T104 is still trying. Stage 3: the project folder at its real path |
| The state file | read | not there |
| How it knows of a share | from the path | stage 3: from the path. Stage 1: it cannot, so every file that came through the dialog goes by the process |
| When the server is gone | the state, after 2 s | its own count alone: 2 s to say that it is slow, and an end after 30 s |

- One process then serves all files that came through the dialog, with at most two waiting calls for each of them, so that one dead
  file leaves room for the others.
- **Better: the base gives a sandbox one word for each folder or file it was given** (section 7). The 30 s are then 2 s there too.
- **Apps of other makers get nothing from this.** They wait as the kernel makes them wait. What holds for them is T104's: the service
  ends a waiting read, and the desktop says what is going on.

## 7. What the state file must say

The base system has said yes to all nine (2026-12-28).

1. **`interrupted` within 2 s,** also when the connection stands and the server does not answer, and without anybody's touching the
   share.
2. **`connected` again only when one real call on the share was answered,** not when the server can merely be reached.
3. **`since` new at each change; the connection's number kept over an interruption** and never given twice.
4. **A server that answers while its files are slow stays `connected`.** The app's 30 s hold then. The base ends a waiting call only when the
   server has given no answer for 30 s, and never while something waits to be written.
5. **`disconnecting` before anything is let go,** and 5 s from then until `busy`.
6. **A number that goes up each time waiting calls were ended by force,** for each connection. An app can then tell "not known" from a
   real fault of the disk.
7. **The file goes when the service ends, by a fault too,** and comes back with the same numbers.
8. **The folder's path and the root above it are fixed,** so that a path is known as a share's also with no state file.
9. **For a sandbox:** whether a file or a folder that an app was given lies on a share, and that place's `link`, telling nothing of
   other places. Its form comes with the base's trial of how a single file gets into a sandbox.

## 8. What it costs

| | Goal | Known |
| --- | --- | --- |
| Memory at rest, each process | 6 MB, 3 MB of it its own | Our small programs of this kind have 5 to 6 MB, about 2.4 MB of it their own (measured, [system](../../../desktop/system/README.md)) |
| Memory while reading | 4 MB more, given back after 30 s | by design |
| First call on a connection | 10 ms more | A start with a whole small picture decoded takes 4.6 ms (measured) |
| Each further call | 0.2 ms more | not measured |
| Reading large files | the share's own speed at 10 Gb/s | not measured; one copy more in memory |
| Home and external disks | nothing | They go as today |

Three apps with one share open are about 20 MB. **If the goal for each call is missed,** a list with its facts is asked for in one
call, which is how Files needs it anyway.

## 9. The order of the work

1. The process with looking alone, the gate, and the state file. The check: a file system that never answers, as in
   `desktop/portal/test/disk.py`, two connections and Home side by side; seen red with the calls on Node's threads.
2. Files and the file dialog use it. **No share is shown before that.** Both are one program today, so four waiting calls would hold up
   every window and every app's dialog (read).
3. Changes, copies and saves. That a save is told rightly can only be shown against a real server: on the image, with T104's trial.
4. The sandbox, once T104 has settled how a file gets there.

## 10. Open

**The trial** ran on our image (Linux 7.4, Samba 4.24, two kinds of share), after a first run on a hosted runner (Linux 7.0).
Where the two differed, the image counts.

| Question | On the image |
| --- | --- |
| Does an ended process stay until its data has arrived? | Yes, if it had written (section 1) |
| What does the server have after a save ended by force? | All, a part or nothing, and "is it safe?" said "input/output error" each time (section 3) |
| Does reading past this computer's memory show what the server has? | Yes: 200 of 200 after another connection's change, and 8 of 8 after an end by force. Read as usual it was right in these too |
| Two connections give one new name by a link at the same moment | One gets it, the other is told that it exists: 2,000 of 2,000 |
| What does a call say whose answer was lost? | Link and rename: done, and it was. Removal: done after 4 s, "no such file" after 40 s, and it was done both times |

| Question | Whose |
| --- | --- |
| Who ends the wait of a killed process at sign-out and before sleep, and what a person is asked before data is given up (section 1) | the base |
| Whether a process finishes a save after its app was quit (section 1) | Kit and Apps |
| How an app in a sandbox learns that a file is on a share (section 7, 9) | the base |
| How large a file on a share may be for a preview | Kit and Files, by measurement |
| The numbers: 30 s, four calls, 64 in line, 1 MB | Kit, by measurement |
