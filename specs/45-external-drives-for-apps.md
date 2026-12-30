# 45. External drives for apps and agents

**Status: a proposal (T2332, 2026-12-29). Nothing here is decided and nothing is built. The owner's choice is Q402.**

Today a person clicks a drive to open it, and an app gets a file or a folder on it only when the person picks it in the Open or Save dialog ([D456](../decisions/D456-two-people-use-an-external-disk-together.md), [the disk service](../os/docs/external-disks.md)). It loses it when the drive is closed. No app gets the same folder again when the drive comes back. The owner, 2026-12-28: "Agents might want access without needing the user to click first. We also need to decide how an app requests access to an external drive."

## The recommendation

1. **An app asks with the dialog it already has.** The person picks a folder on the drive. No new interface, and apps work as they are.
2. **The folder is remembered.** When the person opens that drive again, the app has its folder again, without a question.
3. **The click stays, unless the person switches it off for one drive.** "Open this drive by itself" is off until they turn it on.
4. **An agent gets the same, one folder at a time,** given by the person at the screen. Never a whole drive, never a new drive.

Points 1 and 2 keep D456 as it is. Point 3 changes its first rule for the drives that a person chooses.

## 1. Three kinds of app

| App | Proposed |
| --- | --- |
| A backup, again and again | Picks or makes a folder of its own on the drive, once. It does not get the whole drive (D456). When the drive is open, the folder is there. With the switch on, nobody has to click |
| An import of photos, one visit | Picks the card's photo folder, or the photos. It can ask the dialog to start on the card. Nothing more: it need not come back |
| A player of films or music | Picks the folder of films once. Its library still works the next time the drive is opened |

Our own backup ([20](20-backup.md)) is a service of the system, not an app. It takes none of these grants. It could use the same switch for its drive.

An app cannot ask for "any drive" or for a drive by name. Flatpak's permission for `/run/media` is already turned into the person's own `user` folder ([the ceiling](../os/docs/flatpak-ceiling.md)). A tool that reads or writes a whole raw drive is not covered here.

## 2. How a drive is known again

The system notes the file system's own number, its kind and its size, and the drive's maker, model and serial number. For a card in a reader, the reader's strings do not count. The name on the drive is only shown.

**None of this is proof.** A file system's number is copied with the drive's contents, and on FAT anyone can choose it. A drive's serial number can be missing, shared by a whole batch, or made up by a device built to deceive. A mark that we write on the drive would be copied too.

| Case | What happens |
| --- | --- |
| All of it matches | It is the remembered drive |
| Anything differs (a copy on another stick, a drive formatted again) | A new drive. Nothing is given. The person picks the folder again |
| Two drives that match are plugged in | Neither gets anything by itself. The person is told and picks |
| One copy that matches in every point, without the first | It is taken for the first. We cannot tell them apart |
| The remembered folder is gone | The app is told. Nothing is made in its place. A link on the drive that leads out of the drive is not followed |

What a look-alike gets: the app reads files that a stranger chose, or **a backup writes the person's files to the stranger's drive**. Someone needs to know the drive's numbers, copy them, and get the drive into the computer. A drive with a password closes this (part 5).

## 3. What the person sees

| When | What |
| --- | --- |
| The app picks a folder on a drive | The dialog says "Video Player can use this folder again when you open Archive", with a box to untick. Ticked at first |
| The drive is opened later | Nothing is asked. Files shows which apps use the drive |
| They turn on "Open this drive by itself" | In Files, on the drive. One sentence: "The apps you allowed can then read and write their folders without a click from you" |
| They take it back | On the drive in Files: the apps and agents, "Forget this drive", the switch. In Settings, under the app: its folders on drives |

Taking it back ends the access at once, also while the drive is open.

The list is each account's own, kept where no app or agent can write it. Nothing is written on the drive. An app that only shows files gets reading only ([D239](../decisions/D239-a-file-given-to-an-app.md)).

**When a drive may open by itself** (the switch):

- It was plugged in while this person was at the screen, unlocked. Or it was already in when they signed in.
- Once plugged in, it may be opened again behind a locked screen.
- Never while another person is at the screen.
- A drive put into a locked computer waits for the unlock. So a stranger's stick is not opened on a locked computer.
- A computer that cuts a port's power in sleep sees a new drive on waking. It waits for the unlock too (see also Q542).

With the switch on, the drive is open as if the person had clicked it: their own programs outside a sandbox see all of it. Sandboxed apps still see only what they were given.

## 4. An agent with nobody at the screen

An agent works in its own environment and reaches `~/user` and nothing else unless the person grants more ([05](05-agent-runtime.md), D23). A folder on a drive is such a grant.

| | Proposed |
| --- | --- |
| Given | By the person, at the screen: this agent, this folder on this drive |
| Reading or writing | Reading, unless the person also gives writing. A drive has no history: what is deleted there is gone |
| For how long | This task, or until taken back. "This task" at first |
| Without a click | Only if the drive is open already, or its switch is on. Otherwise the agent waits, and the question is there when the person returns ([D437](../decisions/D437-an-agent-uses-the-persons-apps-without-disturbing.md)) |
| Through the person's apps | An agent allowed to use an app reaches what that app reaches, its drive folders too. The first question about the app says so |
| Never by itself | A drive never seen before, a whole drive, another folder, the switch, a drive's password, erasing, formatting, ejecting |

Erasing and formatting are in no program yet (D456). When they come, each time is asked at the screen.

## 5. Several people, and drives with a password

**Several people.** Each person's remembered folders and switches are their own. Bob opening Ann's drive gives Ann's apps nothing new, and Ann's switch never opens it for Bob. An app or agent that holds a file keeps the drive busy, so an eject is refused and names who holds it.

**A drive with a password** cannot be opened here yet. When it can:

- The person may save the password in their own keyring. Without that, the drive never opens by itself.
- No app or agent sees the password.
- A look-alike without the key does not open with the saved password. This is the only case where "the same drive" is proven.

## 6. What it does not protect from

- A copy that matches in every point (part 2).
- What an allowed app does with its folder. It can send the files away if it has the network.
- An agent that is tricked by text on the drive ([38](38-agents-use-apps.md)). Reading only, and no network, are what limit it.
- A drive made to attack the kernel. With the switch on, the kernel reads it without a click, if it passes for the drive.
- Our own programs outside a sandbox cannot be told apart from each other ([D183](../decisions/D183-an-apps-name-only-restricts.md)). One of them could open a drive or change the list.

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
2. The list of remembered folders and the matching of drives, with tests for a copy, two alike, a missing folder and a link that leads out.
3. The line in the dialog, the lists in Files and Settings (Apps and Kit).
4. The switch, if Q402 says yes. It changes a rule of the disk service, which today opens nothing by itself. Both outside reviews.
5. Agents' grants, when agents are built.
