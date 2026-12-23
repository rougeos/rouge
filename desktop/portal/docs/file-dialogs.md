# Open and Save for another app: what passes between this service and Files

The design page of T935. An app asks to open or save a file, this service takes the request, Files shows the dialog, and the answer goes back. **Nothing of it is built.** Apps, the kit coordinator and both outside readers read it first.

It builds on [kit/docs/proposals/file-dialogs.md](../../../kit/docs/proposals/file-dialogs.md) (T625), and does not repeat it: why this service stands in between (its sections 1 and 2; the owner's choice, D521), how a hung Files is told from a slow person (4), and how the dialog is tied to the asking window (7). Here: the messages, their limits, who may send them, how a file is handed over, and what the app learns.

How sure each statement is:

- **Decided**: by the owner or a coordinator, with the reference.
- **Read**: in the source of the portal's front end at the image's version (xdg-desktop-portal 1.22.1), or of the toolkit named. Not tried.
- **Tried**: seen on 2026-12-23 with a real front end and stand-ins (section 9 of the page above).
- Everything else is **proposed** here.

## 1. A request, from end to end

1. The app calls `OpenFile`, `SaveFile` or `SaveFiles` on the portal's front end. A sandboxed app has no other way.
2. The front end calls the same method on this service, with a path that stands for the request.
3. The service checks the caller and the limits, records the request, and has the bus start Files if it does not run. It waits for Files' name.
4. It calls `Choose` on Files. Files shows a dialog and answers when the person is done. There is no time limit on the person.
5. Files answers with the open folder and the items chosen in it. The service looks at each item once more.
6. The service answers the front end with addresses. The front end gives the app access to those files, and to nothing else.

The service draws nothing, reads none of the person's files, and gives no access itself.

## 2. What the front end does by itself

Read, unless it says otherwise. These shape the rest.

| What it does | What follows for us |
| --- | --- |
| It takes **addresses** (`file:`) from the service, never descriptors, and opens each one itself | The last step goes by name. The service hands over a path with no link in it, just looked at (section 5) |
| A file it cannot open or register is left out, and the app is still told "done" (0) | The app could get "done" with no file. So the service checks first that the person can read each one |
| It waits for ever on a pipe that nobody writes to | Only plain files and folders are handed over |
| With `writable` left out, it gives the right to write | The service always says it for an Open |
| If a file is to be writable and the person cannot write it, registering it fails | `writable` is said only when the person can write every file chosen |
| For a save it always gives the right to write, and to read | An app that replaces a file can read what was in it |
| It turns an app's own path into the real one for `current_folder` and `current_file`, but not for `SaveFiles` | A folder may arrive that Files cannot show. It is a hint, and is passed over |
| The app's `Close` waits for this service's answer | `Close` is answered at once, whatever Files does |
| It asks Flatpak about each file, one after another, before it answers the app | Many files take time after the person has confirmed: to be measured, and the reason for a limit |

## 3. Who may ask

**This service's `FileChooser` interface** answers one caller: the connection that owns `org.freedesktop.portal.Desktop` at that moment. Anyone else gets `AccessDenied`.

- A sandboxed app cannot send to this name at all: the permission ceiling keeps the `org.freedesktop.impl.portal` names from it.
- The check keeps mistakes out. It does not hold against a program of the person's outside a sandbox, and nothing here can: such a program can read the person's files without asking. The rule is [os/docs/service.md](../../../os/docs/service.md)'s, "Who is calling".
- **A change to the older page:** it also asks for the front end's own unit. A program of the person can put itself in any unit's group (measured, same page), so that check would promise more than it holds.

**Files' interface** answers one caller too: the owner of this service's name. The framework also refuses a sandboxed caller, as it does for launches.

**Which app asks** is the front end's word. For a sandboxed app it is reliable. An app outside a sandbox can claim any id, and may have none; the dialog then names no app.

## 4. The messages to Files

Files' own bus name, `com.rougeos.Files`, at `/com/rougeos/Files`, the interface `com.rougeos.FileDialogs1`:

```
Choose (s id, s kind, a{sv} request) -> (s outcome, a{sv} answer)
Close  (s id)
Alive  () -> (as ids)
```

- **`Choose`** is answered when the person is done, or when Files cannot go on. It opens no ordinary window and is no launch.
- **`Close`** takes the dialog away, or keeps it from appearing. Answered at once, also for an id that is not known.
- **`Alive`** gives the ids Files holds, those still being prepared included. The app's own code answers it, not the framework's bus thread.
- **The id** is text that is never used twice: a random part made when the service starts, and a number. Files compares it whole and reads nothing in it.

**None of the three starts Files.** The service has the bus start it first and waits until it owns its name. Files is then one connection, the name's owner at that moment, and every message of the request goes to that connection, marked not to start anything. If the name gets another owner, that Files has ended. So a request that is closed while Files starts was never sent.

**All three go out on one connection, in order.** Files never gets a `Close` before its request, and has no unknown ids to remember.

### The request

`kind` is `open`, `save` or `saveSeveral`. A key that does not apply, or that the app did not give, is left out.

| Key | Type | Kinds | What it is | Limit |
| --- | --- | --- | --- | --- |
| `app` | `s` | all | the asking app's id | 255 bytes |
| `parent` | `s` | all | the asking window's handle, `wayland:...`, as it came | 256 bytes; any other form is left out |
| `modal` | `b` | all | whether the dialog holds the asking window; yes when left out | |
| `title`, `accept` | `s` | all | the app's own words | cleaned, and cut at 256 bytes |
| `folder` | `ay` | all | where to begin. A hint: it may be missing | 4,095 bytes, or left out |
| `picks` | `s` | open | `files` or `folders` | |
| `several` | `b` | open | whether more than one may be chosen; no when left out | |
| `filters` | `a(sa(us))` | open, save | as the portal has them: a name, then patterns (0) and MIME types (1) | 256 filters, 2,048 entries in all, 1,024 bytes an entry; each filter's name cleaned, and cut at 256 bytes |
| `filter` | `u` | open, save | which filter to begin with: its place in `filters`, counted from 0 | |
| `name` | `s` | save | the suggested name. The portal has it as text only | one name, 255 bytes, or left out |
| `file` | `ay` | save | the file that is being saved again | 4,095 bytes, or left out |
| `names` | `aay` | saveSeveral | the names the app wants to save | 1 to 1,000, each one name of at most 255 bytes, none twice |

- **One name** is not empty, not `.` or `..`, and holds no slash and no zero byte.
- **Texts are cleaned** before they are sent: no line breaks, no control characters, nothing that turns the direction of writing around. They are shown as the app's words.
- **What is only a hint is left out** when it is wrong. What the request cannot do without (`filters`, `names`) ends the request when it is past its limit.
- **What Files cannot show is refused, never made simpler.** Files says once, as it registers, what it serves: open files, open folders, save, save several, and filters as a word of their own. The framework's half answers `NotSupported` to anything else, a kind or a key it does not know included, before Files' code sees the request. A request for a folder, or to save several names, must not come back as one plain file (found by Apps, T936). `several` is no such case: it allows more than one item, and an answer with one is right. So where Files cannot show several, of files or of folders, it gets the request without that word. Files and the service can also be of different versions.
- **Filters have to be in the first version.** Most apps send them, so until Files can show them, most requests are refused. An empty list is no filter. They help the person to choose and forbid nothing: by the interface's own text, a file that fits no filter may still be picked.
- **Which filter comes first:** the one in `filter`. Left out: the first of the list. An app may name one filter and send an empty list, to apply that one always: it then goes to Files as a list of one, with `filter` 0. One that is not in the app's own list is left out (the front end refuses such an app already; read).
- **A name that is not text** can come in `file` and in `names`, which are bytes. In a Save dialog whose field holds text only, such a file leaves the field empty, in the right folder: the person types a name, and nothing is saved under a changed name unseen. `saveSeveral` has to carry the bytes.
- **The app's extra menus** (`choices`) are not sent. The service answers them with the app's own first values (decided, the kit coordinator).
- The whole request from the front end is refused past 512 KB, before anything of it is read.

### The answer

`outcome` is `chosen` or `canceled`. With `chosen`:

| Key | Type | What it is |
| --- | --- | --- |
| `folders` | `ah` | the folders the items are in, each held open (`O_PATH`: it leads to the folder, and lists nothing). One at first; at most 32 |
| `items` | `a(uayutt)` | for each item: which folder, its name, what is there, and its device and inode |
| `filter` | `u` | the filter that was in use, counted as in the request. Left out if the request had none, or if it is not one of them |

- **The order** of the items is the order in which the app gets them.
- **An empty name** is the folder itself.
- **What is there:** 0, nothing yet; 1, the item that device and inode name; 2, an item on a file system whose numbers name nothing for long (FAT, exFAT, some network folders). For 0 and 2 the numbers are 0.
- **At most 1,000 items.** The dialog has to say so before the person confirms.
- **An answer that breaks one of these rules** ends the request with an error. A `filter` past the end of the list is only passed over.

| Kind | Items |
| --- | --- |
| `open`, files | one, or several if the request allows it; all are plain files |
| `open`, folders | the same with folders |
| `save` | exactly one. Not there yet, or a plain file that the person has agreed to replace |
| `saveSeveral` | one for each of `names`, in the same order; Files may have changed a name |

**Why a folder is sent open, and the items in it by number.** A name alone can come to mean another file. An open folder cannot come to mean another folder. An open descriptor for each item would say which file is meant, but one message carries 253 descriptors at most, and a person can choose more pictures than that.

Device and inode are **a check against a mistake, and no proof**: ext4, XFS and tmpfs give a number again at once to the next file. They only cover the moment between Files and this service. What proves an item over the time a person takes is compared before that, in Files (section 5).

**Errors** of `Choose`, each `com.rougeos.FileDialogs1.Error.` and:

| | Said by | What the service does |
| --- | --- | --- |
| `NotSupported` | the framework's half, before Files' code sees anything | the request ends |
| `Ending` | the framework's half, when Files is quitting and has not taken the request | starts Files again and sends the request to the next one, within the same 30 seconds |
| `Failed` | either half, for everything else | the request ends |

The asking app is told the same for all that end it. The log says which one it was.

### For Apps

- **Several items** are one ordered list. The first version needs one folder only. More than one is there for a list that shows files of several folders, such as recent files or a search.
- **Several names to save** are a request of their own, `saveSeveral`, with one folder for all of them. Until Files can show it, it answers `NotSupported`.
- **A folder itself, or one selected in it:** both are one item (the empty name, or the folder's name). Which of the two the button means is the dialog's to make clear.
- **Files gives no descriptor.** It gives the framework's half the folder, the names and what it knew of each item, byte for byte; that half opens the folder, compares, and sends.
- **The types** that Files' code uses are in the older page, section 3 (T625).

## 5. How a chosen file is handed over

**In Files, while the dialog is still open.** Files asks for what proves an item (`identifyEntries`) as its row is selected, and never first at the confirmation. When the person confirms, it hands the folder, the names and those identities to the framework's half (`pinChoice`). That half opens the folder anew, compares, and says which items are now another file or gone, **before the dialog closes**. Whether Files then stops or goes on with what is there now is the owner's to say (T929); the messages are the same either way.

| What | Who has it | From | Until |
| --- | --- | --- | --- |
| The identity of the shown folder and of each selected item | Files | the item is selected | it is no longer selected, or the dialog closes |
| The choice: the open folder; for each item its name, device and inode | the framework's half | `pinChoice` has compared | the answer is sent, a new choice takes its place, Files gives it back, the request ends, or `choose` settles without it |
| The same, from the message | this service | the answer comes | the look ends |

- **One choice for a request at a time.** `pinChoice` belongs to its request. A second attempt closes the folder of the first at once, though the dialog stays open, and a result that comes late never takes the place of a newer one. Files can also give a choice back without a new one.
- **Where nothing proves which file it is** (FAT, exFAT, network folders, FUSE), the choice goes on: "cannot tell" is not "changed" (decided, the kit coordinator). Stopping would refuse every file on a USB stick.
- **From the selection on, and not before** (decided, the kit coordinator): what a person chose is what they selected, not what was drawn before that. Taking the identity of every row as the folder is listed would cover that time too. It is done only if a folder of 10,000 rows shows that it costs nothing one can see.

**In the service, when the answer comes.** It asks the kernel for the folder's real path, which has no link in it. Then it looks at each item through the open folder, following no link:

- The path still leads to that folder.
- The item is a plain file, or a folder where folders were asked for, with the device and inode that Files gave, if it gave any. For a new name: nothing is there.
- The person can read it. For a save, the person can write the file that is replaced, or add a file to the folder if the name is new. This is asked through the open folder: this service's own view of the home folder is read-only.
- The number of items fits the request.

If one of these fails, the whole request ends with an error. An answer is never given in part.

**A link is never what is chosen.** A program that can write in a folder can put a link there that is named like a document and leads to a file it may not read itself. So:

- **A link to a file** cannot be chosen in the first version. Its row is there and disabled, in an Open and in a Save, and its name cannot be replaced by a save.
- **A link to a folder** can be walked through. The dialog is then in the real folder and shows that folder's name and place, and what is chosen there is an ordinary item of it.
- **Agreed by Apps, and still to build:** today the list knows only that a row is a link, not what it leads to, so it cannot walk through a folder link. Until it can, no link is chosen or walked through. `pinChoice` and the look refuse a link in any case.

**How the look is made:**

- **It runs on a thread of its own** and has 5 seconds, since a network folder may not answer. Past them the request ends with an error; the thread stays until the disk answers.
- **One look at a time for one mount,** and four in all. The mount's number is read from the descriptor (`/proc/self/fdinfo`), which asks the disk nothing. While a look for a mount is stuck, the next one for it ends at once with an error. So one dead disk takes one thread and not all four.
- **`writable`** is yes when the person can write every chosen file, unless the app says that it only shows files (D239). The service reads that word (`X-Rouge-OpensReadOnly`) from the app's installed entry. No entry: the app has not said it. An entry that cannot be read: reading only.

**In the front end, a moment later.** It opens the path itself and gives the app access. From then on the access goes by folder and name (read): the app gets whatever has that name in that folder. That is what lets an editor save by putting a new file in the old one's place.

**That last step is not ours,** and it must lead to what the service looked at, or to nothing. What it takes is the base system's part (T341). Sandboxed apps are not served before it is settled.

### How long each descriptor lives

| | Opened by | Closed |
| --- | --- | --- |
| The folder, in the framework's half | `pinChoice`, as the person confirms | as in the table above |
| The copy in the service | the bus | when the look ends: 5 seconds at most, or when a disk that did not answer does |
| The copy in an answer that comes too late | the bus | as the message is dropped, unread |

- Nothing is held open for this while the person chooses. So a request that is canceled, closed or lost leaves no descriptor behind.
- The app never gets a descriptor of ours.
- If a descriptor cannot be sent, the request fails like any other.

## 6. The life of a request

The service keeps one record for each request, in one place, changed by one task. A request ends once: whatever comes after that is dropped.

| | Files is being started | Files has the request | The answer is being looked at |
| --- | --- | --- | --- |
| **The app closes it, or ends** | ends; nothing is ever sent | ends; `Close` is sent | ends; the answer is dropped |
| **Files answers** | | the look begins | |
| **Files says it cannot** | | error | |
| **Files says it is ending** | | back to being started, within the same 30 s | |
| **Files ends** | error | error, at once | goes on: the folder is held open |
| **Files does not list it for 15 s** | | error; `Close` is sent | goes on |
| **Too long** | 30 s: error | never: the person may take an hour | 5 s: error |

- **The bus call `Choose` carries no time limit,** and that is said in the code: bus libraries commonly end a call after 25 seconds by themselves. What ends a request is this table alone.
- **One that hangs is asked no more than it can answer:** `Alive` every 5 seconds, one question at a time, and only while a request waits. While Files is known to hang, a new request ends after 2 seconds (tried, with shorter times).
- **`Close` can come right behind its request.** The service takes the calls of this interface in the order they arrive, and records a request before it reads the next call.
- **The front end's call is always answered,** also after `Close`, so that nothing waits there.
- **At most** 4 requests for one app and 16 in all. An app with no id is counted by its connection, which the request's path names. One more ends at once.
- **When this service ends,** the front end tells the apps, and Files sees the name go and closes its dialogs. A request does not survive a restart of the service.
- **Before the session is up,** or after it, there is nobody to choose: Files cannot start, and the request ends as a start that failed.
- **The other interfaces go on.** This one has its own task and its own state, and shares no lock with the settings portal. All that waits (Files, the disk) is off the thread that answers.

## 7. When it ends without a file

| | The app is told | The person sees |
| --- | --- | --- |
| The person cancels or closes the dialog | 1 | the dialog closes |
| Files hangs | 2, after 15 s at most | the dialog stays until Files goes on or is quit |
| Files crashes | 2, at once | the dialog disappears |
| Files does not start | 2, after 30 s at most | nothing ever appears |
| The chosen file cannot be handed over | 2 | the dialog has closed already |
| Too many requests | 2, at once | nothing |

**The app is told, and most apps will not say so.** The portal has one number for all of this, 2, and no room for a reason. GTK 3, GTK 4, Qt 6 and Firefox each treat 2 exactly as a cancel (read in their sources, 2026-12-23): GTK 4 even reports "Dismissed by user". So D504's "an error, not silence" holds on the bus and not on the screen.

**Proposed: the desktop says it itself**, in one short notice that names the app and what to do: "Firefox asked for a file, but Files is not responding. Try again." It is shown for every row above but the first and the last. This is a question for the owner (section 11). Until there is something to show it with, it is a line in the journal.

## 8. What an app learns, and what it keeps

**A sandboxed app that gets a file:**

- It gets a path of its own, such as `/run/user/1000/doc/1a2b3c4d/Report.pdf`. It sees that file's name, and nothing else of its folder.
- **It can find out the real path** (read): the front end's document store tells an app the full path of each file it was given. So the app learns the names of the folders above it, the person's account name among them. Nothing in this service can keep that back.
- If the app may see the folder anyway, it gets the plain path.
- For a save, it gets the name the person settled on. If that replaces a file, it can read the old one first.
- It gets the filter in use, and its own extra menus' first values.

**It keeps the access** (read): through a restart of the app and of the machine, until somebody takes it back. Nothing in the desktop shows or takes back such access today.

**What it is not told:**

- why a request ended, beyond "canceled" or "ended";
- whether the folder or file it suggested exists;
- what the person looked at, tried, or left out.

**An app outside a sandbox** gets the plain path, and could read the file anyway.

## 9. Threats

For the outside readers.

- **What this service can do that the asking app cannot:** make the front end give the app a file. So it answers only with what Files sent for that one request, looked at once more, and only while the request is open.
- **What the asking app controls:** every value in the request's table, and when it closes. All are bounded, texts are cleaned, and none goes into the log. None is used as a path here: `folder` and `file` go to Files as hints.
- **An app that asks again and again** can show dialogs without end, four at a time. Each one names the app, and quitting the app ends them. No more is done about it at first.
- **An app that closes a request as the person confirms** gets nothing: the record is gone, and the answer is dropped.
- **An answer for another request** cannot be taken for this one: ids are never used twice.
- **What Files controls:** which files are given. Files runs as the person and can read all of them, so it is trusted with the choice. The look (section 5) holds it to the request's kind and number, and keeps a mistake in it from giving more than one confirmed choice.
- **Another program in the chosen folder** can replace the item before the look. Then the request ends with an error. Later replacements are section 5's.
- **When it cannot tell** (the look fails, the caller's connection cannot be matched): no.

## 10. Checks

**The service's half, with a stand-in for Files and the real front end:**

- Open one file, several, a folder, the shown folder itself; save a new name, over a file, and several names. The app gets exactly these, in order.
- Names that are not text, with spaces, percent signs, and of 255 bytes.
- Canceled; closed before Files runs, while it starts, with the dialog up, at the same moment as the confirmation, and right behind the request.
- A Files that hangs, crashes, never starts, loses a request, answers twice, answers late, or answers for another id. The next request works.
- An answer that does not fit: too many items, a link to a file, a link put in the place of a chosen file, a pipe, a folder for a file, an item replaced since, a file the person cannot read, a deleted folder, a path in place of a name.
- A file the person cannot write, and an app that only shows files.
- A choice that has changed, and a second one in the same dialog: the first folder is closed at once, and a late result of the first is not sent.
- A USB stick (FAT), where the numbers may change with nothing changed: open and save both work.
- A Files that is quitting as the request comes: the next one gets it, and only that one. A Files that ends as it starts.
- A caller that is not the front end. Every limit of section 4, one past it.
- A folder on a mount that does not answer, and a good one beside it: the first ends after 5 seconds, a second one there at once, the good one is served all along. Then the dead mount answers again, and is served.
- A request that stays open past 25 seconds, and past two minutes.
- The settings portal answers as fast as before during all of it. No descriptor and no thread is left at the end.
- Each check is seen to fail with its cause put in.

**With the real Files, on the image:** a GTK app, a Qt app, Firefox and a sandboxed app each open and save a file; the sandboxed one cannot reach the file next to it. The cases of the older page's section 9 for the asking window come with T664.

**To measure:** from the request to the dialog, with Files running and not; from the confirmation to the app's answer, for 1, 100 and 1,000 files; what one waiting request costs at rest.

## 11. Open

| | Whose | Lean |
| --- | --- | --- |
| **A folder that a person picks for an app:** what may the app do with what is in it? D239 left it open, and D190 allows folders through this dialog | the owner | Read and save everything in it, as with a file. The whole home folder cannot be picked: that access has its own question (D190) |
| **Who says that a dialog failed,** as most apps will not (section 7) | the owner | The desktop, in a short notice |
| **A file replaced between the choice and the access** | the owner, T929 | Stop, in the dialog |
| **Access that stays:** where a person sees and takes back the files an app was given | the kit coordinator to place | Settings, beside the app's other permissions |
| **The front end's last step** (section 5) | the OS coordinator, T341 | |
| **A dialog when the person quits Files** | Apps | The dialogs end with it, with 2 |
| **The numbers** of sections 4 and 6 | set by measurement, with T659 | |

**Left out at first:** the app's extra menus in the dialog, Open With (it is a request of its own, T625), and any limit on how often an app may ask.

## 12. Who builds what

| | Who |
| --- | --- |
| This service's half: the interface, the records, the look | T935 |
| The framework's half in Files: the three messages, the signal for each request, `pinChoice` | T625's agent, once this page is accepted |
| The dialog, the shared folder list, filters, the limit of 1,000, `saveSeveral` | Apps (T659, T936) |
| The asking window: parent, hold, focus | T664 |
| `FileChooser` in `rouge.portal` and `rouge-portals.conf`, the unit, the checks on the image, the front end's last step | the base system (T341) |
