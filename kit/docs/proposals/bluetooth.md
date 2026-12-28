# Bluetooth in the menu bar, with pairing (T2224)

**State: partly built** (the interface file, our client, the menu and the Control Center tile are on main; not yet tried on an installed system), with the owner's answers of 2026-12-28 (section 7). The service is the base's, the menu is the desktop's, adding and forgetting are Settings'. For names and types [the interface file](../../../os/services/bluetooth/com.rougeos.Bluetooth.varlink) is the truth. **(assumed)** marks what was neither read nor tried.

Settled already: a menu in the bar and a Control Center tile that opens the same menu ([D210](../../../decisions/D210-status-items-classic-plus-a-control-center.md)); every paired device is the computer's, shared by everyone ([D35](../../../decisions/D035-share-wifi-bluetooth.md)); pairings survive a restart (T896). The menu looks as the Wi-Fi menu does (owner, 2026-12-28); this page names rows and states only.

## 1. What a person does

**The menu** (no item on a computer with no adapter; none while the state is not known):

- "Bluetooth" with a switch. Off by a hardware switch: the switch cannot be moved, and a line says why.
- "Devices": each paired device with its kind's icon, its name, a second line ("Connected", "Connecting…", "Couldn't connect" or nothing) and its battery where the device says it. A press connects or disconnects.
- No row adds a device. "Bluetooth Settings…" ([status-items.md](../../design/status-items.md) 4.4) comes when there is a Settings app.

**Pairing happens in Settings only** (the owner), and in the setup of a new computer. The image has no Settings app, so **until it has one, no new device can be added on the desktop**.

Settings' page has "My Devices" (each with "Forget…") and "Nearby". It searches when the person opens "Add", for two minutes at most, then offers "Search Again". Leaving it, or the lock, ends the search and any pairing. The service refuses a sandboxed caller, so Settings has to be let in as it is for networks **(assumed: it runs outside a sandbox)**.

**Nearby** shows devices that give a name, and keyboards and mice also without one (by their kind). The computer itself is never made visible to others: nothing here needs it.

**Forget** is Settings' alone. The computer remembers who paired each device (the owner):

| Who asks | Their own device | Another person's |
| --- | --- | --- |
| An administrator | "Forget “Name”? It will be forgotten for everyone who uses this computer." | the same, after a warning: "Someone else paired it." |
| Anyone else | the same question | needs an administrator's password |

- A device with no recorded owner counts as another person's: one paired before this, or by the setup before any account.
- The record names the account so that a later account with the same number is not taken for it, as `rouge-answers` does. A removed account's devices have no owner.
- Everybody still uses every device (D35): connecting and disconnecting do not change.
- The service decides and checks all of it, the password too **(assumed: through the account service)**. Settings only shows what the service says the caller may do.
- The owner asks the same rule for saved Wi-Fi networks. That is the network service's and Wi-Fi's pages', not this one's.

**The last keyboard or pointer.** Switching Bluetooth off, disconnecting (in the menu) or forgetting (in Settings) asks first when the computer would be left with no keyboard, or no pointer: "Turn Bluetooth off? Your keyboard will stop working." Cancel is the default. The service says which device is the last one **(assumed feasible: it can see the other input devices)**.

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
- For forgetting, new with the owner's rule: whether another person paired the device, whether the caller may forget it as they are or needs an administrator's password, and a way to give that password. The interface file has none of it yet.
- **Add** (Settings and the setup), one long call on a connection that stays open: it searches, lists what is near, takes "pair this one", sends each question and gets its answer. Closing the connection cancels everything. One in the whole computer at a time; a second caller is told it is busy.
- Ends, apart from each other: paired; refused by the person; refused by the device; out of reach; timed out; not known.
- After a person's pairing the service marks the device trusted, so that it reconnects without asking.

## 3. Pairing

The service holds the one agent (`org.bluez.Agent1`, capability "KeyboardDisplay"). It starts a pairing only on a person's "Add", and answers only for the device that person chose. **A request nobody asked for is refused**, with nothing shown and nothing queued; so is one that arrives while locked, since no "Add" is open then. The adapter takes incoming pairings only while "Add" is open. A device already paired is allowed to reconnect its services without a question.

The dialog is drawn by whoever holds the "Add": Settings, or the setup. Numbers are six digits, with leading zeros.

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
- A question not answered in time is cancelled: 30 s, and 55 s for a number typed on the device, anew with each digit (the interface file). A device may give up sooner.

## 4. What is stored and said

- BlueZ's files in the machine area hold the pairings (T896). The service adds one record beside them: which account paired which device. It goes when the device is forgotten, and holds no name and no address in the clear (the form is the base's). The desktop keeps nothing; the desktop's database holds the live list in memory only ([desktop-database.md](desktop-database.md)).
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
| 5 | kit | Menu and tile, as the Wi-Fi menu looks | A canvas entry a state; rows by pointer and keyboard; the last-keyboard question |
| 6 | os | Who paired a device, and who may forget it | Own and another's, administrator or not, a wrong password, no record, a removed account and a new one with its number |
| 7 | apps, with kit's pieces | Settings' Bluetooth page: add, the dialogs, forget | No default, the half second, Return, Escape, the lock; the search ends |
| 8 | kit | A headset takes the sound | With a made-up output; then a real headset |
| 9 | apps | The setup screens' page for no keyboard or mouse | With the stand-in; then a real keyboard |

**Virtual controllers** (`btvirt`, test image only) show searching, pairing with nothing to do, remembering, connecting and refusing **(refusing assumed)**. Whether they can pair with a number is tried on T2246. **Only real hardware** shows sound, battery, old PINs, a keyboard's typed number, reconnecting after sleep, and a keyboard at the sign-in screen: headphones, a mouse and a keyboard on a real machine.

## 7. What the owner answered (2026-12-28)

The questions were where a new device is added, and who may forget a device that others use too.

> "1. Only in settings. 2. We should remember who paired the device. Admins can remove any device (with a warning if it's another user's), while normal users can only remove their devices, or need an admin password to do it anyway. Let's actually do the same thing for wifi networks."
