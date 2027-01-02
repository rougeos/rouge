# The OS part's plan, in order

**Status: the working plan of the OS coordinator, set on 2026-12-18 and shortened on 2026-12-29 (T2527). It is an order of work, not a set of decisions.** The board (`tasks/`) holds each item's state and history. Decisions are in [open-questions.md](open-questions.md).

## What the OS part is for

It delivers the core OS, the way it is delivered and the security foundations. Three kinds of builders stand on them: the desktop, the hardware work (Macs first), and teams that add services. The owner's words are in [agents/coordinators.md](../agents/coordinators.md).

One test decides what comes next: **does it unblock someone who builds on top of the image?** Work that only makes a brick better waits, unless it loses data or breaks a boot.

## The bricks

| # | Brick | State | Tasks and decisions |
| --- | --- | --- | --- |
| 1 | A signed-in user's graphical session ([34](34-session.md)) | In place. | T208, T237, T234 |
| 2 | Our OS in a VM on an Apple Silicon Mac, with a screen ([mac-vm](../os/docs/mac-vm.md)) | In place. | T209 |
| 2b | A dev image, reachable over SSH from its first start ([dev-image](../os/docs/dev-image.md)) | In place. | T216 |
| 3 | A quick loop for a desktop build, then the desktop as an image element | The desktop is in the test and dev images and moves by pin; the loop is not written up. | T210, T074, T244 |
| 4 | Hardware variants ([guide](../os/docs/hardware-variant.md)) | In place; the Mac variant is built and published from `main`. | T211, T243, T260, T261, T305, D176, D177 |
| 5 | How another team adds a service ([guide](../os/docs/service.md)) | In place; the account service still has its own caller check. | T213, T309, T198, D183 |
| 6 | Delivery: from a published image to an installed, updating machine | The dev image, updates and going back are in place; the installer for people is in work. | T214, T262, T265, T1558, T1759, D185, D189 |
| 7 | Containers: rootless Podman, tested in every build ([37](37-containers.md)) | In place; dev environments come next. | T215, D400, D409 |
| 8 | What the desktop's renderer needs from the Nvidia driver | Waits until the desktop needs it. | T129 |
| 9 | App delivery: one shared framework, small Flatpaks, a signed source of ours ([app-delivery](../os/docs/app-delivery.md)) | Built and tested; a first publication waits for the owner. | T245, D402, D406 |
| 10 | Agents use any app through one system interface ([38](38-agents-use-apps.md)) | Proposal with a trial; the owner's rules are decided. | T1613, T1928, T3026, T747, T1927, D437 |

## Next, in order

Brought up to 2027-01-02. What each image holds is in its task's list.

**First: an M1 laptop with Rouge as the machine on which Rouge is developed** (owner, 2026-12-29, through the lead coordinator). It needs the desktop, the browser, Files, Software, Terminal and development environments, on aarch64 with memory pages of 16 KiB. What is not on that way waits behind it.

| # | What | What it unblocks or repairs |
| --- | --- | --- |
| 1 | The forty-seventh image on the M1 laptop, in one step from the forty-second, once its build and the checks in a virtual Mac are green and the owner has freed the laptop; then the forty-eighth, with the desktop's 98th build | The laptop as the daily machine: documents open from Files (T2992), a terminal that says why it ends (T3082), Flatport's source with its own name (T3073), and a dev environment that is rebuilt with its home and Homebrew kept (T3153). |
| 2 | Real editors in an environment on aarch64 (T2358): Visual Studio Code is through on x86_64 | Daily work on the laptop. |
| 3 | Paid apps and purchases inside apps: the technical proposal is written ([46](46-paid-apps.md)), six questions are with the owner (T3078) | Developers can plan for it; nothing is built before the answers. |
| 4 | A network of its own for each dev environment (T3199, D584), in work; then the default environment with Homebrew and containers in it (T3200). The images are ours since T3103 | Daily work in an environment that does not reach the computer's own programs. |
| 5 | What an app's first start asks: apps that need commands on the computer (T3202, D585), and a named folder that is made after a yes (T2882, D586), both in work | The App Store can say which apps need Developer Mode, and an app gets only the folder it names. |
| 6 | Swap files of our own: the service, then the measurement on the M1 (T2785) | A laptop with 8 GB keeps many more apps open. |
| 7 | The next signing keys and the new names, after the owner's command (T2576, T2577) | The change of keys is tried before a first release. |
| 8 | Hibernation of our own (T2713), after the swap files | A laptop that loses nothing in a week in a bag. |

Behind it, in this order:

| What | What it unblocks or repairs |
| --- | --- |
| One sitting at the test PC | What only real hardware shows: a stick pulled out, sound levels, a graphics card, X11 apps, Steam (T2701). |
| 32-bit programs (D568): Steam on the test PC (T2701) | Games. |
| When ready, in an image of their own | The screen reader in setup, in the installer and remembered (T2711, T2712), an empty battery (T2671), what a network lacks (T2345, T2329), changing between two people (T1940). |
| Agents and the apps' own tools, brick 10: an app in Flatpak's format declares its MCP server, and one broker of the system offers all of them (T3026), designed together with the service that offers an app's actions (T1928) | The owner needs it "sooner rather than later" (2027-01-01). The design first; nothing is built before it is read and the owner has answered its choices. |
| Folders on a server (T104) | Files on a NAS. Waits for one answer of the owner. |

## Before the first release

What has to have happened once, for real, before anybody outside installs the system. The coordinator ticks a line with the run or the task that shows it.

- [x] The development image has moved to its new keys, and the old ones are gone (T2294, 2026-12-29, on the test PC; the Mac follows).
- [ ] **A change of the signing keys, from the first generation to the second, on the test PC** (T2576; owner, 2026-12-29: "Add to pre-release tasks: do a key rotation test."). It updates and starts under Secure Boot with its accounts and data, and what the old key signed is refused.
  - After T2294, and not in the same days as another change to how the computer starts.
  - The owner has one step: the root that issues new keys is in their password manager only.
- [ ] What the drill taught is in the instructions for the release keys, before those are made (D440).

## In work or open, by area

Beside the bricks. Each line is one state.

**Accounts and storage**

- Hardening before a first release, and a full disk: in work (T178, T2479, T2494, T2508, D155).
- The switch for changes of one's own app data: in work (T1607).
- A person's language and keyboard in their session: on `main`; the sign-in screen's own keyboard is left (T1776, T1774).
- Trash kept from sandboxed apps: the first half is on `main` (T783, D415).
- Deleting an app's folder removes the app: queued (T770).
- A person's parts out of the test session: on `main`; the check on an image for people is left (T1994).
- The front end over systemd-homed: removed (T1503).
- Changing between two signed-in people: in work (T1940, T2307).
- Sign-out, restart and shut-down in one call: the administrator's password is left (T878, D422).
- Changing one's own password in Settings on an installed image: in work (T2447).
- Settings reads a live system setting: in work (T498).

**Apps: permissions and sandbox**

- The first-start question and its service: on in the development image (T1733, T1734, T2422, T2441).
- Camera: queued after that question (T1545, D439).
- Microphone: in the twenty-fourth (T2299). Recording what plays: later (T2320).
- A web link: in work, before the others (T2055, D255). Location and showing the screen: after the above (T2056, T2057).
- Each person's apps on a network of their own: on `main` (T2333 and T2334 follow).
- Only the desktop reaches an app's menu: seen on an image (T2367, T741).
- Sockets in a person's runtime folder: a short list (T2403).
- A sandboxed app is known to the compositor as what it is: in work (T699).
- Two account files that sandboxed apps may read: on `main` (T1188).
- Nothing but the system's programs runs outside a sandbox: the rule only writes down so far (T276, D413, D438).
- Menus and status icons of store apps, and "show in folder": the desktop's and the apps' (T2300, T2301, T2302).

**Apps: store and sources**

- The store as a sandboxed app: on `main` (T516). The apps' read-only installation: an update between two versions is left (T515).
- Our apps' updates between releases: after that, and after a source of ours (T2312).
- A download checked again when it is taken over: queued (T1241).
- The framework's package says which steps it serves: on `main`; its last rule comes with installing (T1183, T516).
- Flathub's key: our copy before June 2027, and a changed key for old accounts (T1172, T2343).
- Files' list of apps: the apps side (T771).

**Desktop support in the base**

- The portal's file dialogs, and our patch before sandboxed apps use them: in work (T1701).
- X11 apps, a server each: on `main` (T919).
- Default apps: the base's part is on `main`, readings left (T576).
- Media players' names: on `main`, a look at real apps left (T680).
- A call for pictures, and the picture helper: in work (T681, T701, T1942); progressive photos wait (T907).
- Sessions of apps without a window: queued (T518).
- Task Manager: in the development image (T853).
- The word before the locked screen, the sign-in screen: in work (T1276, T2218, T2219, T2326, T2432, T2455).
- Restoring apps and windows: the desktop's (T426, T1806).
- What an app's own programs read of the menus: queued (T2454).
- Desktop pieces that the image carries: menus, dock, launcher and keys (T780, T972, T1796, T1897, T2200, T2201, T2223, T2224, T2252).
- Screens, the early picture, frames and shares: the desktop's, with the base's help (T985, T1631, T2231, T2381).
- The web engine as a package of its own, and its updates: in work (T1662, T1674, T2054, T2378).

**Devices, sound and video**

- What the menu bar's status items need: network, Bluetooth, power (T197, T751, T2329, D453, D461).
- External disks: in work (T2031, T2034, T2036, T2305, T2321, T2323, T2332).
- Sound: in work (T1810, T2477); an app that talks to the sound server directly waits (T1827).
- Video decoded in hardware by every app: in work (T1737, T2071, T2078).
- Typing Chinese and Korean: in the development image; zhuyin and Traditional Chinese left (T2308, T1922).
- Graphics compute in installed apps: queued (T2502).

**Setup, installer and start-up**

- The base's languages for the first release: on `main`, text before the desktop left (T172).
- The setup of a new computer: the base's half is on `main`; it starts by itself (T863, T1757, T497).
- The installer's screens: in work (T2445, T2512).
- The screen when nothing starts: on `main`, the domain is open (T1540, Q79).
- Withdrawn signing keys, and the machine area for a system we signed: (T1937, T2362).
- The list shows a Windows on another disk: queued (T2493).

**Sleep, memory and speed**

- Pausing apps when memory runs out: the desktop's half is on `main`, ours is in work (T1622, T1308, T1542, T1485, T2487).
- Sleep rules: on `main`, a trial on real hardware left (T090).
- A closed lid with a monitor: a question for the owner (T1569). An address lost after sleeps: waits (T1547).
- Swap and hibernation of our own: trials in virtual machines hold (T2785, T2713, D571).
- 120 frames a second: the base's part is done on `main`; the rest is the desktop's and the Mac's (T1565, T1566).
- What wakes an idle computer: in work (T2279).

**The Mac's part** (its own coordinator; the base reads and merges)

- Variant, installation, publishing: in work (T305, T1874, T1877, T474).
- Sound protection, brightness, video decoder, x86 apps: (T316, T595, T600, T601, T603, T604, T2274).

**Services, networks and dev environments**

- Dev environments: the switch first, then environments, links and editors (T2352, T2353, T2354, T2356, T2357, T2358, T2359).
- Copy and paste in a terminal of an environment: on `main` (T1031).
- Network shares: in work, nothing on `main` (T104).
- VPN apps: after the kernel's options (T1114).
- Bus limits, and the caller check: queued (T2443, T2503).
- 32-bit programs: our own translator goes on (D568). Next: two outside reviews (T2700), then free programs and Steam on the test PC (T2701).

**Build, test and routine**

- Cache entries from their own inputs, and `main` taking what a branch built: (T321, T2107).
- A newer freedesktop-sdk release: lands alone when there is one (T1693).
- Tests, tools and workflows tidied: (T1389, T1499, T1501, T2528, T2529).
- Checks of the installed Files and Settings, and a comparison on arm64: in work (T1704, T1709, T1312).
- A word on the screen for a slow start: in work (T2452).
- Stress testing by agents: queued (T072).
- Once a day, Hacker News (T2103). Once a week, performance and organization reviews.

## Parked, and why

- **File index** (T144): built on its branch. The owner said such things can wait, and it will probably live in the desktop layer.
- **A "who holds this?" service** (T113): more than the principle needs (D88). It is a library of the desktop's helper now.
- **Wide gamut** (T529), **sound tuned per model** (D192), **Thunderbolt docks** (T2328), **accessories** (T1911): goals, with no brick that depends on them.
- **Quota design for storage** (T618): tests in the background, later.
- **Organizations and families** (T2338, T2339): designs after a first release (D458, D460). An age group for accounts comes before it (T2340).
- **Models on the computer** (T2096): read; the draft waits for the owner.
- **A computer without a security chip** (D188): the seam is on `main`; the variant is not built.
- **A hardware check and crashes that explain themselves** (T752): after the bricks.
- **Desktop for an agent of its own** (T1927) waits for brick 10.

## How this plan is kept

- The coordinator changes this file when a brick lands or the order changes, in the same change as the board.
- A new piece of OS work is placed here before it starts. If it is no brick and loses no data, it goes by area or is parked.
- **A state is one line. What happened goes into the task.**
