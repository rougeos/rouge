# 45. External drives for apps and agents

**Status: partly decided. How a drive opens is decided ([D569](../decisions/D569-an-external-drive-asks-once-and-then-opens-by-itself.md), owner, 2026-12-29). How an app asks, what is remembered for it and what an agent gets are the coordinator's design; none of it is built.**

A new drive asks each person once whether they want to use it, and then opens by itself. An app gets a file or a folder on it only when the person picks it in the Open or Save dialog, never the whole drive ([D456](../decisions/D456-two-people-use-an-external-disk-together.md), [the disk service](../os/docs/external-disks.md)). Today each drive still needs a click, an app loses its folder when the drive is closed, and the dialog cannot give a folder or show external drives (T2668, T2669). The owner, 2026-12-28: "Agents might want access without needing the user to click first. We also need to decide how an app requests access to an external drive."

## In short

1. **An app asks with the dialog it already has.** The person picks a folder on the drive. No new interface, and apps work as they are.
2. **A folder can be remembered.** When that volume is open again, the app has its folder again, without a question.
3. **A drive asks once, and then opens by itself** (D569).
4. **An agent gets the same, one folder at a time,** given by the person at the screen. Never a whole drive, never a new drive.

## 1. Three kinds of app

| App | Proposed |
| --- | --- |
| A backup of another maker, again and again | Picks or makes a folder of its own on the drive, once. It does not get the whole drive (D456). If the drive is missing or only readable, it waits and tells the person. It never makes a replacement folder elsewhere |
| An import of photos, one visit | Picks the photos, or the card's photo folder. It can ask the dialog to start on the card |
| A player of films or music | Picks the folder of films once. While the drive is away, its library is shown as offline, not as empty |

The system's part in the first and the last row: a remembered folder that is away gives an error, never an empty folder, and nothing is made in its place. Our apps show it as told here.

Our own backup ([20](20-backup.md), hourly and at sign-out, also for signed-in accounts in the background) is a service of the system, apart from all this. It takes no grant, so no app gains anything. How it opens its destination belongs to 20.

An app cannot ask for "any drive" or for a drive by name. Flatpak's permission for `/run/media` is already turned into the person's own `files` folder ([the ceiling](../os/docs/flatpak-ceiling.md)). A tool that reads or writes a whole raw drive is not covered here.

## 2. How a drive is known again

What is remembered is a volume (one partition), not the whole disk. The system notes its file system's own number, kind and size, and the drive's maker, model and serial number. For a card in a reader, the reader's strings do not count. The name is only shown.

**None of this is proof.** A file system's number is copied with the drive's contents, and on FAT anyone can choose it. A drive's serial number can be missing, shared by a whole batch, or made up by a device built to deceive. A mark that we write on the drive would be copied too.

| Case | What happens |
| --- | --- |
| All of it matches | It is the remembered drive |
| Anything differs (a copy on another stick, a drive formatted again) | A new drive. Nothing is given. The person picks the folder again |
| Two drives that match are plugged in | Neither gets anything by itself. The person is told and picks |
| One copy that matches in every point, without the first | It is taken for the first. We cannot tell them apart |
| The remembered folder is gone | The app is told. A link on the drive that leads out of the drive is not followed |
| It comes back while a Save or a copy was waiting | That stays ended ([16](16-files-app.md#external-disks)). Only the folder is there again |

What a look-alike gets: the app reads files that a stranger chose, or **a backup writes the person's files to the stranger's drive**. Someone needs to know the drive's numbers, copy them, and get the drive into the computer. A drive with a password closes this (part 5).

## 3. What the person sees

**In the dialog,** there are three outcomes, and they are kept apart:

| What the person picks | What is remembered |
| --- | --- |
| Single files, such as some photos or one film | Nothing. The app has them for this visit, and never the folder they are in |
| A folder, to read | With "Again when Archive is connected": the folder, for reading. With "Just this visit": nothing |
| A folder, to read and write | The same, for both |

The two choices stand under the folder, after a line that says what is given: *Video Player can read and change this folder on "Archive"*, or *can read*. A drive's name is anybody's text: it is shown in quotes, cleaned and cut. "Again" is chosen at first, except on a camera card, which starts at "Just this visit". What was allowed is remembered as it was: reading never becomes writing later without a new pick ([D239](../decisions/D239-a-file-given-to-an-app.md)).

**Who keeps the list.** Proposed: `rouge-portal`, the service behind the dialog, in the person's own `config`, which no sandboxed app or agent reaches. The choice in the dialog goes from the dialog to it and is no part of the answer that the app gets. The disk service decides whether a volume may open by itself, since it sees when a drive came.

**In Files,** a volume lists what is **Allowed when open** apart from what is **Using now**: volume, folder, app or agent, reading or writing, each with "Forget". A remembered folder alone never keeps a drive busy. **In Settings** the same list is by app, also while the drive is unplugged, and looking at it opens nothing. Volumes with equal names are told apart by size and disk. Each account sees only its own list.

**A drive that this person said yes to** is listed in Files and in Settings, with "Forget this drive": it asks again the next time. That forgets no folder.

**What "Forget" can promise.** It takes back one grant, and then shows what else the app still has there. A file picked by itself has a right of its own: an app that was given a file to change can still save it after the folder around it is forgotten, so such files are listed beside it, each with its own "Forget". From then on the app cannot use the folder to open, make, rename or remove anything. **A file it already has open stays readable, and writable if it was opened so, until the app closes it.** A Save that writes a new file and renames it over the old one fails at the rename, and the new one may be left beside it. So when the app is using the drive, the person is told that quitting the app ends that. The separate right and the open file were [tried on 26 December](../desktop/portal/docs/file-dialogs.md); the rest is read from the source of the document portal that we build (1.22.2), not tried.

Nothing is written on the drive. An update of an app keeps its folders. Removing an app forgets them, also when its data is kept: an app installed again asks anew.

**When a volume opens by itself (D569).** When the person at the screen has said yes to that drive before, and the screen is unlocked.

- A new drive asks first: "Do you want to use this drive?", with the maker's name for it, since nothing on it is read before the yes. A no keeps it shut; the person can still open it in Files.
- A drive that came at a locked or signed-out screen is opened by the unlock or the sign-in. A new one asks then.
- A drive that stays plugged in is open again after a restart, once the person has signed in.
- A drive that the computer cut off in sleep opens again when it comes back.
- An open drive stays open when the screen is locked.
- Never while another person is at the screen. They are asked for themselves.

"Unlocked" means that the login service has the desktop's own session as active and not locked (its `LockedHint`, [34](34-session.md), section 3, point 9), and that the desktop is ready. While a desktop starts, or after it has crashed, the screen counts as locked.

Every volume of the drive that we can read opens. Eject is for the whole disk. An open volume is open to the person's own programs: those outside a sandbox see all of it, not only the allowed folders. Sandboxed apps still see only what they were given.

## 4. An agent with nobody at the screen

An agent works in its own environment and reaches `~/files` and nothing else unless the person grants more ([05](05-agent-runtime.md), D23). A folder on a drive is such a grant.

| | Proposed |
| --- | --- |
| Given | By the person, at the screen: this agent, this folder on this volume |
| Reading or writing | Reading, unless the person also gives writing. A drive has no history: what is deleted there is gone |
| For how long | This task, or until taken back. "This task" at first |
| Without a click | If the volume is open, which a known drive is once the person has signed in and unlocked. Otherwise the agent waits, and the question is there when the person returns ([D437](../decisions/D437-an-agent-uses-the-persons-apps-without-disturbing.md)) |
| Through the person's apps | An agent allowed to use an app reaches what that app reaches, its drive folders too. The first question about the app says so |
| Never by itself | A drive never seen before, a whole drive, another folder, the yes to a new drive, a drive's password, erasing, formatting, ejecting |

The box in the dialog is not enough for this: who asks, reading or writing, and for this task or until taken back need a form of the same dialog. It is designed with the owner when agents are built, and D569 does not promise it.

Erasing and formatting are in no program yet (D456). When they come, each time is asked at the screen.

## 5. Several people, and drives with a password

**Several people.** Each person's remembered folders and drives are their own. Bob opening Ann's drive gives Ann's apps nothing new, and Ann's yes never opens a drive for Bob. An app or agent that holds a file keeps the drive busy, so an eject is refused and names who holds it.

**A drive with a password** cannot be opened here yet. When it can:

- The person may save the password in their own keyring. Without that, the drive never opens by itself.
- No app or agent sees the password.
- A look-alike without the key does not open with the saved password. This is the only case where "the same drive" is proven.

## 6. What it does not protect from

- A copy that matches in every point (part 2). It is opened without a question, also at the unlock when it was put in at night. The owner accepted this (D569).
- What an allowed app does with its folder. It can send the files away if it has the network.
- An agent that is tricked by text on the drive ([38](38-agents-use-apps.md)). Reading only, and no network, are what limit it.
- A drive made to attack the kernel. The kernel reads it without a question if it passes for a known drive.
- Our own programs outside a sandbox cannot be told apart from each other ([D183](../decisions/D183-an-apps-name-only-restricts.md)). One of them could open a drive or change the list.
- Any program of the person outside a sandbox can set the "locked" hint, and so make a locked screen count as unlocked.

## 7. What others do

| System | What its public pages say |
| --- | --- |
| macOS | Apps need the person's consent for [removable volumes](https://support.apple.com/guide/security/controlling-app-access-to-files-secddd1d86a6/web), under "Files and folders", which can be switched off per app. A folder picked in a dialog [can be kept](https://developer.apple.com/documentation/security/accessing-files-from-the-macos-app-sandbox) across starts. A backup app asks for Full Disk Access, which only the person can give |
| Windows | A packaged app gets what the person picks, and [may keep it for later](https://learn.microsoft.com/en-us/windows/apps/develop/files/file-access-permissions). It can declare access to removable drives, limited to the file types it names, and can be started by AutoPlay |
| Android | The person picks a folder, and the app [may keep that right across restarts](https://developer.android.com/training/data-storage/shared/documents-files). It is lost if the folder is moved or deleted. The top of an SD card that the maker counts as reliable cannot be picked |
| Flatpak | An app can ask for [all of `/run/media`](https://docs.flatpak.org/en/latest/sandbox-permissions.html), or use the [file dialog portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.FileChooser.html), which can pick folders and has no option of its own for drives. The [USB portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Usb.html) is for raw devices. A [discussion](https://github.com/flatpak/xdg-desktop-portal/discussions/1301) says that nothing lets an app ask for a drive |

Read on 2026-12-29. We did not find, in the pages we read: how any of them knows a drive again, what happens with a copy of one, or what an agent may do on a drive with nobody there. We did not look for a full account of what ordinary Windows programs are asked. We tried none of these systems.

## 8. Order of building

1. **Try the document portal.** An app's kept path must work again after the drive is opened anew, although the drive's folder has a new name each time. This is not tried. It decides how point 2 is made, and whether we carry a patch.
2. The list of remembered folders and the matching of volumes. Tests: a copy, two alike, a missing folder, a link that leads out, single files that remember nothing, reading that stays reading, "Forget" with a file open and during a Save, an update that keeps the folders, a removal and a new install that do not, a file's own right that "Forget" on the folder leaves and shows.
3. The line in the dialog, the lists in Files and Settings (Apps and Kit).
4. The question for a new drive, and known drives that open by themselves. It changes a rule of the disk service, which today opens nothing by itself, and comes first if it can: it stands on its own. Tests: nothing is read from a new drive before the yes; nothing opens at a locked or signed-out screen, and the unlock opens it; one person's yes opens nothing for another; a desktop that starts or has crashed counts as locked. Both outside reviews.
5. Agents' grants, when agents are built.
