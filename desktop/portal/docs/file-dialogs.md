# Open and Save for another app: what passes between this service and Files

The design page of T935. An app asks to open or save a file, this service takes the request, Files shows the dialog, and the answer goes back. **This service's half is built** (`src/bus.rs`, `src/dialogs.rs` and `src/dialogs/`) and checked with a stand-in for Files (section 10). Files' half is not, and the image does not offer the dialogs yet. Apps, the kit coordinator, T625's agent and both outside readers have read this page; their findings are worked in.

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
6. The service answers the front end with addresses. The front end gives the app access to them.

The service draws nothing, reads none of the person's files, and gives no access itself.

## 2. What the front end does by itself

Read, unless it says otherwise. These shape the rest.

| What it does | What follows for us |
| --- | --- |
| It takes **addresses** (`file:`) from the service, never descriptors | The service hands over the kernel's own path, with every byte that an address cannot hold written as `%` and two digits |
| A file it cannot open or register is left out, and the app is still told "done" (0) | The service checks first that the person can read each one. For `SaveFiles` the names and the answers would no longer match: so it is not offered (section 4) |
| With `writable` left out, it gives the right to write | The service always says it for an Open |
| It registers every chosen file with a descriptor of its own, so one that the person cannot write is not refused and none is left out: the app reads it, and the file system refuses its save (tried on 1.22.2, T2782) | `writable` is said when the person can write any file chosen: each keeps its own right |
| For a save it always gives the right to write, and to read | An app that replaces a file can read what was in it |
| It turns an app's own path into the real one for `current_folder` and `current_file`. Any other path goes through as the app wrote it | Where a dialog begins can be the app's idea, in any folder. So Files shows the whole place of a save (section 4) |
| Byte texts (`current_folder`, `current_file`, `files`) end with a zero byte | It is taken off before anything is measured or compared |
| The app's `Close` waits for this service's answer | `Close` is answered at once, whatever Files does |
| It asks Flatpak about each file, one after another, before it answers the app | Many files take time after the person has confirmed: to be measured, and the reason for a limit |

## 3. Who may ask

**This service's `FileChooser` interface** answers one caller: the connection that owns `org.freedesktop.portal.Desktop` at that moment. Anyone else gets the error for an interface that is not there. The same holds for `Close` on a request, which is another interface at another path.

- **This is decided where a message is read from the bus,** before it can wait in the dialogs' queue. The same holds for answers: only one that is waited for, from the connection that was asked or from the bus itself, comes in. So nobody else can fill that queue, and hold up the other interfaces with it.

- A sandboxed app cannot send to this name at all: the permission ceiling keeps the `org.freedesktop.impl.portal` names from it.
- The check keeps mistakes out. It does not hold against a program of the person's outside a sandbox, and nothing here can: such a program can read the person's files without asking. The rule is [os/docs/service.md](../../../os/docs/service.md)'s, "Who is calling".
- **A request belongs to that one connection.** When it goes away, all its requests end (section 6). A new front end cannot answer for the old one.
- **A change to the older page:** it also asks for the front end's own unit. A program of the person can put itself in any unit's group (measured, same page), so that check would promise more than it holds.

**Files' interface** answers one caller too: the owner of this service's name. The framework also refuses a sandboxed caller, as it does for launches.

**Which app asks** is the front end's word. For a sandboxed app it is reliable. An app outside a sandbox can claim any id, and may have none; the dialog then names no app. The id is one plain name: with a slash, a zero byte, or as `.` or `..` it counts as none.

## 4. The messages to Files

Files' own bus name, `com.rougeos.Files`, at `/com/rougeos/Files`, the interface `com.rougeos.FileDialogs1`:

```
Choose (s id, s kind, a{sv} request) -> (s outcome, a{sv} answer)
Close  (s id)
Alive  () -> (a(su) requests)
```

- **`Choose`** is answered when the person is done, or when Files cannot go on. It opens no ordinary window and is no launch.
- **`Close`** takes the dialog away, or keeps it from appearing. Answered at once, also for an id that is not known.
- **`Alive`** gives every request that Files has been sent and has not answered, and for each a number: where it is.
  - 0: Files prepares the dialog. Nothing is on the screen yet, or Files has not begun.
  - 1: the person has the dialog. Its first picture is on the screen, and it is up. That stays so while it reads a folder, matches a filter, or `pinChoice` compares: the person can cancel.
  - 2: Files hands over. The dialog has closed, and the answer is on its way. If it was not taken and the dialog comes back, it is 1 again.
  - Files' own code says only whether the person has the dialog. The framework's half says 2 for a no once `pinChoice` was called for the request, or once it has said 1 for it. One word for "not yet" and "not any more" hid a dialog that was confirmed between two questions (found by an outside reader).
  - The app's own code answers, not the framework's bus thread, and first once Files is ready to take requests. When that code breaks off, the framework's half answers with what it knows itself.
- **The id** is text that is never used twice: a random part made when the service starts, and a number. Files compares it whole and reads nothing in it.

**None of the three starts Files.** The service has the bus start it first and waits until it owns its name. So a request that is closed while Files starts was never sent. Files is then one connection, the name's owner at that moment, and every message of the request goes to that connection, marked not to start anything.

**If the name gets another owner, or none, that Files has ended,** also when its connection stays:

- What it has gets 2 seconds, for an answer that is on its way. Then it ends with an error, and that connection gets the `Close`.
- Meanwhile only that connection counts for it. What the next Files answers to `Alive` says nothing about it.
- A request whose dialog the person had is not handed on to the next Files.

**All three go out on one connection, in order,** so Files never gets a `Close` before its request. For that to help, the framework's half records a request as it takes `Choose` off the bus, before it queues or passes on anything.

**`Close` ends the call too.** The framework's half answers the waiting `Choose` at once, by itself, and takes the hold off the asking window, also when Files' own code answers nothing any more. It does the same when this service's name goes away.

### The request

`kind` is `open`, `save` or `saveSeveral`. A key that does not apply, or that the app did not give, is left out.

| Key | Type | Kinds | What it is | Limit |
| --- | --- | --- | --- | --- |
| `app` | `s` | all | the asking app's id | 255 bytes |
| `parent` | `s` | all | the asking window's handle, `wayland:...`, as it came; where the app named none, one the compositor gives ("A request that names no window") | 256 bytes; any other form counts as none |
| `modal` | `b` | all | whether the dialog holds the asking window; yes when left out | |
| `title`, `accept` | `s` | all | the app's own words; in `accept` without the mark (`_`) before a key's letter | cleaned, and cut at 256 bytes |
| `folder` | `ay` | open, save | where to begin. A hint: it may be missing | 4,095 bytes, or left out |
| `picks` | `s` | open | `files` or `folders` | |
| `access` | `s` | open | offer the person the choice between `save` (reading and saving) and `read` (reading only), and begin with this one. Left out: no choice (section 13) | always `save` today |
| `several` | `b` | open | whether more than one may be chosen; no when left out | |
| `filters` | `a(sa(us))` | open, save | as the portal has them: a name, then patterns (0) and MIME types (1) | 256 filters, 2,048 entries in all, 255 bytes an entry; each filter's name cleaned, and cut at 256 bytes |
| `filter` | `u` | open, save | which filter to begin with: its place in `filters`, counted from 0 | |
| `name` | `s` | save | the suggested name. The portal has it as text only | one name, 255 bytes, on one line and without what turns the direction of writing, or left out |
| `file` | `ay` | save | the file that is being saved again | 4,095 bytes, or left out |
| `names` | `aay` | saveSeveral | the names the app wants to save | 1 to 1,000, each one name of at most 255 bytes, none twice |

- **Byte texts** lose one zero byte at their end, if they have it, before anything else. The limits count what is left, and a zero byte anywhere else makes it wrong.
- **One name** is not empty, not `.` or `..`, and holds no slash and no zero byte.
- **Texts are cleaned** before they are sent: no line breaks, no control characters, nothing that turns the direction of writing around. They are shown as the app's words.
- **What is only a hint is left out** when it is wrong. What the request cannot do without (`filters`, `names`) ends the request when it is past its limit.
- **What Files cannot show is refused, never made simpler.** Files says once, as it registers, what it serves: open files, open folders, save, save several, and filters as a word of their own. The framework's half answers `NotSupported` to anything else, a kind it does not know included, before Files' code sees the request. A key it does not know is passed over (section 13). A request for a folder, or to save several names, must not come back as one plain file (found by Apps, T936). `several` is no such case: it allows more than one item, and an answer with one is right. So where Files cannot show several, of files or of folders, it gets the request without that word. Files and the service can also be of different versions.
- **Filters have to be in the first version.** Most apps send them, so until Files can show them, most requests are refused. An empty list is no filter. They help the person to choose and forbid nothing: by the interface's own text, a file that fits no filter may still be picked. Matching a pattern takes at most its length times the name's (T940, T942): no pattern can hold Files up.
- **Which filter comes first:** the one in `filter`. Left out: the first of the list. An app may name one filter and send an empty list, to apply that one always: it then goes to Files as a list of one, with `filter` 0. One that is not in the app's own list is left out (the front end refuses such an app already; read).
- **A name that is not text** can come in `file` and in `names`, which are bytes. In a Save dialog whose field holds text only, such a file leaves the field empty, in the right folder: the person types a name, and nothing is saved under a changed name unseen. `saveSeveral` has to carry the bytes.
- **The app's extra menus** (`choices`) are not sent. The service answers each with the value the app wants to begin with; if it names none, with the first of its list; for a check mark, which has no list, with `false`.
- **Several names to save (`SaveFiles`) are not offered at first** (decided, the kit coordinator): the front end can lose which answer belongs to which name (section 2). The service ends such a request at once. When it comes, the folder that the app names in it is dropped, for every app.
- **The whole place of a save is on the screen**, before the person confirms, when the app named the folder (decided, the kit coordinator). A name alone does not say that a file would go to a folder of settings.
- **No key and no click confirms in the first 500 ms** (decided, the kit coordinator) after the dialog is shown, and again after it gets the keyboard without a press on it. A key that was already down does not count. Otherwise an app could wait for a Return in its own window, ask, and have the next Return confirm a dialog nobody has seen.
- **The arguments of a message are at most 512 KB,** whatever the single limits add up to. Both halves refuse more.
  - This service takes 511 KB from the front end, for what it adds itself (the id, and some words) must fit too.
  - It measures a message where it is read from the bus, by the length in its first 16 bytes. A longer one is read past without being kept, and gets an error. Our bus library would hold up to 128 MB first (read), and it lets us put that reading in its place (read).
  - The header has the same limit by itself. Past it nobody can be answered, for the header says who asked.
- **The answer to the front end has no such limit.** It can be some 13 MB: 1,000 addresses, in which each byte of a path can be three.

### The answer

`outcome` is `chosen` or `canceled`. With `chosen`:

| Key | Type | What it is |
| --- | --- | --- |
| `folders` | `ah` | the folders the items are in, each held open (`O_PATH`: it leads to the folder, and lists nothing). **One** at first; never more than 16, which is what our bus carries in one message |
| `items` | `a(uayutt)` | for each item: which folder, its name, what is there, and its device and inode |
| `filter` | `u` | the filter that was in use, counted as in the request. Left out if the request had none, or if it is not one of them |
| `access` | `s` | what the person left the choice at: `save` or `read`. Only where the request had it; anything else there, or nothing, is reading only |

- **The order** of the items is the order in which the app gets them.
- **An empty name** is the folder itself. It is right only where folders were asked for.
- **What is there:** 0, nothing yet; 1, the item that device and inode name; 2, an item on a file system whose numbers name nothing for long (FAT, exFAT, some network folders). For 0 and 2 the numbers are 0. The service takes a 2 only where the file system is not one of those with lasting numbers (btrfs, ext4, XFS, tmpfs). One that does not say what it is counts as one of those.
- **At most 1,000 items.** The dialog has to say so before the person confirms.
- **An answer that breaks one of these rules** ends the request with an error. A `filter` past the end of the list is only passed over.

| Kind | Items |
| --- | --- |
| `open`, files | one, or several if the request allows it; all are plain files |
| `open`, folders | the same with folders |
| `save` | exactly one. Not there yet, or a plain file that the person has agreed to replace |
| `saveSeveral` (later) | one for each of `names`, in the same order and in one folder. Files may have changed a name; no two are the same, also when capitals are not counted. For each one that is there already, the person has agreed to replace it |

**Why a folder is sent open, and the items in it by number.** A name alone can come to mean another file. An open folder cannot come to mean another folder. An open descriptor for each item would say which file is meant, but a message on our bus carries 16 (its default; to be read on the image), and a person can choose more pictures than that.

Device and inode are **a check against a mistake, and no proof**: ext4, XFS and tmpfs give a number again at once to the next file. They only cover the moment between Files and this service. What proves an item over the time a person takes is compared before that, in Files (section 5).

**Errors** of `Choose`, each `com.rougeos.FileDialogs1.Error.` and:

| | Said by | What the service does |
| --- | --- | --- |
| `NotSupported` | the framework's half, before Files' code sees anything | the request ends |
| `Ending` | the framework's half, when Files is quitting and has not begun with the request. Once it has, it is `Failed`: a person who quits Files does not want it back | waits until that Files is gone, starts the next one and sends it the request, within the same 30 seconds |
| `Failed` | either half, for everything else | the request ends |

The asking app is told the same for all that end it. The log says which one it was.

### For Apps

- **Several items** are one ordered list. The first version needs one folder only. More than one is there for a list that shows files of several folders, such as recent files or a search.
- **Several names to save** are a request of their own, `saveSeveral`, with one folder for all of them, and come later.
- **A folder itself, or one selected in it:** both are one item (the empty name, or the folder's name). Which of the two the button means is the dialog's to make clear.
- **Files gives no descriptor.** It gives the framework's half the folder, the names and what it knew of each item, byte for byte; that half opens the folder, compares, and sends.
- **The types** that Files' code uses are in the older page, section 3 (T625).

### A request that names no window

An app may send an empty `parent_window`, or one of another system's form. The dialog would then be a window of
Files' alone, which opens behind the window in front (`desktop/compositor/docs/activation.md`). So the service asks
the compositor which window it goes over (`rouge_parent_v1`, `src/dialogs/parent.rs`), by the app id that the front
end gave and by the process that asked, and passes the handle on as the request's `parent`. To Files it is a parent
like any other. The process is the one that the bus names for the connection that asked the front end, whose name the
front end writes into the request's path; a program outside a sandbox is found by it (T3005).

A number can be used again by another process. So the service asks the bus for the connection's process with its
descriptor (`GetConnectionCredentials`: `ProcessID` and `ProcessFD`, which our bus gives), and the answer counts only
if that process still runs when it comes. A bus that gives no descriptor: no process is told.

- **When:** at once as the request comes, while the person is still where they asked from. Files is asked once
  the answer is there.
- **How long it waits:** 250 ms at most from the request (`ASK_WITHIN`). No answer, no such global, or "none":
  the request goes on with no parent, and a later answer is dropped. A request that ends stops its question.
- **How many at once:** 8 (`LOOKUPS`), each on a connection; the others wait their turn inside their own 250 ms.
  With 64 dialogs open the service has 64 connections for handles, one for the screen-on list, 8 for these
  questions, of the 128 that the compositor takes from one process: more than 50 stay for its other questions.
- **At the limit:** the compositor keeps 64 handles for the service, and 64 uses of them for Files, as many as
  there can be requests. With 64 open, one that comes as another ends may be asked before the compositor has
  taken the ended one's handle back, and then has no parent, as any request with none. Room for twice as many
  would raise what every app may hold, for one dialog in that one moment.
- **The handle is the request's:** a connection for each request, open as long as the request is. Its end
  withdraws the handle: answered, closed, or the front end or the service gone.
- **Which window**, and when there is none: `activation.md`, "A dialog that names no window".

## 5. How a chosen file is handed over

**In Files, while the dialog is still open.** Files asks for what proves an item (`identifyEntries`) as its row is selected, and never first at the confirmation. When the person confirms, it hands the folder, the names and those identities to the framework's half (`pinChoice`). That half opens the folder anew, compares, and says which items are now another file or gone, **before the dialog closes**. Whether Files then stops or goes on with what is there now is the owner's to say (T929); the messages are the same either way.

| What | Who has it | From | Until |
| --- | --- | --- | --- |
| The identity of the shown folder and of each selected item | Files | the item is selected | it is no longer selected, or the dialog closes |
| The choice: the open folder; for each item its name, device and inode | the framework's half | `pinChoice` has compared | the answer is sent, a new choice takes its place, Files gives it back, the request ends, or `choose` settles without it |
| The same, from the message | this service | the answer comes | the look ends |

- **What has changed is never part of a choice.** `pinChoice` gives a choice only when nothing changed. Otherwise it says what did, and gives none. To go on with what is there now, Files asks for its identity again and calls once more. So a changed item cannot slip through because nobody looked at the list. *(A change to T625's types.)*
- **A new name that is there by now** counts as changed.
- **What the person may not read is said while the dialog is open** (T2840). `pinChoice` answers `notReadable` with the items to be opened that the kernel refuses to them, files and folders, and gives no choice. It asks the kernel and opens nothing. This service still looks itself, after the answer. A save over such a file is not held up here.
- **A save looks at what the disk would do with it** (T2468). A new name that FAT, exFAT or NTFS must not be given is refused (`nameRefused`). A file to be saved over on NTFS needs room beside it, its own size and 8 MiB (`noRoom`, or `roomUnknown` where the disk does not say): with none left, the driver can lose the old file. No choice is held after any of them. It is no promise: another program can take the room afterwards.
- **`pinChoice` has the look's times** (below), counted in the same steps: 5 seconds in which it got no further, and 30 in all. One try at a time for one mount, and the next waits its turn: two dialogs confirmed at the same moment on one disk are no fault. Past them the dialog says that the folder does not answer, and stays. Until then it shows that it is at work, and can be canceled.
- **One choice for a request at a time.** `pinChoice` belongs to its request. A second attempt closes the folder of the first at once, though the dialog stays open, and a result that comes late never takes the place of a newer one. Files can also give a choice back without a new one.
- **Where nothing proves which file it is** (FAT, exFAT, network folders, FUSE), the choice goes on: "cannot tell" is not "changed" (decided, the kit coordinator). Stopping would refuse every file on a USB stick.
- **What Files holds open is also compared** (`holdEntries` of `@rouge-kit/fs`, T2137), from the selection to the confirmation. Files hands the holds to `pinChoice` with the identities, and a held item that is no longer what has its name is changed, on a FAT or an exFAT volume too. A hold that was let go of, as at an eject, says nothing: the answer is that the folder is gone. Without a hold the line above is what happens, and no choice is refused for lack of one.
- **From the selection on, and not before** (decided, the kit coordinator): what a person chose is what they selected, not what was drawn before that. Taking the identity of every row as the folder is listed would cover that time too. It is done only if a folder of 10,000 rows shows that it costs nothing one can see.

**In the service, when the answer comes.** It asks the kernel for the folder's real path. Then it looks at each item through the open folder, following no link:

- What Files sent open is a folder, has not been deleted, and the path leads to it.
- The item is a plain file, or a folder where folders were asked for, with the device and inode that Files gave, if it gave any. For a new name: nothing is there.
- The person can read it. For a save, the person can read the folder, which is what the front end opens then (read), and can write the file that is replaced, or add a file to the folder if the name is new. This is asked through the open folder: this service's own view of the home folder is read-only. It gives the right answer there, also for a file the person may use only through a group (section 10); on the image it is **still to be seen**.
- The number of items fits the request.

**A folder that is moved in this moment** is still the folder the person chose, and the file belongs in it. So the app gets the place it has now, and that is no error (accepted; asked by an outside reader). Moved while the look is at its items, the request ends with an error.

If one of these fails, the whole request ends with an error. An answer is never given in part.

**A link is never what is chosen.** A program that can write in a folder can put a link there that is named like a document and leads to a file it may not read itself. So:

- **A link to a file** cannot be chosen in the first version. Its row is there and disabled, in an Open and in a Save, and its name cannot be replaced by a save.
- **A link to a folder** is a row like any other, and to open it walks into the real folder (decided, the kit coordinator; T947). The dialog then shows that folder's name and place, and what is chosen there is an ordinary item of it. With such a link alone selected, the dialog's button walks in too; with several rows and a link among them it is disabled. So a link is never in an answer.
- **Still to build** (Apps): today the list knows only that a row is a link, not what it leads to. Until it does, no link is chosen or walked through. `pinChoice` and the look refuse a link in any case.

**How the look is made:**

- **It runs on a thread of its own,** and so does every other question to a disk. If no thread can be had, the request ends with an error; nothing else does.
- **It ends after 5 seconds in which it got no further,** and after 30 in all. The folder is one step, and then each item. So 1,000 files on a slow network folder have their time, and a dead one is found out. When the request ends, the look stops before its next item.
- **One look at a time for one mount,** and four in all. The mount's number is read from the kernel, without asking the disk. The next one waits its turn, as long as the one before it gets on; its own 30 seconds run meanwhile. When that one stands still for 5 seconds, what waits behind it ends too, and from then on every further look there ends at once with an error, until the disk answers.
- **When all four stand still, every further look ends at once with an error,** also for a good disk, until one of the dead ones answers. A thread that waits for a disk cannot be taken back. This is accepted: it takes four dead disks at the same time, and the settings portal goes on.
- **`writable`** is yes when the person can write at least one chosen item, and the app may save what it is given (section 13). Two things say so: the app's installed entry, and what the person chose in the dialog.
- **The entry is read before Files is asked,** as the request begins, on a thread of its own, while Files starts. Four are read at a time, and the next one waits its turn. For 5 seconds from the request at most, as long as a disk may stand still; past them the dialog comes without the choice, the app can only read, and the journal says which app it was. The same for an entry that is there and cannot be read. A save reads no entry, nor does a request of an app without an id.

**What no app is given at all, file or folder** (T2983, T2984). The account's folder, Home, holds `files` (what the person sees as Files), `apps`, `config` and `trash`, on one mount. No app is given anything of Home that is not in Files: not a file in it, not a file to save over, not a new name, not a folder. So never Home itself, the settings and keys, the apps' folders or the Trash, nor anything in them.

- **It goes by the folder that Files holds open,** never by its name: from it each parent is opened in turn, until Files (given) or the account's folder (refused) is reached by device and inode. A typed path, `..`, a link in Files that leads there and a dragged item all end at such a folder.
- **A folder moved to the Trash between Files' look and this one** is refused, as it is in the Trash by then. One moved during this look has another path at its end, which is refused too.
- **No mount or device number is used to tell the four from Files:** they share one mount, and `trash` and `files` one device.
- The framework's half (`pinChoice`) has the same rule and answers `notAllowed`, so that the dialog is still open to say so.

**Which folders an app can be given** (decided: that Files as a whole is not, the owner; the rest, the kit coordinator). An app gets a folder with all that is in it. So the service has a list of what may be given, and refuses all else:

- **A folder inside Files,** at any depth: `files` in the account's folder. Not Files as a whole, and not a hidden folder directly in it, nor anything in that one.
- **A folder on an external disk,** in `/run/media/<account>/<volume>/`, a btrfs subvolume on it too. Never the disk as a whole (D456).
- **A disk or a network share in `/var/mnt/`, or a folder on it,** whole ones too: D456 speaks of external disks alone.
- **So never:** `/` and every folder above Files, the settings and keys (`config`), the apps' own folders (`apps`) and the Trash (`trash`) beside it, and the system's.
- **Files is known by its device and inode, not by its path:** the service compares each folder above the chosen one with it, and the chosen one too. So another way to Files does not give it as a whole, nor what is hidden in it. What cannot be told is refused.
- **A disk's top is known by the mount, not only by its path:** the folder is the root of a mount (`statx`), and what it shows is also what is mounted in `/run/media` (the kernel's list of mounts). So a second view of it, or a bind mount in Files or elsewhere, is refused too. A folder on it that is mounted somewhere by itself is still a folder on it. Both this and the path's own rule have to agree before a folder is given.
- **Files at the top of a disk are opened and saved as ever.** The rule is about a folder that an app asks for, not about the folder that a chosen file is in.
- **The whole request ends with an error** when one of several folders is refused. It should not come to that: Files goes by the same list, and says in the dialog that this folder cannot be given, in place of a dead button (decided, the kit coordinator).
- **Still to do for the top of a disk:** `pinChoice` answers `notAllowed` there, as the look does. The words in the dialog for that, that a folder on the disk has to be chosen, are the Apps team's, in Files.
- **A mounted disk that dies between the confirmation and the look** counts as the disk it is mounted in, for as long as it is dead: with one mounted inside Files, choices in Files then fail too. Accepted: `pinChoice` has just had an answer from it.

**The front end** then gives the app access, by folder and name (read). That is what lets an editor save by putting a new file in the old one's place.

**Sandboxed apps wait for the front end's last step.** It is the base system's part (T341), and has to be shown on the image before they are served.

### How long each descriptor lives

| | Opened by | Closed |
| --- | --- | --- |
| The folder, in the framework's half | `pinChoice`, as the person confirms | as in the table above |
| The copy in the service | the bus | when the look ends: 30 seconds at most, or when a disk that did not answer does |
| The copy in an answer that comes too late | the bus | as the message is dropped, unread |

- Nothing is held open for this while the person chooses. So a request that is canceled, closed or lost leaves no descriptor behind.
- The app never gets a descriptor of ours.
- If a descriptor cannot be sent, the request fails like any other.

## 6. The life of a request

The service keeps one record for each request, in one place, changed by one task. A request ends once: whatever comes after that is dropped.

| | Files is not ready | Files is at work on it | The person has the dialog | The answer is looked at |
| --- | --- | --- | --- | --- |
| **The app closes it, or ends** | ends; nothing is ever sent | ends | ends | ends; the answer is dropped |
| **The front end goes away** | the same | the same | the same | the same |
| **Files: chosen** | | the look begins | the look begins | |
| **Files: canceled** | | ends, with 1 | ends, with 1 | |
| **Files: `NotSupported`, `Failed`, an answer that breaks a rule, any other error of the bus** | | error | error | |
| **Files: `Ending`** | | back to "not ready" | error | |
| **Files ends** | error, unless it is the old one that was ending, or one that was ready while the app's entry was still read: the next one is asked | error | error | goes on: the folder is held open |
| **No answer to `Alive` for 15 s** | | error, for all requests of this Files | the same | goes on |
| **`Alive` answers without it for 15 s** | | error, for this one alone | the same | goes on |
| **The look before it at the same disk stands still** | | | | error, at once |
| **Too long** | 30 s from the request to the shown dialog, in all: error. 5 s of them at most for the app's entry: then without it | the same; 10 s when it hands over a choice | never: the person may take an hour | 5 s with no step done, 30 s in all: error |

**When a request ends, all of it goes:** the front end's call is answered, the waiting `Choose` is given up, descriptors are closed, and the request's path is free again. If Files had it and did not end it itself, Files gets `Close`.

**Files is ready** when it has answered `Alive` for the first time, not when it has its name. If the bus says at once that it cannot start Files, the request ends at once.

**After `Ending`,** the service notes which connection said it and waits until that one has lost the name. Only then does it have the bus start Files: earlier, the bus would find the old one still there and start nothing. The answer and the loss of the name can come in either order.

**`Ending` can be said to `Alive` too,** by a Files that quits with the question open. It counts the same for what waits, and what Files has gets answers of its own. Any other error to `Alive` from a Files that has said `Ending` ends nothing at once. But it lists no request, so one that this Files still has ends after 15 seconds of such errors, as in the table.

**A Files that has given its name away** has 2 seconds for what it still has, whatever the next one says, and also when that one goes too.

**It is not waited for without end.** One that still has its name after 5 seconds is asked again: a person can take back that they quit it.

**A Files that hangs** is known as such from the 15 seconds until it answers any `Alive`, or until another Files has the name. For one that has never answered, still starting, it is 30 seconds.

- The last question stays open, also when no request waits. Its answer clears the mark.
- A new request meanwhile sends nothing but that question, if none is open, and ends after 2 seconds without an answer. So nothing piles up in Files.

**And in every state:**

- **The bus calls `Choose` and `Alive` carry no time limit,** and that is said in the code: bus libraries commonly end a call after 25 seconds by themselves. What ends a request is this table alone.
- **`Alive` is asked every 5 seconds,** one question at a time, and only while a request waits.
- **Before the 30 or the 10 seconds of the table end a request, it is asked once more** and has 2 seconds to answer: a dialog shown in the last moment counts (found by Apps). That question goes out also while another one is open, for the answer to an older one says how it was then. So Files can have 65 of them at most, and an answer to one counts for those before it.
- **The 10 seconds begin** when the service first hears a 2, whatever it heard before.
- **`Close` goes to the connection that has the request,** also when Files' name is another one's by now.
- **`Close` can come right behind its request,** on another interface and another path. So both go through one place, in the order they arrive, and no object is made for a request. A request's path is free for the next one as soon as `Close` is answered.
- **The front end's call is always answered,** also after `Close`, so that nothing waits there.
- **At most** 8 requests for one app. An app that has none open always gets one, up to 64 in all; one that has some gets another while fewer than 16 are open. All apps with no id share one app's part. One more ends at once. Only a program outside a sandbox can make up names: accepted, for the person sees the dialogs.
- **An app that asks too often is refused at once,** without Files: more than 4 requests at a stroke, then more than one a second. So one app cannot keep Files or this service busy with requests it closes again. A program with no id is counted by its connection to the bus, so one does not use up what the others may ask. 64 are counted at a time, each by itself. New names beyond that count as one together, and those that were there keep their own count.
- **When this service ends,** the front end tells the apps, and Files sees the name go and closes its dialogs. A request does not survive a restart of the service.
- **Before the session is up,** or after it, there is nobody to choose: Files cannot start, and the request ends as a start that failed.
- **A bus that takes nothing for 10 seconds** ends this program, and it is started again. Until then nothing of it could go on: no answer, no end, no question.
- **The other interfaces go on.** This one has its own task and its own state, and shares no lock with the settings portal. All that waits (Files, the disk) is off the thread that answers. That is one thread, as today.

## 7. When it ends without a file

| | The app is told | The person sees |
| --- | --- | --- |
| The person cancels or closes the dialog | 1 | the dialog closes |
| Files hangs | 2, after 20 s at most: 15 s from the next question | the dialog stays until Files goes on or is quit |
| Files crashes | 2, at once | the dialog disappears |
| Files does not start, or shows no dialog | 2, after 30 s at most | nothing ever appears |
| The chosen file cannot be handed over | 2 | the dialog has closed already |
| Too many or too many at once, or a request that breaks a rule or is not served | 2, at once | nothing |

**The app is told, and most apps will not say so.** The portal has one number for all of this, 2, and no room for a reason. GTK 3, GTK 4, Qt 6 and Firefox each treat 2 exactly as a cancel (read in their sources, 2026-12-23): GTK 4 even reports "Dismissed by user". So D504's "an error, not silence" holds on the bus and not on the screen.

**Decided (the owner, 2026-12-26): the desktop says it itself**, in one short notice that names the app and what to do: "Firefox asked for a file, but Files is not responding. Try again." It is shown for every row above but the first and the last: never for what an app can bring about by itself. There is one at a time, and no second one about the same app within a minute. What shows it is in section 13.

## 8. What an app learns, and what it keeps

**A sandboxed app that gets a file:**

- It gets a path of its own, such as `/run/user/1000/doc/1a2b3c4d/Report.pdf`. It sees that file's name, and nothing else of its folder.
- **It can find out the real path** (read): the front end's document store tells an app the full path of each file it was given. So the app learns the names of the folders above it, the person's account name among them. Nothing in this service can keep that back.
- If the app may see the folder anyway, it gets the plain path.
- For a save, it gets the name the person settled on. If that replaces a file, it can read the old one first.
- It gets the filter in use, as it sent it, letter for letter: apps compare it with their own. The cleaned name is for the screen alone. It also gets a value for each of its own extra menus, the one it wanted to begin with.

**When a cancel is too late** (read): once the service has answered the front end, the app gets the access, also if it closes the request in the same moment. The person has confirmed by then. Before that, a close wins, and nothing is given.

**It keeps the access** (read): through a restart of the app and of the machine, until somebody takes it back. Nothing in the desktop shows or takes back such access today.

**What it is not told:**

- why a request ended, beyond "canceled" or "ended";
- whether the folder or file it suggested exists;
- what the person looked at, tried, or left out.

**An app outside a sandbox** gets the plain path, and could read the file anyway.

## 9. Threats

- **What this service can do that the asking app cannot:** make the front end give the app a file. So it answers only with what Files sent for that one request, looked at once more, and only while the request is open.
- **What the asking app controls:** every value in the request's table, and when it closes. All are bounded, before and after they are read; texts are cleaned; none goes into the log but the app's id, written so that it stays one line. None is used as a path here: `folder` and `file` go to Files as hints.
- **An app that asks again and again** is slowed (section 6), and can still show dialogs without end. Each one names the app, and quitting the app ends them.
- **An app that leads the person to a wrong place:** a dialog that opens in a folder of settings with a name filled in, or that takes a Return meant for the app. Against it: the whole place is shown, and nothing confirms in the first 500 ms.
- **An app that closes a request as the person confirms** gets nothing if the close comes before the service's answer (section 8).
- **An answer for another request.** The bus ties each answer to its call. That the choice in it is this request's own is held by the framework's half: a choice belongs to the request it was made for, and is refused in any other.
- **What Files controls:** which files are given. Files runs as the person and can read all of them, so it is trusted with the choice. The look (section 5) holds it to the request's kind and number, and keeps a mistake in it from giving more than one confirmed choice.
- **Another program in the chosen folder** can replace the item before the look. Where the numbers show it, the request ends with an error. Where a file system gives none that last, or has given a number again, it is not seen.
- **When it cannot tell** (the look fails, the caller's connection cannot be matched): no.

**Who can hold up whom:**

- **All of it is read from one connection.** A flood of any kind slows down every caller, and stops none (measured, section 10).
- **At most 32 messages** wait for the dialogs' task, all of them the front end's, the bus's, or Files' answers (section 3). Past them nothing more is read from the bus until it has caught up. It waits for nothing itself but the bus.

## 10. Checks

**The service's half, with a stand-in for Files and the real front end** (`test/dialogs.py`, and the unit tests beside the code). What is not covered yet is said behind the list.

- Open one file and several; save a new name and over a file. A folder, the shown folder itself, and several of one folder. Later several names. The app gets exactly these, in order.
- Names of files and of folders that are not text, with spaces, `%`, `#` and `?`, and of 255 bytes. A folder's path of 4,095 bytes. Each with a zero byte at its end, without it, and with one in the middle.
- Canceled; closed before Files runs, while it starts, before it has registered (as the very last request), with the dialog up, at the same moment as the confirmation, during the look, and right behind the request. The same path used again at once: the second request succeeds.
- The front end ends, and another takes its name, in each column of section 6.
- Two requests that look the same, at the same time, with different choices: each app gets its own.
- The extra menus: a first value that is not the first of its list, and a check mark with no list. A filter with a name too long for the screen, and one filter with an empty list: both come back as they were sent.
- A dialog shown just before the 30 seconds end: it stays.
- A Files that hangs, crashes, never starts, never shows the dialog, never ends handing over, loses one request of two, or never settles after a `Close`. One that hangs just before a `Close`: the asking window is free again. The next request works, also after a hang that ended while no request waited.
- Below the bus library: a Files that answers twice, late, or to another call.
- An answer that does not fit: too many items, a link to a file, a link put in the place of a chosen file, a pipe, a folder for a file, an item replaced since, a file the person cannot read, a save in a folder they cannot read, a deleted folder, a path in place of a name, an empty name where a file was asked for, a link that leads nowhere at the name of a save, a new name that is there by now.
- A file the person cannot write, a save over one they can write and not read, a new name in a folder they cannot write, a file they may use only through a group, and an app that only shows files.
- **Folders that no app is given:** each kind of section 5, Files, Home and the settings among them, chosen by name and as the shown folder; a good one and a refused one together. A file, a link and a missing name where a folder was asked for. A folder the person cannot write in, and one they cannot read.
- **The person's right to choose reading only,** for files and for folders: left at saving, changed to reading, not answered, answered with another word. No choice for an app that only shows files, one outside a sandbox, one with no entry, one that has the person's folder anyway, one of which Flatpak says nothing, and one whose entry is damaged; the journal names those of which nothing is known. An app that may only read the person's folder has the choice, and may save. An answer of Flatpak's with an error behind it. A Flatpak that hangs for four apps at the same time: each has its dialog after 5 seconds, and the next app has its choice.
- An item that has changed: no choice comes back, and the dialog stays. Two choices, one after the other, in one dialog: the first folder is closed at once, and a late result of the first is not sent.
- A USB stick (FAT), where the numbers may change with nothing changed: open and save both work.
- A Files that is quitting as the request comes: the next one gets it, and only that one. The same for a request beside it whose entry is still being read, whether it says so or loses its name first. A Files that ends as it starts. One that has given its name to a Files without dialogs, or to one that goes too.
- A caller that is not the front end, for a request and for its `Close`. Every limit of section 4, one past it.
- **Dead mounts:** one, with a good one beside it: the first look ends after 5 seconds, one that waited behind it at the same moment, a later one at once, the good one is served all along. A slow disk: the second look there waits its turn, and is given its file. Four at the same time, and a fifth, good one. One that holds the app's entry: the dialog comes after 5 seconds, without the choice, and the file is given to read only; a save beside it does not wait, Files is asked nothing over and over, and closed meanwhile the request ends at once. With four such entries, the next dialog comes after the same 5 seconds. A slow one that holds it for 0.3 seconds: the file is given to write, also for six apps at a stroke. Then they answer again, and are served.
- 1,000 files in a folder that answers slowly: they arrive.
- **A flood,** in the real unit: messages of 50 MB, and requests that are closed at once, as fast as they go. Another app's request goes through, and memory, threads and descriptors stay within the unit's limits.
- A request that stays open past 25 seconds, and past two minutes.
- The settings portal answers as fast as before during all of it. No descriptor, no open call and no thread is left at the end, but for a look at a disk that is still dead.
- Each check is seen to fail with its cause put in.

**Both halves together, with no display** (`test/dialogs.py --files`, the step `framework`): one file and several, a save under a new name and over a file, a folder whose name is no text, a filter, a cancel and a `Close`. A folder asked for, which Files does not serve. A file replaced after `pinChoice` has compared it and before the look. The service ends with two dialogs open and is started again. Files stands still and goes on, and Files is killed. Folders, one and two; Files and a hidden folder, which are refused while the dialog is open; and an app in a sandbox, with the choice left at saving and at reading only. A second step, `framework_before`, has a Files that knows neither folders nor the choice. Both run on arm64 and x86_64 in the `kit` workflow's part `portal-dialogs`, which has the framework's built module; run without `--files`, the check says `UNJUDGED` for each.

**The notice** (`desktop/apps/shell-notices/test/file_dialog.py`, the part `file-dialog-notice`): the real program and the desktop's, with this check's stand-in: a Files that ends, hangs, does not start and hands over what is not there; a cancel, a `Close` and what is not served, which say nothing. Its rules have unit tests in `rules.test.mjs`.

**Not covered yet:** a disk in `/run/media` with the front end and Files (its rule has unit tests, one with mounts in a namespace of its own; a btrfs subvolume is not in it); several names, which are not served; a second choice in one dialog and a changed item, which are `pinChoice`'s; FAT itself (the stand-in's disk has no lasting numbers either). By hand and not in the check: a file the person may use only through a group, and the flood within the unit's limits.

**With the front end in between, in a Linux machine** (tried by hand, 2026-12-23, with xdg-desktop-portal 1.22.1, the image's version, and 1.22.2). The two files of `units/` with `FileChooser` named in both, the real document portal, both halves, and the stand-alone Files of the step `framework`:

- **The front end goes by the two files alone.** With the dialogs named it offers them, and its start does not start Files. The first request does.
- **An app in a sandbox** (bubblewrap, with what Flatpak writes about it) opened two files, wrote to one, and saved under a new name and over a file. It saw nothing else of the folder. A file the person cannot write it could only read. 1,000 files took 0.9 s, the reading included.
- **A GTK 4 app outside a sandbox** asks for our dialogs by itself, with no setting, as soon as they are named. Until then it shows its own. Told to use portals only, as it does in a sandbox, it showed nothing at all until then, and no error either.
- **Named, and no Files:** the app hears 2 at once. **Named, and a Files that does not serve them:** nothing appears for 30 seconds, then 2. GTK shows no dialog of its own in either case.

So the dialogs are named in the image in the same change as a Files that serves them, and never before it. **One line does it there:** `FileChooser` in `rouge.portal`. The image has a `rouge-portals.conf` of its own by now, which takes each portal from the first of our services that lists it (T1536; read).

**What an installed app does until then** (tried on 2026-12-23 with published Flatpak apps on hosted machines: Flatpak 1.18.6 as released, the front end 1.22.1, access to the home folder taken away). First with the two files as the image has them, `FileChooser` not named:

| | At Open and at Save, the person sees | In the app's log |
| --- | --- | --- |
| **GTK 4** (Text Editor) | nothing: no dialog and no error | nothing about it |
| **Qt 6** (KWrite) | Qt's own dialog, on the sandbox's empty home folder. A file saved there is gone once the app has ended | one line: the version of `FileChooser` could not be read |
| **GTK 3** (gedit) | its own dialog, the same empty folder and the same loss | nothing about it |
| **GTK 3 through `GtkFileChooserNative`** (a few lines of our own in gedit's sandbox) | nothing. The program then aborts on an assertion in GTK: when it lets go of the dialog, by GTK's source | the assertion |

Then with `FileChooser` named in both, and a stand-in for Files that chooses:

- Text Editor and KWrite open the chosen file and save in Documents. The lines through `GtkFileChooserNative` are given both files.
- **gedit still shows its own dialog, and what it saves is still lost.** It never asks the portal, so serving the dialogs does not repair such an app. A clean exit loses the file as a forced stop does: closed by its own button, gedit ended with code 0, and the file was neither in the home folder nor in a new start of the app (three times each). What the system does with a file that an app writes in its sandbox's home is open, and is the base system's. How many published apps do as gedit does was not counted.

Not covered by this trial: the image, whose Flatpak has patches of ours and a permission ceiling; our compositor (it ran in another one); x86_64; the real Files. Text Editor and KWrite were ended with `flatpak kill` alone.

**Only the image can show:** Flatpak's own proxy and the permission ceiling in between (the ceiling of the TEST image lists `FileChooser` already), this service within its unit, and Files started by its own.

**With the real Files, on the image:** a GTK app, a Qt app, Firefox and a sandboxed app each open and save a file; the sandboxed one cannot reach the file next to it. One app that does not ask the portal, such as gedit: what becomes of a file it saves. The cases of the older page's section 9 for the asking window come with T664.

**On the image, before the dialogs are offered:** what the service sees through a folder that Files has opened (the path, the rights, a group's file, a disk mounted in the home folder after the service started), and how many descriptors the bus carries. Tried in a Linux machine of ours, not yet on the image, with the program confined by its unit's lines (2026-12-23):

- The path and the rights are the person's: what they can write is found writable, though the service's own view of the home folder is read-only. A file they may use only through a group, too, and one mounted after the service started.
- **With `PrivateTmp=yes` no file in `/tmp` could be given:** the service has another folder of that name. So the line is out of the unit. The folder is still read-only for the service.

**To measure, each part by itself** (decided, the kit coordinator): starting Files, preparing the dialog, handing over, the look, the front end's part, the delivery. For 1, 100, 1,000 and 3,000 files. A photo app's whole folder and Mail with five drafts are the cases for the limits. And what one waiting request costs at rest.

## 11. Open

| | Whose | Lean |
| --- | --- | --- |
| **A file replaced between the choice and the access** | the owner, T929 | Stop, in the dialog |
| **Access that stays:** where a person sees and takes back the files an app was given | the kit coordinator to place | Settings, beside the app's other permissions |
| **The front end's last step** (section 5) | the OS coordinator, T341 | |
| **A dialog when the person quits Files** | Apps | The dialogs end with it, with 2 |
| **The numbers** of sections 4 and 6, the 1,000 first of all: whole camera folders hold more | set by measurement, with T659 | |

**Left out at first:** several names to save, our own apps' word that they only read what they ask for (section 13), the app's extra menus in the dialog, and Open With (it is a request of its own, T625).

## 12. Who builds what

| | Who |
| --- | --- |
| This service's half: the interface, the records, the look | T935 |
| The framework's half in Files: the three messages, the signal for each request, `pinChoice` | T625's agent, once this page is accepted |
| Section 13: folders and `access` in the framework's half | T1718. **Before an image offers the dialogs:** the half before it refuses a word it does not know, so every Open of a sandboxed app would fail |
| The dialog, the shared folder list, the first 500 ms, the whole place of a save, filters, the limit of 1,000, `saveSeveral` | Apps (T659, T936) |
| The asking window: parent, hold, focus | T664. Two dialogs of one window's handle: the compositor's library lets go of the last one only (read), a repair of its own |
| `FileChooser` in `rouge.portal`, with the Files that serves it (section 10), the unit, the checks on the image, the front end's last step | the base system (T341) |

## 13. Reading only, folders, and the notice

**Decided** (the owner, 2026-12-26, on T935): "A. Yes, but could we offer both readonly and read-write dialogs? And maybe even provide a choice to the user within the dialog? (With the default being what the app requested). B. Yes for desktop showing a reason."

So a picked folder may be read and saved into, but never Files as a whole. In an Open, for files and for folders, the person may choose reading only. This refines D239.

**What is there:** this service's half of folders and of the choice, the framework's (T1718), and the notice on the screen (T2804). Not built: what Files draws.

### What an app can ask for

- **An app cannot ask for reading only** (read). Beside `handle_token`, `OpenFile` takes `accept_label`, `modal`, `multiple`, `directory`, `filters`, `current_filter`, `choices` and `current_folder`. None of them says it, on the portal's main branch neither, and the front end drops any other word without an error.
- **So the default is reading and saving,** for every app but one that says in its entry that it only shows files (D239).
- **The front end does not tell an app whether it may save** (read). It finds the file write-protected.
- **Not in this version:** a word with which one of our own apps asks for reading only in one request, and learns what the person chose. It could go through `choices`, the app's extra menus, which the front end passes on and answers unchanged (read).

### Who has the choice

The request to Files has `access` where the choice can be kept, and only there (section 4).

| | The choice in the dialog | The app gets |
| --- | --- | --- |
| An app in a sandbox that does not reach all of Files by itself | begins with reading and saving | what the person chose |
| The app says that it only shows files | none | reading only |
| Its entry cannot be read, Flatpak does not say what it reaches, or neither is known within 5 seconds (section 5) | none | reading only, and the journal names the app |
| The app is outside a sandbox, or has no entry | none: nothing would hold the app to it | the plain path |
| An app in a sandbox that has the person's folder, to read and write | none, for the same reason | the plain path in Files; elsewhere the right to save |
| The person cannot write some of the chosen items | as above: it stays as it is | each item with its own right: the app may save those that the person can write, and only reads the others (the owner, 2026-12-30, on T659) |
| The person cannot write any of them | the same | reading only |

- **Why a viewer gets no choice:** the app itself says that it never saves. The right would be of no use to it, and D239 holds it to its word.
- **An answer without the word is reading only,** and so is one with any other word than `save`. Where Files cannot draw the choice, the framework's half answers with the word that the request had.
- **The service still decides.** It looks at each item again (section 5) and can only take away.

**How the service knows** (decided, the kit coordinator):

- **In a sandbox:** the app's installed entry has `X-Flatpak`, which Flatpak writes into each entry that it installs (read).
- **What it reaches by itself:** the service asks Flatpak for `~/files`, with `flatpak info --file-access`, right after the entry and within the same 5 seconds. The front end asks the same of each chosen item, and gives an app that reaches it the plain path, whatever the answer said about writing (tried). So the dialog would promise what nothing keeps.
- **An app that may only read there has the choice.** It is held to reading by its own right, and saves through what it is given (tried).
- **The question names the branch and the architecture that the entry starts.** If another branch of the app is the one running, the answer is still the entry's.
- **The answer counts only from a Flatpak that ends well,** and only its first 64 bytes. One that still runs when the 5 seconds are over is ended, so the next app's entry has its turn. Where the kernel does not let go of it, it keeps one of the four places: accepted.
- **An entry of the person's own counts in place of the installed one,** also when it lacks Flatpak's word. The app then counts as one outside a sandbox: no choice, and it may save.
- **What it costs** (measured in a Linux machine with Flatpak 1.18.6, under the lines of this service's unit): 5 to 10 ms, and some 10 MB for that moment.
- **Who has the choice today** (read): on the TEST image hardly any app, for all installed ones are given `~/files`. A product image has no list of what apps may be given yet, so there no app has a folder, and each one in a sandbox has the choice. `~/files` is to become the person's yes for each app (D190), and the choice then shows for those that were told no.
- **Why the person's choice holds in every folder** (read, not seen on an image): an app that had one folder by itself, Downloads or a disk, would get the plain path there and could save, whatever the person chose. In our image none has:
  - Its override for all apps drops every folder that an app's own manifest names.
  - What a later override or the command line names is cut by the permission ceiling, which lets through `~/files` as a whole and the two style files, and nothing inside `~/files`.
  - It is not so with a Flatpak that lacks this ceiling, nor once an app can be granted a single folder. Asking Flatpak for the chosen folder too would not help the person: by then the dialog has closed.

### Folders

What is marked as tried here was seen on 2026-12-26 in a Linux machine: the real document portal (1.22.2) and Flatpak 1.18.6, called as the front end calls them, and looked at through the app's own view.

- **The document portal gives a folder with all that is in it,** for reading or for reading and saving (tried). Reading only then holds at every depth: for opening to write, new files and folders, and renaming; for removing it is read. A file that the app already holds open for writing stays writable.
- **A change of mind is possible** (tried): the same folder or file, picked again, has the new right in place of the old one, in both directions.
- **A file that was picked by itself keeps its own right** (tried). Who gives an app one file to save, and later the folder around it for reading only, has an app that can still save that one file. The other way around too: a file given for reading only can be saved through its folder, if that was given for saving.
- **Otherwise the right stays,** through restarts. The document portal has a call to take it back; where a person does that is open (section 11).
- **The service looks at the folder alone,** not at everything in it. Which ones can be given is in section 5.

### The notice

- **A condition of T935** (the kit coordinator): no image offers the dialogs before "Files is not responding" can be on the screen, unless the owner says so. It can be now.
- **What carries it:** the desktop's own notices (T1599): a banner, and a row in the column, under the app's name and icon. A press brings the app forward. It waits and is held back as any notice that is not critical (the lock, Do Not Disturb, a game).
- **The service sends the case and the app's id, not a sentence.** It writes them to `$XDG_RUNTIME_DIR/rouge-portal/failed-dialog.json`, the last one alone, replaced whole: `{"version":1,"run":"…","number":N,"app":"…","case":"open"|"save"|"choice"}`. The folder is the person's alone and out of a sandbox's reach, and an app's own notices can never be of this kind. The desktop finds the app's name in its desktop entry and writes the text in the person's language.
- **The desktop holds the rules of how often:** one such notice at a time, the newer in the older's place, and none about an app within a minute of the last one about it. An app with no id, or one that is not installed, has no name here: nothing is shown.
- **What is silent** (beside the table's first and last row): an app's own `Close`, a front end that goes, `NotSupported` from Files, and `Ending` from a Files that the person quits with the dialog up.
- **Files hangs, crashes or does not start** (`open`): "Firefox asked for a file, but Files is not responding. Try again." This text is the owner's. The first sentence is the notice's title, "Try again." stands under it.
- **Two more, where that one would not be true.** They are the kit coordinator's until the owner has seen them, with the dialog's choice (T659):
  - `save`: "Firefox wanted to save a file, but Files is not responding. Try again."
  - `choice`: "Firefox did not get the file you chose. Try again.", once the person had confirmed: a choice that could not be handed over, a disk that did not answer, or a Files that failed after it said it was handing over.

### What Files' code is given, and what it answers

Agreed by the kit and the apps coordinator (T1718). It is the same request with more in it: no new method on the bus, no new caller, no new call in `@rouge-kit/apps`.

```ts
type FileAccess = "save" | "read";   // reading and saving, or reading only

type Served = … | "access";          // the app draws the choice

interface OpenRequest {
  …
  /** Let the person choose between the two, beginning with this one. None: there is no choice, so show none. */
  readonly access: FileAccess | undefined;
}

// A FileAnswer that is `chosen`:
  /** What the person left the choice at. Only where the request had one. */
  readonly access?: FileAccess;
```

- **Whether it may be changed has no word of its own:** where the request has `access`, it may. A choice that is fixed is not sent.
- **Where the request has no `access`, Files shows nothing about reading only,** not even as a fixed sentence (decided, the kit coordinator). That a viewer can only read is not the person's concern.
- **An item that the person cannot write** is Files' to find out, for the Read Only column that the list has where the folder holds one (the owner, 2026-12-30, on T659). It changes nothing else in the dialog: of several, each keeps its own right. The service looks again at what was chosen (section 5).
- **Folders are in the interface already:** `picks: "folders"`, and `openFolders` and `openSeveralFolders` in `serves`. The folder that is shown is the item with the empty name.
- **New for folders:** `pinChoice` goes by the list in section 5 and answers `notAllowed` for a folder that no app is given, Files as a whole among them. The dialog is still open then, and Files needs no list of its own.

| The app's code | A request with `access` | A request for folders |
| --- | --- | --- |
| has the word in `serves` | is given it. Its answer goes to the service as it is. If the answer lacks it, or has another word: reading only, and a line in the log | is given it |
| does not, as Files before T659 | is not told of it. The framework's half answers with the request's own word, or with reading only if the code says that all the same | is refused (`NotSupported`), as today. One for several folders asks for one, where only `openFolders` is there |

An answer with `access` to a request that had none loses it, with a line in the log.

**The rule for new words** (decided, the kit coordinator):

- A new key is one that a right answer can lack.
- What cannot be left out is a new `kind` or a new value of `picks`.

**Words that the framework's half does not know.** Until T1718 each one was refused, so one new word would have failed every Open. With that rule:

| Not known | What happens | Why |
| --- | --- | --- |
| a `kind`, a value of `picks`, a sort of entry in a filter | refused (`NotSupported`) | the app would get something else than it asked for, or the dialog would hide files that fit |
| any other key, also a known one in a kind that does not have it | passed over | the answer is right without it |
| a value of `access` | passed over, and the answer has no `access` | the service takes that as reading only |

- **What is passed over gets one line in the log,** with the key's name and never its value, once for each key while Files runs.
- **A known key with a value of another type, or past its limit,** is a fault and ends the request, or is left out, as section 4 has it.

### What Files draws

One control at the foot of an Open dialog, when the request has `access`. It begins as the request says each time, and does not remember the last dialog. Its words and its look are Apps', with the owner (T659).
