# What the computer's services keep

This page says what each of the computer's own services remembers: what it keeps, how large it may grow, who may change it and whether it goes into a backup. It is for anybody who wants to know what the computer remembers, and for developers: **if you add a service, add its row here**, in the table for the computer or for a person and in the [table for engineers](#for-the-engineers) ([Adding a service](service.md)).

The computer's services keep small files, and no database ([D281](../../decisions/D281-the-computers-services-keep-small-files.md)).

The rows were read against the source on 2026-12-29; nothing was run for this page. What is not in the system yet says so.

Services are programs without a window that belong to the system.
Some belong to the **computer**: one for everybody.
Others belong to a **person**: one each while they are signed in.
The name in brackets is the program's name.

Words used below:

- **Sandboxed app:** an app that is shut in and sees only what it was allowed.
- **Encrypted system area:** a small encrypted store of the computer's own, open while it runs. It is not anybody's folder.
- **Account card:** the name, picture, language and keyboard of one account.
- **Not ours:** another project's program, which chooses its own format.
- **Administrator:** a person who may change things for the whole computer.

A dash under "At most" means that this page gives no figure.

Backups are not built yet. The backup column is what the plan says: it takes each person's folders (without caches) and their account card, and nothing else of the computer's.

## The computer's

| Service | What it does | What it keeps | At most | Who may change it | In a backup |
| --- | --- | --- | --- | --- | --- |
| **Sign-in and accounts** (`rouge-accounts`) | Makes and removes accounts, opens each person's folder, keeps disk space free for the system | One record per account; notes on changes under way and on the last sign-in; wrong-password counts; a history of changes to each account's password and keys (the last five of each kind, with who made them); what administrators need to give somebody a new password; a list of removed accounts | Not limited in the code | The service, when asked. A person: their own name, language, formats, keyboard, password, recovery key, extra protection of their folder, and removal. An administrator: adds and removes others, makes somebody an administrator or not, and can set a new password for somebody who forgot it (not for another administrator, nor where extra protection is on) | Only the account card |
| **Networks** (NetworkManager, not ours) | Joins Wi-Fi and cable networks | Saved networks and their passwords; whether Wi-Fi is on | — | The person at the screen or first setup, through our `rouge-network`, and the system itself; only whoever saved a network, or an administrator, may forget it | No: typed again |
| **Wi-Fi choices** (`rouge-network`) | Says how the network is, and joins | For each account: whether it turned Wi-Fi off, and which networks it saved first | 128 KB | The service, when the person at the screen asks | No |
| **Bluetooth** (BlueZ, not ours) | Connects devices | Paired devices and their keys | — | BlueZ, by its own rules | No: paired again |
| **Bluetooth choices** (`rouge-bluetooth`) | What the desktop and Settings talk to about Bluetooth | Whether Bluetooth was switched off (one answer for the computer), and which account paired each device first | 64 KB | The service; only whoever paired a device, or an administrator, may forget it | No |
| **External disks** (`rouge-disks`) | Opens and ejects plugged-in disks | Who has what open, and whether everything was written to each disk; forgotten at restart | 256 disks | The service, when a person asks to open or eject | No |
| **Order of wired network ports** (`rouge-cable-write`, not switched on yet) | On a computer with several wired ports, writes which comes first | A small settings file per port, and when it last wrote; forgotten at restart | 8 ports | The service, asked by `rouge-network` alone | No |
| **Memory guard** (`rouge-memory`) | Pauses apps when memory runs out | The list of what it paused; forgotten at restart | 512 apps | The service | No |
| **Light sensor's setup** (Mac only, `rouge-apple-fwextract-als`) | Gets the Mac's light sensor ready at each start | The Mac's own factory calibration, one file | 64 KB | Put there once by hand by an administrator; the service only reads it | No |
| **Computer name, language, keyboard, time zone** (systemd's, not ours; we check the files) | Remembers the four answers | One small file each, and a last good copy | 4 KB a file | An administrator, or first setup | No |
| **Screen reader last on** (`rouge-accounts`) | So that the sign-in screen speaks by itself after a restart | One yes or no for the computer: a small file that is there for yes. No name and no time of a person with it. A factory reset removes it | One word | The sign-in screen, first setup, and the compositor of the person at the screen; no app | No |
| **Sleep times** (`rouge-idle-guard`) | Puts an unused computer to sleep | Minutes of no use before sleep, on battery and on mains power | 4 KB | An administrator | No |
| **Which system starts** (`rouge-idle-guard` with `rouge-update`; only where Windows is there too) | Settings' choice of what starts when nobody presses a key. **Not in the system yet** | The chosen system, and how long the list of systems stays, kept with the computer's start-up settings | Two settings | An administrator | No |
| **Sleep history** (`rouge-sleep-record`) | Notes each sleep and wake | One line per sleep: when, how full the battery was, what woke the computer | 100 lines | The system only; every program may read it | No |
| **Battery** (UPower, not ours) | Battery level and history | History of battery level (also of wireless mice and keyboards), and the charge-limit choice | — | UPower, by its own rules | No |
| **Power mode** (`rouge-power-modes`) | Saver, balanced or performance | One word, forgotten at restart | One word | The person at the screen | No |
| **What apps may do** (`rouge-answers`) | Remembers each person's yes or no to an app (notifications, files, microphone, checking that it is you; not all are asked yet) | One file per person | 128 KB and 1,000 apps a person | The service, when asked for that person | No |
| **System updates** (`rouge-update`) | Fetches the next system version | The last change, versions set aside and earlier changes; also small notes: which graphics cards are there, that a game put an update off, how replacing an old signing key went | — | The updater | No |
| **Start files** (`rouge-esp-pieces`) | Writes the files that start the computer after an update | Which start files were tried or given up, and the last problem | 16 KB | The program | No |
| **Crash records** (`rouge-crash-logs`) | Saves what the system wrote when it crashed | The crash texts | 20 crashes, 4 MB | The system only | No |
| **First setup** (`rouge-setup`) | Walks through a new computer (its screens are not built yet) | How far you got. Emptied once the account exists | — | The setup program | No |
| **Encrypted system area** (`rouge-machine-area`) | Makes and opens that store at each start | The store itself, and a one-word note of what protects its key | — | The system only | No |
| **Machine number** (`rouge-machine-id-keep`; only computers without a security chip) | Keeps the same number for this installation at each start | One number | One line | The system only | No |
| **Disk bookkeeping room** (`rouge-metadata-room`) | Sets disk space aside for the file system's own records | A short note, only when it could not finish | One line | The program | No |

**Keep nothing over a restart:** the sign-in screen; the check whether a network wants a sign-in page (`rouge-online`); a second person's view of an open disk (`rouge-disk-views`); sign out, restart, shut down (`rouge-leave`); speaker protection (`rouge-audio-dsp`); game mode; the graphics card description for containers; the watch over programs from outside the system; and the disk, firmware-update, printing and clock services (not ours).

**Mac fingerprint service** (`rouge-apple-biometrics`): writes no file of its own. What the Mac's security chip keeps for it is not described here.

## A person's

| Service | What it does | What it keeps | At most | Who may change it | In a backup |
| --- | --- | --- | --- | --- | --- |
| **App installing and updating** (`rouge-apps`) | Installs, updates, removes apps | Unfinished jobs, updates that wait for your yes, the automatic-update switch, when it last looked, your languages, and what it last saw of the app lists. On removal it also takes the app out of your "open with" choices | 4 MB a file; 20 jobs waiting | The service, when your programs ask | Yes |
| **Screen and keyboard light** (`rouge-power`) | Sets brightness | Your levels, automatic on or off, how soon the keyboard light goes off | — | The service, from your keys and Settings | Yes |
| **App secrets** (`rouge-secrets`) | Gives each sandboxed app a secret of its own, which it locks its saved sign-ins with | One secret per app | 64 bytes an app | Made once, then only read | Yes |
| **Dev environments** (`rouge-environments`) | Runs a person's development containers (closed-off systems for programming) | One record per environment, and the downloaded container images and containers | No limit | The person | The record yes; the images and containers: the plan does not say |
| **Camera, location and similar grants** (not ours) | Remembers what you allowed an app when it asked | Grants per app | Not limited in our code | The program that stores the grants | Yes |
| **Screen reader** (Orca, not ours) | Reads the screen aloud. **Not in the system yet** | Its own settings, and a cache | Not limited in our code | The screen reader | Settings yes, cache no |
| **Sound** (WirePlumber, not ours) | Connects apps to speakers and microphones | Volumes and chosen devices | Not limited in our code | That program | Yes |
| **Temporary-file cleaner** (`rouge-app-tmp-empty`) | Empties apps' temporary folders at the first sign-in after a restart | An empty mark that it has done so | One empty file | The program | Yes (of no use) |

**Keep nothing:** the question to you about an app's permission (`rouge-permissions`; the answers are in `rouge-answers`), requests from sandboxed apps (`rouge-portal`), support for older apps (`rouge-x11`), song pictures (`rouge-now-playing`), the apps' own network (`rouge-person-net`), the spoken voice for the screen reader (not in the system yet), and adding our app sources to your list (`rouge-flatpak-remotes`; it writes into the app installer's own settings).

Not in these tables: the desktop's own settings files (wallpaper, look, keyboard, screen lock and the like).

## How a small file is kept safe

Our services write a new copy and then put it in the place of the old one, so a power cut leaves the old or the new. Most also force it to disk first; the ones that live only in memory (power mode, network status, disks, wired ports) need not. An app secret is written once. This page does not cover how programs that are not ours write their files.

What a person meets when a file is damaged, for some of them:

| What | What happens |
| --- | --- |
| An account record | That account cannot sign in; the others can |
| Sleep times | The computer does not sleep by itself until they are set again |
| Computer name, language and the others | The damaged file is set aside; the last good copy returns, if there is one |
| Unfinished app jobs | They are forgotten, and a new list is started |
| Light levels | The file is set aside; the defaults apply |

## When a database would be better

A database pays off with many entries, searching, screens that update from a query, or several changes that must hold together. None of these services uses one.

- **Sign-in and accounts comes closest.** One change touches several things, so the service has its own safeguard: a note of the change in progress, finished or undone after a power cut. A database would not remove it, because a change also goes into the lock on the person's encrypted folder, outside any database.
- **App installing** has six small files, each written on its own. It does no searching. The Store app's search index is already a database, in the app.
- **What apps may do** can reach several hundred apps a person and rewrites the whole file at each change. It only looks up by app.
- **Screens that update** watch a file and read it again. No service keeps a search result up to date by itself, as a database could.

This is looked at again when a service needs a search or thousands of entries.

---

## For the engineers

`area` is `/var/lib/rouge/area`, the computer's encrypted system area. `~` is the person's encrypted folder. Where only file names are given, the program's source says where they are.

| Service | Where | Format | Runs as |
| --- | --- | --- | --- |
| `rouge-accounts` | `area/accounts/`; copies in each folder's header and inside the folder | JSON; a key of 32 bytes | root |
| NetworkManager | `area/shared/networkmanager/`, `area/shared/networkmanager-state/` | its keyfiles | root |
| `rouge-network` | `area/services/rouge-network/people.json`; `/run/rouge/network/state.json` | JSON | `rouge-network` |
| `rouge-bluetooth` | `area/services/rouge-bluetooth/` (`off`, `people.json`); `/run/rouge/bluetooth/state.json` | a marker and JSON | `rouge-bluetooth` |
| `rouge-disks` | `/run/rouge/disks/errors.json` and `<user number>/state.json` (memory) | JSON | `rouge-disks` |
| `rouge-cable-write` | `/run/systemd/network/50-rouge-cable-N.network.d/`, `/run/rouge-cable-write/times/times.json` (memory) | networkd settings and JSON | `rouge-cable-write` |
| `rouge-memory` | `/run/rouge-memory/frozen` (memory) | text, one line a unit | root |
| `rouge-apple-fwextract-als` | `area/services/rouge-apple-fwextract/` | the vendor's file | `rouge-apple-fwextract` |
| BlueZ | `area/shared/bluetooth/` | its own files | root |
| Computer answers | `area/shared/computer/` (`locale.conf`, `vconsole.conf`, `localtime`, `hostname`, `kept/`) | plain text and one link | systemd's services; `rouge-computer` as root |
| Screen reader last on | `area/shared/computer/screen-reader`; said again in `/run/rouge-computer/screen-reader` | `on` and a line end | written by `rouge-accounts`, read by `rouge-computer` |
| `rouge-idle-guard` | `area/services/sleep/times` | `name=value` lines | root |
| start choice (not in the system yet) | start-up variables; `/run/rouge/start-choice/state.json` | firmware variables, JSON | root (`rouge-update`) |
| `rouge-sleep-record` | `area/services/sleep/history`, `mark` | `name=value` lines | root |
| UPower | `area/services/upower/`, `upower-state/` | its own | root |
| `rouge-power-modes` | `/run/rouge-power-modes/mode` (memory) | one word | root |
| `rouge-answers` | `area/services/rouge-answers/<user number>.json` | JSON | `rouge-answers` |
| `rouge-update` | `record.json`, `displays.json`, `game.json`, `withdrawal.json` | JSON | root |
| `rouge-esp-pieces` | `area/services/rouge-esp-pieces/record.json` | JSON | root |
| `rouge-crash-logs` | `area/crash/<time>-<start>/` | text | root |
| `rouge-setup` | `area/services/rouge-setup/` | the program's choice | `rouge-setup` |
| `rouge-machine-area` | `machine.area`, `machine.area.keeper` | encrypted image; text | root |
| `rouge-machine-id-keep` | `machine-id` | text | root |
| `rouge-metadata-room` | `slow` | text | root |
| `rouge-apps` | `~/config/xdg/state/rouge-apps/` (`jobs`, `updates`, `round`, `held`, `languages`, `catalogues`); edits `~/config/xdg/mimeapps.list` | JSON | the person |
| `rouge-power` | `~/config/xdg/state/rouge-power/state.json` | JSON | the person |
| `rouge-secrets` | `~/apps/<app id>/secret` | 64 random bytes | the person |
| `rouge-environments` | `~/config/environments/<id>/` (`environment.json`, `store/`) | JSON and the engine's own | the person |
| Portal permission store | `~/config/xdg/data/flatpak/db/` | its own | the person |
| Screen reader (not in the system yet) | `~/config/xdg/state/rouge-screen-reader/`, its cache folder | its own | the person |
| WirePlumber | `~/config/xdg/state/wireplumber/` | its own | the person |
| `rouge-app-tmp-empty` | `~/config/xdg/state/rouge-app-tmp/<start id>` | empty file | the person |
