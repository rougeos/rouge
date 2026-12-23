# Open, Save and Open With for every app: what stands between the portal and Files

A design for the kit, apps and OS coordinators (T625, step 2; T659, T340, T341). Nothing is built, and
nothing will be before the owner has chosen the place in section 2. "Read" means read in the source of the
image's portal, xdg-desktop-portal 1.22.1. Nothing here has been tried yet: a trial of the real
portal, with stand-ins for Files and for the service, is written and waits for the build machine.

The owner has decided that Files draws the Open and Save dialogs, in its own process (D508, D509).
This says who answers the portal, and what happens when Files crashes or hangs.

## 1. What the portal does by itself

A sandboxed app asks the portal, the portal asks one program of the desktop's (its backend), and that
program shows the dialog and answers.

- **It waits for ever for a backend that does not answer** (read). A person may take an hour to choose.
- **A backend that ends is noticed.** The asking app is told that the request ended (response 2, not
  the 1 of a person's cancel) (read).
- **An app that goes away or gives up** makes the portal call `Close` on the request, which the backend
  must serve (read).
- **It gives access itself.** The backend answers with `file:` addresses, and the portal opens each to
  the asking app alone. So a dialog that is not confirmed gives nothing.
- **An answer to Open that leaves out `writable` gives write access** (read; the interface's own text
  says the default is no). Ours always says it.

So a crash of Files is covered whoever answers the portal, and a hang is not.

## 2. Who answers the portal

| | Files itself | A process for the dialogs | The desktop's one portal service (T340) |
| --- | --- | --- | --- |
| Files crashes | requests end, by the portal | requests end, by our process | the same |
| Files hangs | **every app's Open and Save waits for ever** | requests end after a bound | the same |
| Another process to run | none | one, for this only | none of its own: the service exists for the system's appearance too |
| A fault in it takes along | nothing more than Files | the dialogs | every portal of the desktop, until it is started again |
| What must be reviewed | Files, a whole app, reached by every sandbox | a small program | a small program, reviewed once for all portals |

**Recommended: the desktop's portal service.** It was agreed on 2026-12-21 (T340) as one service of the
desktop for every portal. It draws nothing and reads no file of the person's. The dialogs become two of
its interfaces, so this adds no process of its own, as the apps coordinator prefers. It does change the
order: the service comes with the dialogs or before them.

**No process that runs today fits.** The compositor must not: a fault there ends the session. The menu
bar and the dock are apps like Files and can hang like it. `kit-system` belongs to the app that
started it.

## 3. The names

- **To the portal:** `org.freedesktop.impl.portal.desktop.rouge`, at `/org/freedesktop/portal/desktop`,
  started by the bus as a unit of the session. Its interfaces here: `FileChooser` and `AppChooser`
  (Open With).
- **To Files:** an interface of ours on Files' own name, which the bus starts if it does not run. A
  request starts Files with no ordinary window.
  - `Choose(id, what, options)`: shows one dialog, and answers when the person has chosen or cancelled.
  - `Close(id)`: takes that dialog away.
  - `Alive()`: gives the ids of the dialogs it holds. It is answered by the app's own code, not by the
    framework's bus thread, which goes on answering when the app hangs.

## 4. Telling a hung Files from a slow person

No time limit is ever put on the choice. While at least one request waits, the service calls `Alive`:

- one second after a request is sent, then every five seconds;
- **an answer that has the request's id** means Files is well: the person may take any time;
- **an answer without it** means the request was lost: it ends, response 2;
- **no answer for 15 seconds** means Files hangs. Every waiting request ends, response 2, and `Close` is
  sent for each, so that Files takes the dialogs away if it comes back.

Files is not killed: other windows or a copy may be at work in it. Until it answers `Alive` again, a new
request ends after 2 seconds and not 15. After a crash, the next request starts Files again.

The numbers are a first guess, to be set by a measurement of Files under load.

## 5. What happens when

| | The asking app | Files |
| --- | --- | --- |
| The person confirms | the files, response 0 | the dialog closes |
| The person cancels or closes the dialog | nothing, response 1 | the dialog closes |
| The asking app ends or gives up | | `Close`: the dialog goes away |
| Files crashes with two dialogs open | both get response 2 | the next request starts it |
| Files hangs with a request waiting | response 2 after 15 s | the dialog goes away if it comes back |
| The service ends | response 2, by the portal | it sees the name go, and closes its dialogs |

## 6. What is not trusted

- **Who calls the service.** Only the portal: the process that holds the portal's name and runs in the
  portal's own unit, checked as a launch's caller is. Another process of the person could otherwise
  show a dialog in any app's name. A sandboxed app cannot reach this name.
- **Who calls Files' interface.** Only the service, checked in the same way.
- **What the app sends:** a title, labels, filters, a folder, names. All of it is text from outside:
  bounded, cleaned before it is shown, and shown as the app's words. A suggested name is one name, never
  a path.
- **How many:** 4 waiting requests for one app and 16 in all; one more ends at once.
- **What Files answers** is checked before it goes back: one file unless several were asked for, and only
  `file:` addresses. For Open With, only an app that the portal offered.

## 7. What is needed beside it

- **The dialog above the asking window:** the portal passes a handle of that window (xdg-foreign). The
  compositor does not offer that protocol today. Without it the dialog is a window of its own.
- **Base system (T341):** the service's element and unit, and `rouge-portals.conf`, which names it for
  these two interfaces.
- **Our own apps** ask in the same way, through the portal, with a call of the framework's. Not sandboxed,
  they get plain paths. Its interface is a design of its own.
- **Open With from our own `openFile`** goes to the same service ([open-file.md](open-file.md)).

## 8. Checks

With the portal of the image and a real Files:
- a hung Files with a request waiting, and the request after it;
- two callers when Files crashes, and the request after it;
- an hour's wait with a dialog that answers (the clock moved, not waited);
- a caller that ends, and one that gives up;
- a caller that is not the portal, and one that claims another app's name;
- an Open that is confirmed, with the access it gives, read and write apart.

Both outside readers read this design and the code before anything merges.

## 9. For the owner

1. **The place** (section 2): the desktop's portal service (lean), a process for the dialogs only, or
   Files itself, a hang of which would then stop every app's dialogs.
2. **What an Open gives a sandboxed app:** reading only (lean), or reading and writing. An editor needs
   to write what it opened, so with the lean it asks again at its first save.
