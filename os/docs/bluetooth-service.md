# The Bluetooth service (`rouge-bluetooth`, T2252)

**State: written; on the TEST image with virtual controllers.** [com.rougeos.Bluetooth.varlink](../services/bluetooth/com.rougeos.Bluetooth.varlink) is the truth for names, limits and ends; [examples.jsonl](../services/bluetooth/examples.jsonl) has a line for each. What the desktop needs of it is in [Kit's page](../../kit/docs/proposals/bluetooth.md). It is shaped as [rouge-network](../services/network/README.md) is.

The service stands between the desktop and BlueZ. It holds the one pairing agent, registered from the computer's start, and keeps one bit of its own, that the person switched Bluetooth off: BlueZ does not remember it, and switches every adapter on as it starts. Pairings are BlueZ's, in the machine area (T896).

**One point is the owner's and is open:** where pairing happens (lean: a small window of the desktop's now, Settings later). The calls are the same wherever the window is.

## Who may call

The kernel says who calls; who is at the screen is the login service's word, asked at each call and again before anything is done.

| Caller | May |
| --- | --- |
| The person at the screen, outside a sandbox (the desktop and their other programs alike, [D183](../../decisions/D183-an-apps-name-only-restricts.md)) | everything; while the screen is locked only `Watch` |
| An administrator | at the screen: as any person there. Elsewhere: nothing, as for them. |
| Root | everything, at any time |
| Before anyone has signed in: the setup of a new computer, while it has no account and is at the screen | `Watch`, `Add`, `Search`, `Pair`, `Answer`, `Cancel`, `SetPower`; keyboards and pointers only |
| Before a sign-in otherwise (the sign-in screen), somebody signed in behind or from afar, a system service | nothing |
| A sandboxed app | nothing, ever |

The state file is for everyone and has no name in it.

## A pairing

`Add` starts a search and lets the adapter take a pairing; `Pair` chooses one device. The agent (capability "KeyboardDisplay") answers for that device only. **A request that nobody asked for is refused**, with nothing shown and nothing queued. A device that is paired already may reconnect its services without a question. After a pairing the service marks the device trusted. The computer is never made visible to others.

| BlueZ asks | The caller sees | Then |
| --- | --- | --- |
| compare a number (`RequestConfirmation`) | `compare`, the number | `Answer` yes or no |
| type a number on the device (`DisplayPasskey`, `DisplayPinCode`) | `type_on_device`, the number, how many are typed | the typing is the yes; `Cancel` gives up |
| type the device's number here (`RequestPasskey`) | `type_number_here` | `Answer` with `code` |
| type an old device's code here (`RequestPinCode`) | `type_code_here` | `Answer` with `code` |
| only a yes (`RequestAuthorization`) | nothing: `Pair` was the yes | the service answers yes for that device, no for any other |

One `Add` runs in the computer at a time. `Pair`, `Answer`, `Cancel` and `Search` are taken only from the process that holds the `Add`. After a pairing that did not succeed, the service keeps the device's row, though BlueZ may drop the device for a moment.

**How long a question stands.** 30 seconds, then it is cancelled (`timed_out`). A number to type on a new keyboard has 55 seconds, anew with each digit the device tells, and 2 minutes at most. That is under what BlueZ 5.88 allows: it waits 60 seconds for an agent to answer (`REQUEST_TIMEOUT`, `src/agent.c`), and puts no limit of its own on showing a number. The kernel can end sooner: over Low Energy it gives a pairing up 30 seconds after its own last message (`SMP_TIMEOUT`), and what is typed does not start that anew.

## Who may forget a device

A device is its pairer's to forget, and an administrator's (D465, the same as for Wi-Fi). `Watch` says `me`, `another` or `unknown`, and never who; `may` has `forget` for those who may.

- **Whose it is** is written before BlueZ is asked to pair, so there is no moment at which a device is paired and not noted. A pairing that fails leaves no note, and a note is dropped when its device is neither paired nor being paired, whether BlueZ still lists it or not. Where the account of the person at the screen cannot be told, `Pair` is `Unavailable failed` and BlueZ is not asked; it is asked for again after 10 seconds. The setup of a new computer pairs without an account.
- **It stays the first one's.** The service lets nobody pair a paired device again: it is not among `found`, and a paired device that asks to pair anew is refused by the agent.
- **An account that is gone** stays in the file until the next start of the service or the next change of person. Then its devices are `unknown`. Where its number was given again, they read `another` until the new person first comes to the screen, and never `me`.
- **A file that cannot be read** counts as empty, and the log says so: each device is `unknown`.
- **What it keeps of people.** Account numbers, folders' UUIDs, and the addresses of adapters and devices, in a folder that it alone can enter. No name of a person or a device.
- **A forgotten and newly paired device** has another `device` in the list, so a call from a page that shows the old pairing is Refused `changed`.

**Not written yet:** a way for somebody who is no administrator to have one agree to `Forget`, with their password: the call then ends done or Refused `declined`. It waits for the second stage of T878.

## In the middle

Each of these cancels the search and the pairing under way (BlueZ's `CancelPairing`, the open question answered as cancelled, the adapter no longer pairable). A pairing that had ended stays.

| What happens | The caller hears |
| --- | --- |
| The caller closes its connection, or dies | nothing: it is gone |
| The screen locks | `Stopped locked` |
| The computer goes to sleep (the login service says so first) | `Stopped sleep`; what had not ended by then is ended after the wake |
| Somebody else comes to the screen, or the person signs out | `Stopped behind` |
| Bluetooth is switched off, or the adapter goes | `Stopped off`, `Stopped no_adapter` |
| BlueZ stops or starts again | `Stopped not_running`; the service registers its agent again and reads everything anew |
| The service starts again | the connection closes: `NotKnown`'s case. Connections of devices stay |

A `Connect` goes on when its caller leaves.

## What the service may do

Its own user, `rouge-bluetooth`, number 861. The unit is rouge-network's ([os/docs/service.md](service.md)): no capability, `NoNewPrivileges`, the file system read-only but for `/run/rouge/bluetooth`, no home folders, no devices, no network and no Bluetooth socket (`PrivateNetwork`, `AF_UNIX` alone), the system call filter, `MemoryDenyWriteExecute`, `MemoryMax=64M` with no swap, no core file, one state folder for that bit (1 MiB at most). With a machine area that does not open it runs all the same, and the bit lasts until the computer starts again. It reads `/sys/class/input` (which keyboards and pointers there are besides, never a device) and `/sys/class/rfkill` (held off by a switch).

It asks of BlueZ, by the bus and nothing else: the list of objects and their signals; registering its agent and making it the default; on an adapter, starting and stopping a search, its filter, removing a device, and setting `Powered` and `Pairable`; on a device, pairing, cancelling, connecting, disconnecting, and setting `Trusted`. BlueZ calls its agent. Its element adds these lines, under its user alone, beside [the bus file of T2246](../files/bluetooth/rouge-bluetooth.conf), whose lines for the sound server stay as they are.

On or off over a restart follows the answer for Wi-Fi (T898), with one exception: with no other keyboard the service switches Bluetooth on and says `on_for_keyboard`. A keyboard or pointer that a program made does not count. At its start the service gives a keyboard on a cable 5 seconds to appear before it decides so.

**Pairable.** BlueZ starts an adapter pairable. The service takes that back once, when it first sees the adapter, after BlueZ or itself starts again and after a sleep; from then on the adapter is pairable during an `Add` alone. What root sets later stays root's.

**Switched off stays off.** BlueZ switches an adapter on again when a switch that held it off is released. Where Bluetooth is switched off the service switches the adapter off again, once for each such change; one that comes on again within 10 seconds is left on. Both are one line in the journal.

**What wakes it.** While a `Watch` or an `Add` is open, it looks at everything every 2 seconds, for what only the kernel knows (another keyboard, a pointer, a switch). With nobody watching it looks only when BlueZ or the login service says something: BlueZ says `Powered` when a switch turns an adapter off or on, so the file stays true. A new `Watch` has a look of its own before its first reply. While BlueZ has not taken the agent, it is asked again every 30 seconds.

## Tests

In the unit tests, against a BlueZ of their own, every line of `examples.jsonl` is held to the code. On the TEST image, with the virtual controllers:

| Test | What | Seen red with |
| --- | --- | --- |
| BS1 | The file and `Watch`: on and off; the list to the person at the screen | |
| BS2 | Switched off stays off over a restart of the service and of bluetoothd, and after another switches the adapter on | the kept bit ignored |
| BS3 | A pairing with a number to compare: nothing before the answer; yes pairs and trusts; after a no the person tries again | |
| BS4 | `Cancel`, and no answer in 30 s: nothing paired, pairable or searching | |
| BS5 | Which questions two virtual controllers can ask (BlueZ alone) | |
| BS6 | A pairing nobody asked for, with no `Add`: it fails and nothing is kept, with the computer as it is and made pairable by root | the agent's refusal taken out |
| BS7 | The caller goes away, the screen locks, another person comes, the computer sleeps, in the middle of a question | |
| BS8 | Somebody signed in behind, a sandboxed app and a system service are refused and change nothing; root may | a sandbox and a system service let through |
| BS9 | The service and BlueZ each killed and started again: a pairing works, with the service's agent | |
| BS10 | No name and no address in the service's log or the file | |
| BS11 | `Connect`, `Disconnect`, `Forget` | |
| BS12 | With nobody watching the service hardly wakes; with a `Watch` open it does | the look by the clock always on |
| BS13 | A device is its pairer's to forget: somebody else is refused unless an administrator; forgotten and paired again, the old name does nothing | who paired it ignored |

Five were seen red, each once: BS2, BS6 and BS12 on a virtual machine on a Mac, BS8 and BS13 on an image run with the fault in the image. The others have not been. Of BS8, only the refusal of the sandboxed app and of the system service was seen red, not that of somebody signed in behind. That the setup of a new computer adds keyboards and pointers only, and that a question about a device other than the one being paired is refused, the unit tests check.

**What two virtual controllers can ask** (tried in run 52208772454, the pairing side with the service's capability, `KeyboardDisplay`; the test is `BS5`):

| Over | Asked and paired |
| --- | --- |
| Low Energy | compare a number, type it on the device, type the device's here, only a yes. No pairs nothing; a question left alone ends by itself after 31 s (`AuthenticationCanceled`), shown or compared |
| Classic without Secure Simple Pairing | an old device's code, typed on both sides |
| Classic with it | only a comparison of 000000: the virtual controller has no other |

**These take real devices:** a number typed on a classic keyboard (which is how many keyboards pair), the digits typed so far (`typed`), a code that the computer shows for an old keyboard, a battery, sound. The last keyboard or pointer is checked in the unit tests.
