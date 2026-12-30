# The installer by ear

What the screen reader says on each page of the installer (T2710): Orca 50.3 on our compositor as on the stick,
heard on arm64 and x86_64. The words are what Orca hands to speech; nobody has listened to them.

Command-F5 (or Cmd-Alt-S) turns the reader on. The computer itself says "Starting the screen reader" at once;
the reader says "Screen reader on." when it is there. Orca also says the name of the keys it is given ("tab",
"return", "space", "escape"), and the window's name ("Install Rouge") as a page comes.

| Page | On arrival | With Tab, in order | Besides |
| --- | --- | --- | --- |
| Welcome | "Install Rouge" | "Language collapsed button" "opens popup"; "Keyboard collapsed button"; "Larger text check box not checked"; "More contrast …"; "Less motion …"; "Continue button" | An open list says its name, "List with 8 items" and the choice; arrows say each choice and "not selected". Space on a box says "checked". |
| Disks | "Where should Rouge go?", then each disk that cannot be chosen: name, serial number, why | For each disk that can: "Choose *name* button", then what it holds and its serial number; "Go Back button" | If the list changed, the arrival also says "The disks are not as they were. Choose again." |
| Erase this disk? | The title, the disk's name, what it holds, its serial number, "Everything on this disk will be deleted. This cannot be undone.", and what will be done to the start-up keys | "Go Back button"; "Erase and Install button" | Return on either does nothing: Space presses it. |
| This disk cannot be used yet | The title and why | "Go Back button" | |
| Installing Rouge | The title, "Do not switch the computer off or take the stick out." | Nothing to go to | Each step as it starts: "Preparing the disk", "Copying Rouge", "Checking what was installed", "Finishing". No percentage. |
| Rouge is installed | The title, "Take the stick out, then restart.", the start-up keys | "Restart into the computer's settings button"; "Restart button" | Comes by itself. |
| Rouge was not installed | The title, why, and whether the disk was changed | The same two buttons | Comes by itself. |
| Rouge cannot be installed on this computer | The title, why, "Nothing was changed." | "Restart button" | Comes by itself. |
| The installer does not answer | The title and what is not known | Nothing to go to | Comes by itself. |
| A password (the setup's kind of field; the installer has none) | "Password password text" | "Password again password text" | Typed letters are said as "•", and the field as a count of "•". A plain field says the letters. |

Not walked: "Looking at this computer" (shown for a moment), the box "Erase it, although other disks can lose
data" (the stand-in has no such disk), and the first setup of a computer (no program yet, T497).

## To try on a real image

Not possible before image 33 (T2711). On the stick and in the first setup of a new computer:

- The keys: "Starting the screen reader", then the reader's own words. On a slow machine, 9 to 20 s apart in
  setup.
- Off and on again at once, and off, on and off: the reader ends on the last one.
- The reader gets the keys (its own commands work, and it says typed letters), and no other program can take
  them. On the stick this needs the system manager to answer for `rouge-screen-reader.service`, with every
  file of the unit under /usr.
- The volume keys while it speaks.
- A password in the real setup, typed: never a letter. The image's voice says each dot as "circle".

## What a new page must do

A reader comes only to what Tab reaches, and a status that appears with its page is not said. So what a page
says that has no control goes into `InstallerPage`'s `said`.

## Walking it again

`desktop/apps/installer/test/orca-walk.sh all`, as a hosted job (the file says how). It prints a `HEARD` line
for each key. Orca's own logs come back with the job.

Orca keeps its debug file in a buffer. Read while it runs, the file is seconds behind, and what is left in the
buffer is lost when Orca is ended: the walk starts it with that file written line by line.
