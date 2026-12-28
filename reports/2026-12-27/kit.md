---
date: 2026-12-27
area: kit
coordinator: kit-coordinator
---

# Kit, 2026-12-27

## In short

The owner answered what a web page inside an app may do (T1656, D255). That starts the first real piece of the browser work: the engine in a program of its own (T2054).

In the evening the owner approved the system menu (T2200), the keys that switch apps (T2208) and the network's menu (T1897), and chose what happens when somebody else signs in at the same computer (T1939). The menu and the keys are being built, the network's menu is on `main` since the last hour of the day, and the last has its tasks.

What most needs the owner now: how a person sees the desktop of an agent, and what the agent does while they are there (T1927), and the look of the window's buttons (T2306), which the owner asked for in the evening.

There are several desktops now (T629). A key, or three or four fingers on the touchpad, takes the whole desktop to the side as a card, a window that is carried to the side goes along, and the menu bar shows a dot for each.

Windows open and close with the standard motion (T1116, D254). The owner chose it the evening before, and on both real machines no picture was lost while windows opened and closed.

The locked screen is drawn as the owner approved it, by a program of its own (T2218). It is on `main`, and the base puts it into an image next.

The screen looks after itself now: it dims, locks and goes dark when nobody uses the computer, and it is locked before each sleep (T2205, T2204). And the desktop speaks the eight languages of the first release, as drafts (T2209).

Fourteen builds are on `main`: the thirty-ninth to the fifty-second. The whole checks of `main`, both versions of macOS included, are green with the fifty-first. With the fifty-second they are green on its branch, and `main`'s own have just begun.

On the board today: 105 tasks opened and 94 done in this area.

## Landed on main

Each build was read job by job before it went in.

**What a person sees**

- Several desktops (T629, ae8d13980): by key, by fingers, by a window that is carried, and by a press that leads to a window on another one. An app is told when nobody sees its window, and draws once a second there.
- A window fades in as it grows to its size, and leaves the other way (T1116, 0a5fd4155).
- The lock key is heard with every keyboard layout (T1967, d7ec51aac).
- The unread count of a selected row can be read with every accent (T1973, 15e88b2dd).
- Software keeps an app's icon on the screen while a search changes, where it read it again before (T1986, by the apps' coordinator).
- When setup is started again after a recovery key was shown, its first page says that the earlier key opens nothing (T1817, f03fb7a27).
- The level bars in the menu bar move with the sound (T1614, d1042e094).
- A title uses the free room of a narrow window before it is cut, in our windows and in those of other makers (T2024, d1042e094).
- What is typed while a field or a button is switched off goes nowhere else (T1886, d1042e094).
- Emoji in 3D are in the published image (T131, D253).
- The chosen row of a menu blinks once as the menu leaves (T1592, D249, c8de522f3).
- Lists in GTK apps show their words whole with our larger text (T1844, c8de522f3). The tails of g, p and y still lose a row or three of pixels in the lowest of them.
- GIMP has the right text size (T2091, c8de522f3). It was taken for another kind of app, because its image library brings one along.
- Chinese, Japanese and Korean characters take the shapes of the languages a person reads, also in an app that is in English (T2093, c8de522f3).
- A title is centered in a window that shows no controls (T2047, c8de522f3).
- Files shows dates and sizes from the first picture of its window (T1133, T1726, T2118, 993d12960, by the apps' coordinator).
- The menu bar names an app by its installed entry: LibreOffice's second window says "LibreOffice" and not its program's name (T2065, 993d12960).
- A slow finger scrolls apps of one more toolkit as far as a fast one does (T1881, 993d12960).
- A press counts against what is on the screen by then, also in the moment a menu goes (T1592, 993d12960).
- With Reduce Motion on, what would move fades in at its new place (T1724, 263f8fea7). An app can ask for the setting. On macOS it is read as the app starts; that a change is heard while it runs is not shown yet.
- Tasks no longer ends at its start now and then (T1887, 263f8fea7). Any app of ours could meet the cause.
- Our own apps follow the choice of Command or Control while they run (T1796, D257, 263f8fea7).
- A change of light and dark reaches the apps also when the settings service was away as it was made (T2124, 263f8fea7).
- An installed app keeps its own name, icon and start, whatever a file of the same name in the person's folder says (T2164, 263f8fea7).
- What is typed while an app of several windows is busy waits for the app's answer, and then goes where the person was typing (T1998, 95865a3af).
- After a restart only those windows come back that a person has seen (T2165, f92f43261).
- On macOS an app's window that is asked to come to the front always does (T2212, f92f43261).
- When nobody uses the computer, the screen dims after 9 minutes and 45 seconds, and at ten minutes it locks and goes dark (T2205, 1df86d3c0). Any touch in the dim brings it back. A person can choose another time or none, in a file for now.
- The screen is locked before the computer sleeps, and nothing of the desktop is seen at the wake (T2204, f634899c9). Tried with a stand-in for the sleep, not with a real one.
- The desktop's own texts are in eight languages, with dates and times as the person's region writes them (T2209, c794e7615). No native speaker has read the seven translations yet.

- A click that brings a window forward does not press a delete button or move the caret in a text (T2210, D213, 3631de379). Everything else acts on that first click, as before.
- A menu bar that hangs is started again by itself (T2211, 3631de379). It has a minute until its first picture and ten seconds after that.
- Windows stay where they are when a monitor leaves while the screen is dark, and comes back (T2261, daccc5323). Tried without a real monitor.
- Korean text breaks between words (T2236, 3631de379). Chinese and Japanese stay as they are.
- Web pages in our apps are sharp on Linux at every scale of the screen (T1688, 31662a925). Before, a page had one pixel for each point, and looked soft on a screen with a scale of two. Seen on a real graphics card too.
- What is copied from a menu arrives also when the pointer leaves the menu at once (T2293, 31662a925).
- An answer in the Tasks app shows at once, where it took several seconds (T2298, 31662a925). The app waited for word from the system's file watcher; it reads the file itself now after each answer. The owner's own Tasks app runs with it.
- The menu bar has Wi-Fi's item, and the Control Center its tile, with one menu for both (T1897, 651375f88): a switch in its first row, the network joined, the saved ones and the others by strength. Tried with a stand-in for the base's service, not yet on a real computer. A network that needs a password is listed, and cannot be joined from there yet.
- Files keeps the known end of a transfer in three more cases (T2258, T2259, T2262), and Software repairs an app's pages after a shared repair (T2277, 3631de379, by the apps' coordinator).
- The Tasks app writes times as the person's region does (T2266, 3631de379, by the apps' coordinator).

**For the apps**

- The computer's accounts, and each change of one, with an end that says whether it was done (T1830, d9efd7dae). It is written against a stand-in: most of the calls are not in the base's service yet.
- The first person's account is made by the real service on the built image, with the recovery key after about three seconds, and signs in, also after a power cut (T1817, 8cfe21dde, with the base's fourteenth version).
- Settings and Files can read whether a person may change the data of apps, read the account afresh right before they act, and change a person's further languages and formats (T2144, T2154, T2170, 8cfe21dde, by the apps' coordinator).
- An app sends a password to one of our services without reading it (T1825, fbfb82d2f). Two outside readers read it three times.
- A style that the framework does not know is named once in development, where it was passed over in silence (T1944, b218d884e).
- Files' test says which of two causes made it wait (T2015, by the apps' coordinator).
- A sidebar's rows and their buttons are told apart by ear: "Eject Atlas 7, Disk 2" (T2038, T2046, d1042e094).
- A right-click on a table's row opens a menu for that row, or for all that are selected (T1670, c8de522f3).
- An app's windows, open folders and panel sizes can be saved when the disk is full (T2063, D554, 993d12960). The room is set aside at the app's first start. The apps' coordinator found that two starts at the same moment could lose what one had just made; it is repaired. So is a write that found no room now and then, about one in 400, where two of an app's connections wrote without a pause (95865a3af). The trial on a real computer with our own kernel lost nothing in any case (T2063).
- An app can hold on to items of a USB stick and know that they are still the same ones, and let go of all of them before an eject (T2037, c8de522f3). Checked on made-up disks of the kinds that sticks have, not yet with a real stick.
- An app can offer the windows of a run of it that crashed (T2075, D559, c8de522f3).
- An app's package can carry one small compiled program of its own (T2067, T2070, c8de522f3). Software's reader of a store's list is the first.
- An app opens a folder below an open one and never leaves the disk, whatever is put in the way (T2045, 993d12960).
- An app recognizes a database that a newer version of itself made, and leaves it as it is (T2102, 993d12960).
- A choice in a file dialog on a USB stick is proven by what Files holds open (T2137, 263f8fea7, with the apps' coordinator). Checked on made-up disks, not with a real stick.
- Settings can read and change a person's choice whether the desktop looks for a network's sign-in page (T2160, 263f8fea7). Nothing looks for one yet.
- Files and Software: icons by the file's real name, a newer database refused before it is opened, an app's page read again after a round of updates (T2115, T2151, T2166, 263f8fea7, by the apps' coordinator).
- Settings can follow what a person answered to an app's questions, also when another window changes it (T1744, 95865a3af). It is written against a stand-in: the base's service comes with the dialog for an app's first start.
- Files tries a conflict once more where the disk's list was busy, and only the person's choice starts a new attempt (T2191, 95865a3af, by the apps' coordinator).
- Two pieces for the apps' own tests (T2149, T2153, 993d12960), and a check that names the app whose manifest is missing (T2114).
- A page from the web runs in a program of its own on Linux: one that crashes leaves the app alone, and one that stands still can be ended (T2054, f92f43261). macOS follows.
- The rows of a sidebar can have a menu, and a row that cannot be opened for now says so (T2060, f92f43261).
- A popover that has a surface of its own can hold text fields (T2043, f92f43261).
- An app that is told to end finishes a write to its database first, up to four seconds, with its windows already gone (T2231, d0d8cb06b).
- A dialog can have one button, and a menu can be opened by a key (T2200, ace8ab7a8).
- The lock screen's bar, clock, person and moving gold are a package of their own, for the lock screen, the sign-in and the setup (T1945, T2218, 770e05d78).
- Dates and times in a person's words and order come from the framework (T2209, c794e7615).
- Files keeps the known result of a transfer also when its database was busy as it was to be written, and does no transfer twice (T2249, 2b427e687, by the apps' coordinator).

- An app that shows web pages names the web engine's package when it is packed (T1662, 3631de379). The base builds that package.
- An app can see the external disks that are connected, open one and eject it (T2035, daccc5323). It is tried against a stand-in for the base's service, not yet with a real stick. The apps' coordinator has begun with it in Files (T2031).
- An app that is always kept ready and crashes comes back after a second, and more slowly when it crashes again and again (T714, daccc5323).
- What an app asks of a popover reaches it also where the popover has a surface of its own: the focus, a password field's, a scroll, an edit (T2217, fe2995bd9). Checked on Linux; on macOS it was only read (T2295).
- An app of ours can read which Bluetooth devices there are, connect them and pair a new one (T2224, fe2995bd9). It is written against a stand-in: no image has the base's service yet.

- The spinner's ring can fill as a progress bar does, and goes from not knowing how long to knowing in one movement (T1925, 651375f88). The owner saw it on Software's updates page.
- A row of a menu can be a switch, which leaves the menu open (T1897, 651375f88).
- Quick Look comes without its Open button where an app has nothing to open with, as in Files' dialogs (T102, 651375f88).

**Under the hood**

- The program that draws the locked screen (T2218, 651375f88). The password stays with the compositor: the program is told how many dots to draw and nothing else of it. When it is slow or ends, the plain cover stands in its place, and the password still opens.
- The compositor for people is built without anything that only the checks use (T1995, d1042e094). The base's coordinator builds the image for people with it next.
- A design preview whose branch changes compiled code takes a program that a hosted Mac built for that branch, in about four minutes (T2087). Nothing is compiled on the owner's Mac for it.
- Windows share the pictures of their shadows, so that a click on another window makes none anew (T629, 9cdf33945).
- A drawing of the canvas off screen never starts a build that nobody asked for, and a preview opens also from a folder with a long path (T2014, T1943).
- The preview's window stops at the width where its menu is clear of the switch for light and dark (T1616).
- A listener on the board holds only what it needs of a finished task (T2010, 7f5a10216).
- The desktop's checks give their verdict in about 14 minutes instead of 23 (T2128, 993d12960). None was left out.
- An agent can run a job of its own on a hosted Mac (T2054, 9b13581e7).
- The desktop draws from one database in memory, with the notices and Do Not Disturb as its first tables (T1864, D258, 263f8fea7). It looks and behaves as before.
- The framework's checks are split anew, three times (T2140; the last with f92f43261). A whole run, macOS included, took 18.4 minutes, and 23 and 26 where a new version of the renderer had to be built. The goal is 18, read from three runs in a row.
- The calls behind Sleep, Restart, Shut Down and Sign Out are there for the system menu (T2200, f92f43261). Nothing in the desktop uses them yet.
- The sound's volume and mute come from the desktop's database (T1864, 5fd67a4be).

- A change to the apps alone has its checks in six and a half minutes, where a whole run took eighteen (T2287, daccc5323). The apps' coordinator lands such a change itself, and did so the same evening.
- A task can be marked as a priority, by the lead coordinator alone, and the Tasks app shows those first, with a small flag (T2285, d95626995). The owner's Tasks app runs with it.
- Five looks that a person had to take on each new image are lines of the image's own tests, and four times are read by a small program (T2213, closed with fe2995bd9). It ran on the test computer: what is drawn under a blur missed no refresh of the screen, and the first frame of Files always holds its list, one refresh after the list is ready (T590). The launcher's first opening after an update still takes long enough to be noticed (T1046).
- The week's review of how this part of the repository is laid out is done (T2268, 3631de379). A new check of the compositor, and each note to the apps, is a file of its own now, so that two branches no longer meet in one place.

## Decided

- The progress bar stays as it is (T804): "Yes that looks good."
- A notification that nobody clears goes by itself after a week, apps take back their own when they no longer matter, and a cleared one can be found for a little longer (D256). The last is designed next (T2072).
- Emoji are Noto 3D, in two picture sizes, as large as on a Mac (D253).
- Windows open and close with the standard motion (D254).
- The first release speaks eight languages: English, German, French, Spanish, Brazilian Portuguese, Italian, Simplified Chinese and Korean (D262).
- Chinese and Korean are typed with fcitx5, an existing open program, if everything it shows can be drawn in our look (D263). Control-Space switches, and the menu bar shows the current method while there is more than one. The trial says that it can: what it shows is drawn by us or not shipped (T1922).
- Command-Tab and Alt-Tab go between apps, and the key above Tab between the windows of one app (D264).
- When somebody else comes to the front at one computer, the sound of the desktop behind stops, and an administrator may sign that person out (D265).
- The system menu has macOS's order, asks only when something is unfinished, and closes the apps' windows first (D266).
- Command or Control for shortcuts is one choice for the whole desktop, and Command on a PC is the Windows key (D257).
- The desktop draws from one database (D258). An app's database is its own and may change as the app needs (D259). Online accounts belong to the system (D260). A person's settings are one file they can read (D261).
- A web page inside an app does less than one in the browser (D255): outside sign-ins and saved passwords belong to the browser, and a link opens there only after a press. The camera, the microphone and the like are in our browser from its first release, and in other apps later.
- What an agent waits for is shortened (the lead coordinator, for the owner): builds of three to five pieces instead of eight, a short way for a change to the apps alone, and no new design round while about 45 of them wait for the owner.

## In progress

- **The reason an app gives for wanting the microphone, in its package (T2304, D450).** Begun in the evening. It stands in a section of ours, so that a package still installs on other Linux systems.
- **The network's menu (T1897).** Approved: "Yes that's good. Ship it!" The menu is on `main`. After it come the notice that joining failed, and the field for a password; two outside readers have read the calls that carry it, and what they asked for is one gap in a test.
- **Bluetooth (T2224).** The base's service is on `main` since this evening (T2252), and so are the calls to it. A trial for real devices is ready and goes with the base's next image. The menu is drawn like the network's, as the owner asked, and is with them: where a new device is added, and who may forget one that others use too.
- **The web engine in a program of its own, on macOS (T2054).** The Linux half is on `main`: within the limits agreed for its speed, on two real machines too, and read twice by readers who did not write it. The macOS half is built. Three readers have read it; the design stays, their corrections are made, and it is in its whole run again.
- **Shortcuts with Command or Control (T1796).** The choice is kept and our own apps follow it. How a new computer starts, and what Command does in other makers' apps, is with the owner.
- **The keys that switch apps (T2208, D264).** The owner chose the row of large icons. Command-Tab and Alt-Tab go between apps, and the key above Tab between the windows of one app. The keys are built and in their last checks; two outside readers have read the rule for a copy made just before the switch. The row of icons comes after them.
- **The system menu at the bar's start (T2200, D266, with T933 and T1790).** The owner asked for it on the 22nd, and the mark is in the bar since then without a menu. Both things it waited for were on `main` for a day before I saw it. The owner asked for macOS's order, saw it and approved it: "Good. Ship it!" It is built in two steps: Sleep, Lock Screen and the key first, then Restart, Shut Down and Sign Out with their question. Today other makers' apps are ended without a chance to ask about unsaved work. The desktop will close their windows first, as the red button does; the base's side for that is on `main`.
- **Several people signed in at one computer (T1939, D252, D265).** How it works is written and agreed with the base's coordinator. The sound of a desktop behind stops, and an administrator may sign out the person behind. Our pieces of it have a task each (T2313 to T2317).
- **Typing Chinese and Korean (T1922, D263).** The owner said yes, on condition that all it shows is in our look. The design is written, and the first piece is being built. Two smaller questions are with the owner: which list of Chinese words, and what the Korean key on a keyboard does.
- **The window buttons without their border, with some depth and a better hover (T2306).** Three looks and three hovers are with the owner.
- **The dock (T780).** The folder's card has its two-line title now, near the edge. That, a darker or bolder icon for Settings (T2310) and the new folder icons (T1907) are with the owner. The folder icons had been ready since the evening before, but their question never stood in the inbox; the owner had to ask for them.
- **A window that keeps to a size an app gives it (T2309).** Files' dialog needs it when it changes between its small and its large form.
- **Networks with a sign-in page (T751, with the base).** What each side does is agreed. The choice to turn it off is there (T2160); the window comes after the web engine (T2161).
- **The desktop's one database (T1864, D258).** The sound's volume, a value that changes while one looks, comes from it now, as quick as before. The battery is next, with its menu (T2223).
- **A sidebar's rows get a menu, and an order that a person can change by dragging (T2060).** The owner asked for both in the morning for Files' favorites (T1690). I left the framework's part waiting for eight hours before I saw it. The menu is on `main`; the dragging is with the owner as a preview, with one question: whether the rows make room or stand still.
- **The program that draws the approved lock screen (T2218).** It is on `main`, drawn as approved in all six pictures. What it may say to the compositor and hear from it was read by three readers who did not write it. None found a way for the password to reach it, or for it to open the screen. What is left is the base's element that puts it into an image (T2296), and a look there: it was not yet seen on a real graphics card or through a real sleep.
- **A game in front (T1961, with the base's T1955).** What each side does is agreed. The game counts as an app that keeps the screen on, because a game pad says nothing to the desktop.

## Found

- The checks have grown: the desktop's verdict took 24 minutes and the framework's 26, where our notes say 15. Both are shorter since today (T2128, T2140).
- A check could stand still for ever where the system kept a pipe open that nobody held. It is ended after ten seconds now, and says so (T1633).
- A press in the menu bar at the very moment of a choice in the dock's menu could be lost. The renderer read the press against what it had drawn last, not against what was there by then. It is repaired: none of 840 presses lost, where 10 were (T1592).
- Tasks ended at its start now and then, and 14,926 starts did not show why. The cause is known: the app started another program at the moment a graphics driver was being closed again. Any app of ours can meet it (T1887). With the repair a check that failed ten times of ten passes ten times of ten. It costs about 22 MB with thirteen drivers installed, most of it shared by all apps, and 0.4 MB on a machine without a graphics card.
- A popover with a text field ends the app where popovers have surfaces of their own (T2043). Nobody met it. Both that and a second field that did not keep the keyboard are repaired (f92f43261).
- Apps did not hear a change of a setting that was made while the desktop's settings service was away (T2124). The repair is heard in 20 of 20 trials, where none was before.
- Today's web view can end its app at a start on macOS, where a window is laid out before the engine is loaded (T2054). The macOS half of T2054 takes the cause away.
- I wrote a number into the framework's list of its interface by hand, and it was wrong; the whole run said so. The list is written by the program alone from now on.
- Tests that wait for a file's change are red now and then on a busy Mac (T2052).
- Of the 89 tasks of this area that say what they wait for, eight were finished, eight could go on, and ten named the wrong thing (T2202). They are put right.
- The same look through the design pages found ten things that were decided and that nobody had begun. Eight are begun today (above). The others have a task each now: the two later steps of the lock screen (T2219, T2220), and the menus for sound and battery (T2222, T2223).
- On macOS an order to bring a window to the front was lost now and then (T2212): 149 times in 1,500, each time while the framework still had it written down that the window had the keyboard. The repair gives the order always.
- At a restart, apps lost their screen before anybody had told them to end (T2231). The base's coordinator found it on the test computer and has repaired its half. The framework's half is that an app which is told to end finishes what it is writing, where it had a fifth of a second. Both are on their way to the next images.
- The trial of showing the screen or a window to others is over (T2131, for the base's T2057). It ends cleanly in all the ways that were tried. Firefox and Chromium show a window that our desktop hands them, straight from the graphics card, on two kinds of card, at 60 pictures a second. The trial's code stays on its branch.
- The published image is built without the part of the framework that lets a menu open out of the menu bar (T2213). No menu there needed it so far; the system menu would not have opened at all. The base puts it in with its fifteenth version.
- On the test computer, of the four apps that were open before a restart only Files came back by itself. Tasks and Demo had been opened again by the test session.
- A change that makes a popover answer an app at once broke Copy from a menu in our own checks (T2217). It was taken out of the forty-seventh build. The cause is found and repaired: the seven groups of checks that open a menu pass ten times of ten on both kinds of processor. It went in with the fiftieth.
- At rest, the desktop's own program wakes a thread of the graphics driver far more often than a program with one window does (T2289). A reading on the test computer shows where it comes from: a surface that is made ahead and not shown. The Control Center's half of the repair is built; a second reading there says whether it holds.
- The forty-ninth build was red on `main` in one check of 7,345. The check has a small app of its own that asks for a file dialog, and that app answered for a window it had just closed, so the compositor ended it. With that moment made longer it failed three times of three; with the repair (409b169fc) nine of nine pass.
- Copy chosen in a menu was lost each time the pointer left the menu at once (T2293): 24 times of 24, and none of 24 where the pointer stayed. The renderer forgot the press that the clipboard asks for as the pointer left. It showed once in many runs of a check before. The repair is in the fifty-first build.
- The Mac on which the agents run is short of memory, and the system's own file watcher holds a good part of it. Clearing 43 finished work folders (T2288) did not change that.
- The framework no longer compiled with the smaller set of parts that the published image names (T2043). No image was built from that state. It is repaired, and a check compiles with exactly the image's set now (fe2995bd9).

## Waiting for the owner

43 questions and previews of this area. The newest first, with what each holds up:

- The window buttons: which look, and what the hover does (T2306).
- The dock's folder card (T780), the icon of Settings (T2310) and the folder icons (T1907).
- Bluetooth's menu: where a device is added, and who may forget one (T2224).
- Typing Chinese and Korean: the list of words, and the Korean key (T1922).
- How a sidebar's row is dragged (T2060), for Files' favorites.
- Where a cleared notification is found (T2072).
- Which of Command and Control a new computer starts with (T1796).
- How a person sees an agent's desktop (T1927).
- Two points of the data design: small files for the services, and a copy of an app's database before it changes shape (T1868).
- The looks of the first dialog (T1734), the bar over a full screen app (T1639), the bar on other makers' windows (T828) and the checkbox (T1870).

The others, by task: T372, T1974, T1960, T1953, T1672, T1543, T973, T1941, T1661, T102, T545, T1139, T606, T772, T791, T741, T1612, T951, T822, T332, T1902, T662, T614, T1900, T1806, T1893, T454, T1593.
