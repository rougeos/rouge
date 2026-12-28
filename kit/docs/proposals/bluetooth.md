# Bluetooth in the menu bar, with pairing (T2224)

**State: a proposal, nothing built.** The way to the service is agreed with the base's coordinator (2026-12-27): the service is the base's, the menu, the window and the dialogs are the desktop's. Names of files and calls below may change with the base's interface file. **(assumed)** marks what was neither read nor tried.

Settled already: a menu in the bar and a Control Center tile that opens the same menu ([D210](../../../decisions/D210-status-items-classic-plus-a-control-center.md)); every paired device is the computer's, shared by everyone ([D35](../../../decisions/D035-share-wifi-bluetooth.md)); pairings survive a restart (T896). The look waits for the owner's answer on the Wi-Fi menu (T1897): this page names rows and states only.

## 1. What a person does

**The menu** (no item on a computer with no adapter; none while the state is not known):

- "Bluetooth" with a switch. Off by a hardware switch: the switch cannot be moved, and a line says why.
- "Devices": each paired device with its kind's icon, its name, a second line ("Connected", "Connecting…", "Couldn't connect" or nothing) and its battery where the device says it. A press connects or disconnects.
- "Add Device…", which opens the window below. It stands where [status-items.md](../../design/status-items.md) 4.4 has "Bluetooth Settings…".

**Where pairing happens: a small window of the desktop's**, drawn by its one program ([D236](../../../decisions/D236-the-desktops-parts-are-one-program.md)). There is one of it, Escape closes it, and the lock takes it away. It holds "My Devices" (each with "Forget…") and "Nearby". It searches from the moment it opens, for two minutes at most, then offers "Search Again"; the search and any pairing end with the window.

- The image has no Settings app, so until there is one this window is all of it. Settings later shows the same content.
- A network's password goes into a popover (T1897), which fits something typed in one go. Pairing takes up to minutes while the person handles another object and may type on it, and a popover leaves at any press elsewhere.

**Nearby** shows devices that give a name, and keyboards and mice also without one (by their kind). The computer itself is never made visible to others: nothing here needs it.

**Forget** asks first, for every device alike: "Forget “Name”? It will be forgotten for everyone who uses this computer." BlueZ does not say who paired a device, so the row cannot either; each row of My Devices can be forgotten by whoever may use the menu (question 2).

**The last keyboard or pointer.** Switching Bluetooth off, disconnecting or forgetting asks first when the computer would be left with no keyboard, or no pointer: "Turn Bluetooth off? Your keyboard will stop working." Cancel is the default. The service says which device is the last one **(assumed feasible: it can see the other input devices)**.

**A new computer whose only keyboard and mouse are Bluetooth.** Before any account exists, nothing can be pressed. So the setup screens search by themselves when they find no keyboard or no pointer, and say "Put your keyboard and mouse in pairing mode". A keyboard is paired first: typing the number shown is the person's yes. A mouse is then accepted with that keyboard; only with no keyboard of any kind is the first mouse found taken without a press. That exception is the setup's alone: the service grants it to the setup while the computer has no account, and never to a desktop. A cable keyboard always works. This is the setup's page, built by Apps.

**After setup**, a paired keyboard reconnects by itself, at the sign-in screen and the lock too. Nothing is paired there. A keyboard that lost its pairing needs a cable keyboard to get in **(assumed)**. Waking from sleep is T1585.

**Off and on over a restart.** As shipped, BlueZ switches the adapter on at every start (`AutoEnable`, on by default, `src/main.conf` line 417). Bluetooth should take the answer that the owner gives for Wi-Fi (T898, rule b). If "off" is kept, the service still switches it on when there is no other keyboard, and its state says that this is the reason, so that the menu can say why Bluetooth is on.

### What others do

| Moment | Mac | Windows | GNOME |
| --- | --- | --- | --- |
| Where one pairs | Bluetooth settings; also the menu in Control Center [1] | Settings, "Add device"; also from the tile [3] | The Bluetooth panel [5] |
| How long it searches | not said in [1] | not said in [3] | while the panel is open and the switch on [5] |
| What is listed | not said | common kinds by default; "Advanced" shows all [4] | not said |
| A number | "click Accept (or enter a series of numbers, then press Enter)" [1] | follow the prompts [3] | confirm it within about 20 s, or start over [5] |
| It fails | not said in [1] | remove the device and add it again [6] | not said in [5] |
| Only input is Bluetooth | a desktop Mac cannot switch Bluetooth off [2] | not found | not found |

[1] [Apple: connect a Bluetooth device](https://support.apple.com/en-euro/guide/mac-help/blth1004/mac) · [2] [Apple: turn Bluetooth on or off](https://support.apple.com/en-us/guide/mac-help/blth1008/15.0/mac/15.0) · [3] [Microsoft: pair a device](https://support.microsoft.com/en-us/windows/hardware/bluetooth/pair-a-bluetooth-device-in-windows) · [4] [Microsoft: fix Bluetooth problems](https://support.microsoft.com/en-us/windows/hardware/bluetooth/fix-bluetooth-problems-in-windows) (seen in a search's summary only) · [5] [GNOME help](https://sources.debian.org/data/main/g/gnome-user-docs/48.2-1/gnome-help/C/bluetooth-connect-device.page) · [6] [Microsoft: troubleshoot](https://support.microsoft.com/en-us/windows/troubleshoot-bluetooth-not-connecting-in-windows-b91d81ec-5b3c-4bcd-be58-d09a91bb163e)

What the classic Mac settles (D63): a menu in the bar, and pairing in a window of its own, a setup assistant **(assumed)**.

## 2. The way to the service

The image has BlueZ 5.88 (freedesktop-sdk, `elements/include/bluez.yml`). Its own bus file, `src/bluetooth.conf`, lines 26 to 28, says for the default context: `<allow send_destination="org.bluez"/>`.

| | (a) Our helper speaks to BlueZ as the person | (b) A service of the base's between them |
| --- | --- | --- |
| Needs | A family in `kit-system`; an agent in it | A small service, its bus file, an interface file |
| Who answers pairing | The default agent: one of those registered with BlueZ | The service, registered from the computer's start |
| Can it be made ours, and only one | No: our helper cannot be told from the person's other programs ([D183](../../../decisions/D183-an-apps-name-only-restricts.md)) | Yes: a bus rule can name its user |
| Who may call | What BlueZ's rule allows | The person at the screen (their desktop and their other programs alike) and the setup of a new computer. Not someone signed in behind another, from afar, or nobody: as for networks |
| An app in its sandbox | Nothing: no system bus, and Bluetooth is not allowed (spec 03) | Nothing |

**Pick: (b)**, in the shape of [`rouge-network`](../../../os/services/network/README.md). The bus file names what the sound server needs (T2246, the base's, first and by itself).

With (b):

- **The bluetoothd service restarts:** connections drop; our service registers its agent again and reads everything anew. A pairing under way ends as failed.
- **Our service restarts:** connections stay. A search or a pairing ends.
- **Sleep:** search and pairing end first. BlueZ reconnects audio devices after a resume (`main.conf`, `ResumeDelay`).
- **Another person comes to the screen:** search and pairing end at once. Devices stay connected; the sound server gives Bluetooth audio to the active session only [7].
- **The person signs out or the screen locks:** the desktop closes its connection, which the service takes as cancel.

**What the desktop needs of the service** (for the interface file):

- State: adapter present; on (and whether only because there is no other keyboard), off, or off by a switch; each paired device with an identifier (never its address), name, kind, connected or connecting, battery or none, and whether it is the last keyboard or pointer. Names go to the callers that the service allows, over their connection. Its state file, which every program can read, has three things: whether there is an adapter, whether it is on, and a number that goes up with each change.
- Calls: watch the state; switch on and off; connect, disconnect, forget.
- **Add**, one long call on a connection that stays open: it searches, lists what is near, takes "pair this one", sends each question and gets its answer. Closing the connection cancels everything. One in the whole computer at a time; a second caller is told it is busy.
- Ends, apart from each other: paired; refused by the person; refused by the device; out of reach; timed out; not known.
- After a person's pairing the service marks the device trusted, so that it reconnects without asking.

## 3. Pairing

The service holds the one agent (`org.bluez.Agent1`, capability "KeyboardDisplay"). It starts a pairing only on a person's "Add", and answers only for the device that person chose. **A request nobody asked for is refused**, with nothing shown and nothing queued; so is one that arrives while locked, since no "Add" is open then. The adapter takes incoming pairings only while "Add" is open. A device already paired is allowed to reconnect its services without a question.

The dialog is drawn inside the window, by the desktop's own program. Numbers are six digits, with leading zeros.

| What BlueZ asks | Words | Buttons | The yes |
| --- | --- | --- | --- |
| `RequestConfirmation`: compare | "Pair “Name”?" "Check that “Name” shows the same number." 042 117 | Cancel, Pair | a press on Pair |
| `DisplayPasskey`, `DisplayPinCode`: type on the device | "Type this number on “Name”, then press Return." with the digits typed so far | Cancel | the typing |
| `RequestPasskey`: type here | "Type the number that “Name” shows." | Cancel, Pair | the number and a press |
| `RequestPinCode`: an old device | "Type the code for “Name”. Its manual has it." | Cancel, Pair | the code and a press |
| none (most mice, headphones) | no dialog; the row says "Pairing…" | | the press on the row |
| `RequestAuthorization` | none: yes for the device being added, no for any other | | |

BlueZ answers "0000" by itself for old headsets that expect it (`plugins/autopair.c`).

- **A yes is a real press**, as in T1734: no default button, Return does nothing, and a press counts only once the dialog has been in sight for half a second.
- **What this cannot do** (D183): the service cannot tell the desktop from the person's other programs outside a sandbox, so it cannot know that a press happened. The press rule protects the person at the dialog, no more.
- **A device cannot confirm itself.** It is not an input device before it is paired (`ClassicBondedOnly`, on by default, `profiles/input/input.conf`; for low-energy devices **assumed**), and a keyboard's yes is the number typed on it, not a press in our dialog.
- **Failure:** "Couldn't pair with “Name”. Make sure it is in pairing mode and close by, then try again. A device that was paired before may need to be reset." BlueZ by default refuses a silent re-pairing by the device (`JustWorksRepairing = never`); "Forget" and adding again is the way.
- A question not answered in 30 s is cancelled **(assumed to be within what devices wait)**.

## 4. What is stored and said

- BlueZ's files in the machine area are the only store (T896). The service and the desktop keep none; the desktop's database holds the live list in memory only ([desktop-database.md](desktop-database.md)).
- **No name and no address** in a log line, an error text, a crash report, or inspect output of a real machine; never to an app. The check: pair a virtual controller with a marked name, then search the whole journal, BlueZ's lines included.
- A name comes from a stranger. The service cleans it before anyone gets it, as `kit-system` cleans a player's text: control characters and line ends become spaces, the characters that turn the direction of writing go, ends are trimmed, 64 characters at most. Nothing left: the kind's word ("Keyboard", "Mouse", "Headphones", "Device"). In a sentence it is drawn in quotation marks, isolated in its direction.
- `Alias` is the address when a device has no name (BlueZ's device document): use `Name` to know whether there is one, and never show the address.

## 5. Sound

**Settled:** a headset that a person has just connected, or switched on, takes the sound, as on a Mac (D63; that the Mac does so **assumed**). When it goes, the sound returns to the output before it.

**Today, read and not tried** (WirePlumber 0.5.19, PipeWire 1.6.11): a Bluetooth output has priority 1010 and a built-in analog one about 1009, so the headset takes over on a simple laptop; it does not where there is a USB output (about 1109) or once the person has chosen an output. So ours is a rule: the helper makes the headset the chosen output when it appears **(assumed: the session manager then falls back to the one before by itself)**.

- Players that were playing to a headset that goes are paused (`linking.pause-playback`, on by default [8]). Other sound that moves to the speakers is T2222's to look at.
- A recording switches a headset to its call mode, with poorer playback, and back (`bluetooth.autoswitch-to-headset-profile`, on by default [8]).
- **Ours:** connect, disconnect, battery, the rule above. **T2222's:** choosing the output and the microphone.

[7] [WirePlumber: Bluetooth](https://pipewire.pages.freedesktop.org/wireplumber/daemon/configuration/bluetooth.html) · [8] [WirePlumber: settings](https://pipewire.pages.freedesktop.org/wireplumber/daemon/configuration/settings.html)

## 6. The pieces, in order

| # | Who | Piece | Checks |
| --- | --- | --- | --- |
| 1 | os | The bus file (T2246) | Virtual controllers: the sound server's calls pass. Real headset: it plays and records |
| 2 | os, with kit | The interface file and its file of examples | Both sides read the same examples |
| 3 | os | The service | Virtual controllers: each call and end; who is refused (another account, a sandbox, the sign-in screen); unasked pairing refused; restarts; no name in the journal. Both outside readers |
| 4 | kit | A `bluetooth` family in `@rouge-kit/system`, with a stand-in | Unit tests over the examples; faults seen red |
| 5 | kit | Menu and tile, after T1897's look | A canvas entry a state; rows by pointer and keyboard; the last-keyboard question |
| 6 | kit | The window and the dialogs | No default, the half second, Return, Escape, the lock; the search ends |
| 7 | kit | A headset takes the sound | With a made-up output; then a real headset |
| 8 | apps | The setup screens' page for no keyboard or mouse | With the stand-in; then a real keyboard |

**Virtual controllers** (`btvirt`, test image only) show searching, pairing with nothing to do, remembering, connecting and refusing **(refusing assumed)**. Whether they can pair with a number is tried on T2246. **Only real hardware** shows sound, battery, old PINs, a keyboard's typed number, reconnecting after sleep, and a keyboard at the sign-in screen: headphones, a mouse and a keyboard on a real machine.

## 7. Questions for the owner

1. **Pairing now, in a small window from the menu, or only once there is a Settings app?** Lean: the window now; Settings shows the same later.
2. **May a person who is no administrator forget a device that others use too?** Pairings are everybody's (D35). Lean, the base's and ours: yes, with the sentence that says it is forgotten for everyone.
