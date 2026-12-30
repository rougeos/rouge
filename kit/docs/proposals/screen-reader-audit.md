# The desktop with a screen reader: the first audit

A list of faults, not repairs (T2602, 2026-12-29). The first release is to have a screen reader
(T2423). This says what a person who cannot see hears on the desktop today, going by the keyboard alone.

## In short

- A person can use the launcher, the menus, the control center, the question at an app's first start,
  the disk question and the memory question.
- A person cannot finish: the administrator's question and the power buttons of the locked screen
  (nothing is said), anything that is only in the dock (no key leads there), reading a notification's
  text, and knowing which app Command-Tab is on.
- Under all of it: the reader gets no keys of its own from our compositor, so nothing that is typed is
  said back, and nothing can be read again or looked at without moving the focus.
- Faults of the desktop: 2 large, 1 medium, 12 small. One more, medium, is in the framework's tables and
  is Orca's own.

## How this was heard

Our compositor ran headless on a hosted Linux machine with the desktop's own programs and stand-ins for
the services. Orca 50.3 ran against it. Keys went to the compositor, and beside each key the text that
Orca gave to speech was written down, with a dump of what the programs told the accessibility bus. No
sound was made. `kit/tests/tools/orca-walk.sh` does it again (hosted jobs 52512833592 and 52515489942).

Three things differ from a computer. The image will ship Orca 51.2, not 50.3. No app window of the
harness was on the bus in some places, so what is said after a desktop surface closes was not judged.
The reader was started by the harness: turning it on is T2423's and was not looked at.

**Against our own checks.** Several of our checks read the accessibility tree, or one event, and pass
where Orca says nothing: the row of apps (it checks that the apps are told as showing), the locked and
sign-in screens (they read names in the tree). A repair needs a check of what has the focus or what is
announced. Where the launcher, the questions and the memory dialog check what a reader is told, this
run heard the same.

## The faults, worst first

"Small" is under an hour of an agent, "medium" one piece, "large" needs a design or a new interface.
Rows with the same letter have one cause.

| # | Place | What happens | Effect | Size | Cause |
| --- | --- | --- | --- | --- | --- |
| 1 | The administrator's question (restart, and the like, with others signed in) | It appears and nothing is said. Tab, Down and Escape are silent. The tree has its title, text, field and buttons, and none of them ever has the focus | cannot finish | medium | L |
| 2 | Locked screen (and, by the same program, sign-in) | Only "Screen reader on". Not whose password, not the field. Tab, arrows and Return on the bar's buttons (power and the rest) are silent. "Checking…" and "Signed in" are announced, so a password typed blind and Return is possible | cannot finish the power menu; unlocking with trouble | with 1 | L |
| 3 | Dock | It never has the keyboard and no key leads to it. Its folders, its menus and what is only there cannot be reached. Apps still start from the launcher | cannot finish | large | D |
| 4 | Notifications, banner and column | Only the title is said ("Open Chat: Lunch?"). The text ("Ann: are you free at noon?") is under the button in the tree and never said, at arrival or at focus | cannot finish (reading) | small | N |
| 5 | Command-Tab's row | Nothing at all: not that it opened, not the app at each Tab, not the one chosen. The tree marks it "selected"; nothing has the focus and nothing is announced | cannot finish (choosing) | small | S |
| 6 | Everywhere | Orca's own keys do nothing and typed characters are not said, also not as dots: our compositor lacks the interface through which a reader gets keys (`org.freedesktop.a11y.KeyboardMonitor`). No "read this again", no looking around, no stopping speech by key | finishes with trouble | large | K |
| 7 | Installer, the disks | Every disk's button is "Choose". The disk's name, size and what is on it are beside it, and no key reads them. Which disk is being chosen to be erased is not heard | finishes with trouble (worst of these: data) | small | - |
| 8 | Installer, a new page | The new page is not announced: after Continue, "Where should Rouge go?" is never said; the next Tab says "Choose" | finishes with trouble | small | - |
| 9 | Bluetooth's menu when the only keyboard is connected | "Turn Off Anyway" is said, the warning above it, "Your keyboard will stop working.", is not | finishes with trouble | small | N (text nobody focuses) |
| 10 | Every slider (brightness, volume) | The bare number first: "slider, 0.6, 60 percent", "1, 100 percent" | untidy | small | framework |
| 11 | Menus, control center | Layout boxes are read: "Desktop, frame, popup, frame, System menu"; "Quick Controls, panel, Do Not Disturb, panel, Do Not Disturb, Off" | untidy | small | framework |
| 12 | Toggles of the control center | "Do Not Disturb, Off, toggle button not pressed": the state twice | untidy | small | - |
| 13 | Control center opened from the bar's menus | "dialog 4 of 4 4 of 4" | untidy | small | - |
| 14 | An app's first start, with warnings | The warnings and "The app calls itself Mail." are read twice: they are the dialog's description and visible text too | untidy | small | - |
| 15 | Control center, battery | "60%, 1 h 30 min left" twice, never the word "Battery" | untidy | small | - |
| 16 | Launcher's list of shortcuts | "Super+Space", where the key is called Command | untidy | small | - |

**The sum, for the desktop.** Large: 2 (rows 3 and 6). Medium: 1 (rows 1 and 2, one cause: these two
programs draw which control the keys are on and never tell the accessibility bus). Small: 12 (rows 4, 5
and 7 to 16).

The sum rests on reading the transcripts and the trees once per fault, and the source where named. It
does not count what was not walked (below), the apps (Files is the apps' team's), a second pass after
the repairs, or faults that Orca's own keys would bring out once row 6 is done. The medium size assumes
that an announcement or a focus told by the program is enough on a locked screen; this was not tried.

## Rows of a table counted wrongly (the framework, all apps)

Orca said "three rows" for folders with one and five (T1285). On the desktop every count heard was right
(the launcher's grid and results as they changed, notifications, the installer's lists).

It comes when the focus enters a table in the same moment as its rows are replaced, for instance a folder
opened right after Back (apps' run 52513066519). The table does say on the bus that its count changed.
Orca 50.3 takes the focus first, whatever order the two are sent in, and reads the count it kept
(T1226, `kit/patches/rune/README.md`). In the source of Orca 51.2 a focus event still ranks above this
one and the count is still kept until it, so it should be the same there; that was read, not run. It is
Orca's own.

Smallest on our side: nothing small is known. The focus staying in the table across the change avoids it
(apps: a file selected before Open). Giving the table a new identity when its rows are replaced would
cure it, at the risk of the focus and the scroll place: medium, one change in the renderer for all apps.

## Place by place

Said is Orca's text, shortened.

| Place and key | Said | Needed | Can finish |
| --- | --- | --- | --- |
| Menus: Control-Escape, arrows | "System menu, menu, Sleep", "Restart", "Volume, slider, 1, 100 percent" | the same, without the boxes | yes |
| Control center: Control-Command-N or the bar's menus, Tab, arrows, Space | "Do Not Disturb, Off, toggle button not pressed", "pressed", "Accessibility Options, menu" | the same, shorter | yes |
| Wi-Fi: menu, Return on a network, typing, Tab | "Wi-Fi Password, dialog, Password for “Studio”, password text", "Show Password", "Join" | also a sign for each letter typed, and whether it joined (not judged) | yes |
| Bluetooth: tile, Space, Down | "Bluetooth, Slate Keys, pressed", "Turn Off Anyway" | the warning | with trouble |
| Launcher: Command-Space, typing, arrows | "Search, entry", "List with 2 items, Settings", "No Results", "12+3 equals 15" | the same | yes |
| Command-Tab | nothing | the app at each Tab | no |
| Dock | no key | the dock's items | no |
| Notification arrives, Control-Command-N, Tab | "Chat: Lunch?", "Open Chat: Lunch?", "Close Lunch?" | also the text | no |
| An app ends by a fault | "Files: Files quit unexpectedly", "Open Again" | the same | yes |
| First start of an app: Tab, Space | "Open New App", where it is from, "See and change files in your folders, pressed", "Open" | the same | yes |
| One permission asked alone | "A question is waiting. Control-Command-N goes to it.", then "Allow the Microphone?", "Don't Allow" | the same | yes |
| Disk cannot be ejected | "Disk Not Ejected, “Atlas” can't be ejected yet. Photos is using it.", "Cancel", "Try Again", "Show Photos" | the same | yes |
| Out of memory | the dialog's text, "Resume", "Force Quit Draw, 1 window, 900 MB" | the same | yes |
| Locked screen: typing, Return, Tab | "Checking…", "Signed in", else nothing | whose password, the field, each button, why it failed | with trouble |
| Administrator's question | nothing | the question, the field, Cancel and Restart | no |
| Installer: Tab, Space | "Language, collapsed button", "Larger text, check box", "Continue", "Choose" | which disk each "Choose" is, the page's title | with trouble |

## Not walked, and not judged

- **Sign-in screen:** Orca did not stay up in that one trial, and why is not known. It is the locked
  screen's program, so rows 1 and 2 are expected there, not heard.
- **First-start setup:** there is no setup program yet (T1757).
- **Installer:** the question that names the disk, the progress and the end pages were not reached.
- **File dialogs through the portal:** the Files app as it starts today does not serve them.
- **A sign-in through the browser:** no dialog of the desktop for it was found.
- **App menus of real apps, apps' icons in the bar, several Wi-Fi networks:** not in the stand-ins.
- **Locked screen:** the message for a wrong password, and the confirmation of Restart or Shut Down.
- **Not judged:** the brightness slider did not change at Left or Right (perhaps the stand-in); the
  second row of the launcher's shortcuts was not reached by Down; "12:01 PM" was once said after Escape.

## The second round, 2026-12-29 (T2644)

What the first round and the later listening left, heard with Orca 50.3 **with its keys** through our
compositor on hosted machines, and repaired in the library and the desktop's programs. Said is what Orca gave
to speech, on arm64 before the repairs (hosted jobs 52593492210 and 52596686007) and after (52598688425 and
52602151094; the question card and the control center as they are now, 52606405018 on arm64 and 52606532639 on
x86_64; the dock, grids and the notice for one thing asked alone on x86_64, 52612123601).

| Place | Said before | Needed | Said now | Left |
| --- | --- | --- | --- | --- |
| An app's first start with warnings, come to by Control-Command-N (row 14) | "Open New App", "dialog", then the warnings and "The app calls itself Mail." twice in one breath. Asked for by a press: once | once | once, the same sentences, then "dialog". The note about files, where the card comes with it, is said once as the card's own text | They are the card's name now, not its description. The note is also announced by itself when its switch brings it back |
| Control center, battery, as the column opens (row 15) | "Battery, 57%, 1 h 30 min left", then "Quick Controls Battery, 57%, 1 h 30 min left"; again on the way back from the sliders | once | "Battery, 57%, 1 h 30 min left" as it opens, and no more | The tiles' group has no name any more: "Quick Controls, panel" is not said |
| List or table, nothing chosen: Tab in, then the first arrow | "Alpha" at Tab; nothing at the arrow, though Alpha is chosen from then on | to hear that it is chosen | "1 chosen" | A grid says the name at the arrow, and nothing was changed there. Type-select to the first row was not tried |
| Coming to a list, table or grid with several chosen | the control and one row | how many | "2 chosen" ("5 chosen") with the control and the row, before or after them | Only when the keyboard comes to it: a control that has the keyboard from its first frame does not say how many |
| Installer, the last question | "Erase this disk?" and no more: not the disk, not that all is lost, not the start-up keys | all of the page, once | the title, the disk, its serial number, "Everything on this disk will be deleted. This cannot be undone.", the start-up keys' sentences and the warnings | One long announcement: the next key stops it, and nothing says it again |
| Installer, the progress | "Installing Rouge" and each step | also not to switch off | with the title, "Do not switch the computer off or take the stick out." | The first step, "Checking this stick", is dropped by the reader, which hears two announcements at once |
| Installer, the end pages (also refused, blocked, lost) | the title alone: "Rouge is installed", "Rouge was not installed" | what to do, and how the start-up keys and the disk stand | the title and every sentence of the page | The refused, blocked and lost pages were not heard, only built the same way |
| Dock by the keyboard (T2613) | each item with its place ("Files, button, 2 of 8"), "Running", "Minimized window"; an item's menu and a folder's card as they open | the same | unchanged | See below |

**Found beyond the five, not repaired.**

- Orca says a dialog's description twice where the dialog itself is what it comes to: it keeps the
  description it used for the dialog's text and says it again after. The same code is in Orca 50.3 and 51.2.
  The card no longer has a description; the notice for one thing asked alone and the notice of a waiting disk
  have one (the first was heard once). A repair in the reader would end it for every program.
- A folder's card in the dock: the arrows say nothing while the keyboard is on "Open Folder"; only Tab goes
  to the items.
- Layout boxes are still said as a menu opens: "popup, frame", "Desktop, frame".
- Installer: the disks page's sentence about starting Windows first is not said.
