# Notifications and the Control Center on the real desktop

**State: accepted** (T1599, 2026-12-26), but for the owner's question in section 10. Step 1 is built, and of
step 2 the desktop's own notices (T1781, `desktop/apps/shell-notices`): their table, banners, the column's list, Do Not
Disturb and the lock. Steps 3 to 5 are not. The look is settled and is not discussed here: [notifications.md](../../design/notifications.md), section 15.

## In short

1. **The clock opens the column**, first with volume, brightness, the battery, Dark Mode, contrast and motion.
2. **The desktop's own notices come second**: an app that quit unexpectedly, a power cut, a full disk.
3. **Apps come third, through the portal**, the door sandboxed apps already use, each with the person's yes.
4. **A small service of its own receives them**, so that a flood reaches neither the desktop nor the file dialogs.
5. **The system says who is speaking.** An app never sets its own name or icon.
6. **Notices stay on this computer**: in no backup, no history, no log, and never on a locked screen.
7. **The compositor crops the desktop**, so that the edge moves at the screen's full rate over real windows.
8. **Browsers built on Chromium may show no notices at first.** A try with a real one decides when that is repaired.
9. **Five steps**, each useful alone. The first needs nothing new from the base system, the second one small file.
10. **One question for the owner:** how long notices are kept.

Marks: **(R)** read in our code or documents; **(D)** read in public documentation, numbered as in the list at the
end; **(G)** a guess or a judgement. Every limit in section 4 is (G), to be corrected by use.

## 1. The tiles

A tile without a service is left out, not drawn dead.

| Tile | Reads and changes | Given today by (R) | Missing, and whose it is |
| --- | --- | --- | --- |
| Volume | the default output's level and mute | `sound.output` of `kit-system` | nothing |
| Sound output, beside Volume | the outputs, and which one plays | only the default output's name | the list and the choice: kit |
| Brightness | the built-in panel's level | the power service, as the brightness keys use it | external screens: base |
| Battery | charge, time left | `power.battery` | nothing |
| Low Power, in the battery's menu | the power mode | power-profiles-daemon, in the TEST and dev images | a family for it: kit. T1620 replaces the daemon behind the same interface: base |
| Dark Mode | `colorScheme` in `appearance.json` | the portal service reads the file; I found nothing on `main` that writes it | a family that writes it: kit |
| Accessibility: Increase Contrast, Reduce Motion | `contrast` and `isMotionReduced`, same file | the same | the same family. What Reduce Motion then does: T1724 |
| Keep Awake | which app keeps the screen on; stop, allow | the compositor's `awake` lines | the owner's answer on T868 |
| Do Not Disturb | whether banners show | none needed, it is ours | comes with the banners, step 2 |
| Bluetooth | on or off, the devices | BlueZ runs, pairings last | a family, and an agent that pairs: kit |
| Wi-Fi, Airplane Mode | the network | no network manager in the image | Q400, T197, T897: base |
| Night Light, Record Screen, Zoom, Screen Reader | | none | the compositor first; Night Light's schedule also needs a location: base |

**The appearance family is small enough for step 1** (G): one file of four keys. Two families that only read, `power`
and `storage`, are about 300 lines each (R). It writes a new file and renames it over the old one, and keeps keys it
does not know (R: the file's own rules). Settings writes through it too, and two writers take turns by a lock. In step
1 only Accessibility has a chevron: the others have no menu in the bar yet. The battery is plain text there, its charge
and the time left, and becomes a tile to press with the power modes.

## 2. Who receives a notification

There are two standard ways for an app to send one:

- **The portal**, `org.freedesktop.portal.Notification`. Its front end knows which sandboxed app calls, and passes the
  app's id to a backend of the desktop's (D 1, 2).
- **The bus name** `org.freedesktop.Notifications`. The app speaks to the desktop itself and names itself (D 3).

| Software in Flatpak | Way it uses today | How sure |
| --- | --- | --- |
| GTK apps, KDE's library | the portal | GLib has a backend for it (D 4); KDE's developers' list, 2018 (D 7) |
| libnotify since 0.8.0 (2022), and Firefox through it | the portal | its release notes (D 5); a Mozilla bug's comments (D 6) |
| Electron | probably the portal | its guide says libnotify (D 8), whose 0.8.3 notes name Electron apps in Flatpak on the portal (D 5). Not known for the newest versions |
| Chromium's browsers | the bus name | its code names it (D 9). That this holds in Flatpak is one comment (D 6), not confirmed for 2026 |
| Qt's own tray messages | not known | nothing found |

**The portal alone comes first.** The bus name is refused to every sandbox today, and 392 of Flathub's 4,224 apps ask
for it (R, T345). Many of those may use the portal once they see that they are in a sandbox (G). **The bus name is a
later step**, with the same receiver, yes and limits. One real Chromium browser from Flathub, on the TEST image,
decides when: if it shows nothing with the portal alone, the step comes soon.

**Who else could call it?** Only the system's own programs run outside a sandbox (D413; not enforced yet, T276). They
use the portal, or section 8. An app that asks for the name is refused, and then often shows nothing (G).

| Process | What it does |
| --- | --- |
| **The receiver, new** | a small Rust service with the portal service's code and limits (128 MB, no network, no devices, writes nothing), and a unit of its own |
| `kit-system notices`, new | a helper of the desktop's program: the receiver's lines in, the person's answers out |
| The desktop's program | writes the table; draws the banners and the column; has the base's picture helper decode an app's picture |

- **Not a module of the portal service**, as its README planned: a flood that ends it would take the open file dialogs
  and every app's settings with it.
- **An app's call starts it**, by the bus. It ends a minute after the last notice, for its counts, once the desktop
  has stored all.
- **It need not stay for later.** An app that takes a notice back starts it again. So does the desktop with a press on
  an old notice, and it sends along what the table kept. Otherwise the desktop only waits for its name on the bus.
- **The desktop reads it by a private socket.** The check our services share (`rouge-peer`, R) refuses sandboxed apps
  there. Whether it can also tell the desktop's program from the person's others is to be tried.

**The owner's rule for every app** (T881, 2026-12-26): the screen draws from a SQLite table, and a separate engine
does the work. Here the receiver is the engine, and the column and the banners draw from the table.

- **One difference:** the desktop's program writes the table, not the engine. A database shared by two processes has a
  fault: a full disk ends the program at its first write (R, T1694). Here that would be the whole desktop.
- **On a full disk** the write is refused and nothing ends (R, T1694). The banner still comes, and the notice is in
  the column. But it is in memory only, and gone when the desktop's program ends.
- **While the desktop's program is away**, the receiver holds the newest 100 notices for up to 10 minutes. If both end
  at the same time, those are lost, which is accepted.

## 3. Who is speaking

The desktop shows the name and the icon of the installed app with that id (`apps.names`, R). An id with no installed
app shows nothing. The desktop's own notices do not come by the bus at all (section 8).

| Who | How the system knows |
| --- | --- |
| An app in a sandbox, by the portal | the front end finds the id, and the app cannot choose it |
| The same, by the bus name (later) | the control group of its bus proxy, checked against Flatpak's own record, as `kit-artwork` does (R). The name it gives is not used |
| Another program outside a sandbox | it could claim any id (R). D413 is the answer: only ours run there |
| A program in a development environment | it cannot send one: the person's session bus is not given to it (R, spec 05). If it gets a way one day, the notice names the environment |

## 4. What one app may send

| What | Limit | Past it |
| --- | --- | --- |
| One message | 511 KB, as the portal service (R) | read past, answered with an error |
| Title, body | 200 and 2,000 characters | cut, with an ellipsis. Bold, italics and links become plain text |
| Buttons | 3, each label 40 characters, what it sends back 4 KB | the button is left out |
| The app's own id for a notice | 255 bytes | an error |
| Picture | 1 MB, a side of 512 | the notice comes without it. The portal allows 4 MB and the same side (D 10) |
| Notices a minute | 20 an app, 60 in all, updates included | the newest waits for the minute's end; those between are lost |
| Kept | 50 an app, 500 in all | the oldest goes |
| Banners at once | 3, one an app | the others go to the column |
| Held for the desktop | 100, pictures for the newest 8 | the oldest goes |

- **"Urgent" from an app is normal**, and no app sets a time, a color or a sound.
- **What a hostile app can still do:** be a nuisance 20 times a minute until it is turned off, and use up a third of
  what all apps may send. Write a text that pretends to be the system, though under its own name and icon.
- **What a notice says is private** (D184): in no log line, no error, no answer to another program. The receiver logs
  an app's id and a count, no more.

**The person's yes** (D190, group 11):

- It is asked in the first-launch dialog, and once more alone if it was refused there. Before it, no notice at all.
- It is each person's own, and a small service of the base keeps it (T1733, designed on 2026-12-26). The receiver asks
  that service at each notice, so a yes taken back in Settings counts at once. No answer from it means no notice.
- **The question about notifications alone is a notice of ours with two buttons, not a dialog:** the app asks while the
  person does something else, so it never takes the keyboard (T1734). While it stands, the app's newest few notices
  are held and the older ones go. A no is the last word until Settings changes it.
- That question comes with step 3, so step 3 needs the service and not the whole first-launch dialog. Until both are
  there the TEST image gives the portal to every app (R).

## 5. What an app hears back

| What the person does | What happens |
| --- | --- |
| Presses the notice | its default action. If it has none, the app comes forward, or starts |
| Presses a button | that action, sent back with what the app gave for it |
| Closes it, or never sees it | the app is told nothing: an app cannot learn whether a notice was shown (D 1) |

- **By the bus name** an app does hear that a notice closed: by its time, the person, the app, or not known (D 3).
- **Coming forward.** The desktop's program got the press, so it asks the compositor for the activation token and
  names the app (R, `activation.md`). The token goes with the action. It is good once, for 10 seconds.
- **An app that is not running.** Actions whose name starts with `app.` start it over the bus (D 1, 4). The public
  page does not say whether the front end or the backend makes that call: to be tried. If it is ours, it needs an
  exception, for the desktop never calls an installed app's name (R, `second-start.md`). The receiver would make it,
  only to the app that sent the notice.
- **Any other action needs the app running.** Otherwise the app opens as from the dock, and the action is lost.

## 6. What is kept

- **The file** is `~/config/cache/desktop/notices.db`, in the person's encrypted folder. Only the desktop's program
  opens it. The rest of `~/config` goes into the history and the backups (R, spec 20), where a message that was
  cleared would live on for months. The price: a restored computer starts with no notices.
- **A row** holds the app's id and its own id for the notice; title, body and time; the buttons with what each sends
  back; whether it was seen; and its picture, already decoded, at the size it is drawn.
- **A row goes** when the person clears or presses it, when the app takes it back, past a limit, or with age (section
  10). When its app is removed, the desktop deletes it, since nobody else can open the file. Spec 04 (9.3) gives that
  to the removal: it needs a word.
- **After a sign-out or a restart** the notices are still there. A press on one opens its app.
- **Never written:** a notice that its app marks as passing (`transient`, D 1). It is a banner, in memory only.
- **While the screen is locked** nothing shows (the owner, T1276) and nothing sounds. After the unlock they are in the
  column, and do not come as banners, but for the critical ones: a banner of theirs that the lock took or held back
  comes then, since a critical notice stays until it is answered.

## 7. The crop

**The compositor does it.** It already keeps the desktop in an area with rounded corners, black outside (R,
`corners.rs`). The crop moves that area's end edge by 392 points and back. The desktop's program only keeps the column
drawn, as it keeps the launcher's panel. New in the compositor:

- **The end edge moves** by the standard Move, 0.4 s in and 0.3 s back. With Reduce Motion it is there at once.
- **A press beside it** reaches the column or nothing. Today one in the black corners reaches what is under (R).
- **The corners:** their pictures are kept while the edge moves, where today they are made again when the area changes
  (R). And a real session can set their radius, which today only a test command does (R).

**The messages** are lines on the channel the program already has for the launcher and Keep Awake (R):

- **The program says:** keep the end edge of this screen's area so many points in, with my surface of this name there;
  or give the edge back. And whether motion is reduced.
- **The compositor says:** the edge is in, or it is back; and why, when a press beside the column or a lock did it.
- **They speak of the desktop's area and an edge**, not of notifications. So T629's card and T1639's bar could use
  them too. That is no promise: neither has the owner's last word.

**The rate.** A frame has 16.7 ms at 60 a second and 8.3 ms at 120. The whole strip is at most 1.25 million pixels at
2560x1600 and 2.26 million at 5120x2880 (computed, scale 2). A list that scrolls in a large window writes 2.37 and
8.31 (R, [frame-cost.md](../../../desktop/compositor/docs/proposals/frame-cost.md)). So the edge should cost less than
scrolling (G); that page's tool measures it before it lands. No window is told, resized or drawn again for it. If the
desktop's program is busy at the press, the column opens late, but it still moves evenly.

| Case | What happens |
| --- | --- |
| A press on the cropped desktop, or on another screen | closes the column and reaches nothing |
| Escape | the column has the keyboard, so the program hears it and gives the edge back |
| Opening and closing | an app's open menu closes first; the focus goes back to the window that had it |
| The lock | the column closes at once, and stays closed after the unlock |
| A window over the whole screen | covers the bar, so there is no clock to press. With T1639 there is one: the app is then cropped and not told, and the card stops showing its picture directly while the column is open. Banners show above it |
| Several screens | the bar is on the main screen (R), so the column is too. The others are not cropped. If the main screen goes, the column closes |

## 8. The desktop's own notices

They use the same table and the same component, and never the bus: the desktop's program writes the row itself. A row
that came from the receiver always carries an app's id, so no app can make one of these.

| Notice | Comes from | Critical |
| --- | --- | --- |
| An app quit unexpectedly, with "Open Again" (the owner, T662) | `apps.runs`, an end by a fault (R) | no |
| Changes before a power cut may be missing (T1702) | `/run/rouge/notices/<uid>.json` (T1621: base), `notices.session` of `kit-system` | yes, since it stays until closed: the design's list has three, and this is the fourth |
| Little space left; almost none | `storage.report` (R), at spec 31's proposed 10 GB; 2 GB and 512 MB | no; yes |
| The battery is about to run out | `power.battery` (R) | yes |
| An update failed | nothing tells the desktop today: base | yes |

**Critical** means that it stays until answered and shows through Do Not Disturb. It is a list in the code, by the
kind of notice: no row, message or app can set it. There is one notice of a kind at a time, and for faults one an app.
Banners show above a full-screen window; none show over the first-start setup or the sign-in screen, where the
desktop's program does not run.

**While a game has game mode** (T1961) only the critical ones have a banner. The others are in the column at once. As the
mode ends the newest three have their banners, each once, also where the desktop's program started again meanwhile. None
comes behind the lock, with Do Not Disturb, or once the column has been open. A passing one is dropped.

## 9. The steps

| | Step | Needs from others | Checked by |
| --- | --- | --- | --- |
| 1 | The clock opens the column: the crop, Volume, Brightness, Battery, Dark Mode, Accessibility | nothing | the crop's cost at two screen sizes; a press beside it reaches no app; the file survives two writers and a full disk |
| 2 | Our own notices, banners, the table, Do Not Disturb | the power cut's file (T1621); nothing for the rest | each notice made to happen; the desktop's program ended in between; a full disk; the lock |
| 3 | Apps by the portal: title and text; a press opens the app | the unit and its names (below) | a flood; every limit of section 4 passed; a real Flatpak app on the TEST image; **two outside readers** |
| 4 | Buttons, tokens, an app that is not running, pictures | who starts the app (section 5) | GTK, libnotify and KDE apps, running and not; broken pictures; the same readers |
| 5 | The bus name, for Chromium's browsers | the name in the permission list | the try of section 2; the same readers |

- **Before the owner's answer on T868:** all five. Keep Awake is one tile, added when it is answered.
- **Under the tiles in step 1** there is nothing. "No notifications" would be untrue while apps are not heard.
- **Later, each alone:** more tiles as their services come, and answering a message inside its notice.

## 10. One question for the owner

**Answered on 2026-12-27: the first** ([D256](../../../decisions/D256-notifications-stay-a-week.md)). With it, the owner asked that apps clear their own notices when they no longer matter (section 6, "when the app takes it back"), and that one that was cleared can be found for a little longer (T2072, not designed yet). So "a row goes when the person clears it" in section 6 will change with that.

**How long should the column keep a notice that you did not clear?**

1. **A week, then it goes by itself** (my lean): the column stays short, and what matters is seen within days.
2. **Until you clear it**: nothing goes by age, but the pile grows, up to 50 an app.
3. **Until you sign out**: the least is kept, but a restart for an update loses what you had not read.

## What the base must give

1. A user unit for the receiver, a second bus name, its private socket and its `.portal` file. `rouge-portals.conf`
   takes only the desktop's and the secrets' backends today (R), so it needs the new one's name.
2. The service that keeps each person's answers (T1733): the receiver reads it, the question and Settings write it.
3. That an app's answers go when the app does, and that an app installed again starts without any.
4. A reading of "an update failed" for the desktop.
5. For step 5: `org.freedesktop.Notifications` in the permission list, behind the same yes.
6. For later tiles: the power modes' own service (T1620), the network (Q400), a location for Night Light.

## Public documentation

Read in December 2026; those marked * were seen only as search results. Nothing of this project was in any query.

- **1, 2, 10**, the portal, its backend and its pictures: flatpak.github.io/xdg-desktop-portal/docs/, the pages
  `doc-org.freedesktop.portal.Notification.html`, `doc-org.freedesktop.impl.portal.Notification.html`, `icons.html`
- **3**, the bus name, version 1.3: specifications.freedesktop.org/notification/latest-single/
- **4**, `GNotification`: docs.gtk.org/gio/class.Notification.html; its portal backend *
- **5** *, libnotify 0.8.0: lists.gnome.org/archives/ftp-release-list/2022-July/msg00102.html; 0.8.3:
  mirrors.sunsite.dk/gnome/sources/libnotify/0.8/libnotify-0.8.3.news
- **6**, Firefox and Chrome in Flatpak: bugzilla.mozilla.org/show_bug.cgi?id=1808174
- **7** *, KDE: mail.kde.org/pipermail/kde-frameworks-devel/2018-November/074525.html
- **8**, Electron: electronjs.org/docs/latest/tutorial/notifications; **9** *, Chromium:
  `notification_platform_bridge_linux.cc` on chromium.googlesource.com
