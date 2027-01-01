# rouge-network: the computer's networks

What the desktop, Settings and the setup of a new computer speak to about networks (task T898). They never speak to NetworkManager, which joins the networks underneath: only this service does ([D411](../../../decisions/D411-networkmanager-now-our-own-later.md); [os/files/network](../../files/network) closes it to everybody else).

- `/run/rouge/network/state.json` says how things are. Everyone may read it.
- `/run/rouge-network/socket` takes the calls, one a connection: look for networks near by, join, leave, turn Wi-Fi on and off, list the saved networks, change or forget one, and ask whether a network wants a sign-in page and the internet is there.
- [com.rougeos.Network.varlink](com.rougeos.Network.varlink) is the truth for names, limits and ends. [examples.jsonl](examples.jsonl) has one line for every one of them; the tests of this service and of the desktop read the same file.

**Not written yet:** a way for somebody who is no administrator to have one agree to `Forget` (T878). While no server of ours is named in the image (T2329), `internet` says `sign_in` or `unknown` on a network, and never more. A company's network that root has saved is joined by NetworkManager itself and shown; `JoinSaved` says `unsupported` for it.

## How it is made

| File | What |
| --- | --- |
| `src/messages.rs` | The interface's words as types. A call is read straight into them. |
| `src/screen.rs` | Who may call. |
| `src/file.rs` | The file, replaced whole, and the count of changes. |
| `src/hub.rs` | Where the threads that serve callers and the one that joins networks meet. |
| `src/network.rs` | That one thread: what is under way, what the file says, when to look around. |
| `src/people.rs` | What is kept of each account: whether it has Wi-Fi off, and which networks it saved. |
| `src/online.rs` | The question to [rouge-online](../online/README.md), and what it may answer. |
| `src/cable.rs` | Where the computer's cables are networkd's: which card has which place, and when an address is asked for again ([specs/42-networks.md](../../../specs/42-networks.md)). |
| `src/networkd.rs` | What networkd says of the links, and the asking of [rouge-cable-write](../cable-write/README.md). |
| `src/manager.rs` | NetworkManager's calls, messages and numbers, and nothing of ours. What replaces it one day replaces this file. |

1. The caller is checked, before anything it sent is read and once more after it.
2. The call becomes an order to the one thread, which takes one at a time. It looks at how things are, asks once more whether that caller may, and refuses what cannot be done before it ends anything. The file is written before the call is answered.
3. A caller that leaves takes its order along if that has not begun. After that it takes nothing back: a join goes on, and the file says how it ends.
4. Nothing looks for networks by itself for a list: only while somebody has one open (`Look`).

The addresses of the joined network are those that NetworkManager lists for its Wi-Fi port, without those that work on the link alone. It lists deprecated IPv6 addresses and ones still being checked for a double as well, so those are said too. A change of them is written at most once a second.

At every message of NetworkManager's the whole state is read again, so nothing rests on having heard each of them, or on their order. A success is said only by a state that was read after it.

A join:

1. A network that is not near by is looked for: first with a look at everything, then by its name, as one needs that hides it. Each takes about 3 s, and 10 s while the computer is on a network, which it stays on until the other one is found.
2. It is tried in memory, and saved once it is joined. A join that fails leaves nothing behind.
3. A new password for a saved network is tried in a second profile beside the saved one, under the same identifier. Once joined, it takes the saved one's place. Each new password is counted in the profile (`rouge.turn`, in the part that NetworkManager keeps for others): should both ever be saved, the one that is joined is used and stays, or else the one with the higher count.
4. The reason of a join that ended is NetworkManager's, as it was heard with virtual radios (`os/tests/network-answers-guest.py`).
5. A join that is under way when the computer goes to sleep ends as `interrupted`, and the service takes it back: NetworkManager (1.58.1) may hear of the sleep just as the join begins, and then goes on with it. Only a saved network that is joined by itself is left to NetworkManager, since ending it would keep it from doing that. One that was joined before the sleep was heard of stays joined.

After `Leave`, NetworkManager stays away from that network, also once Wi-Fi was turned off and on. The service then joins it again, once, when it is near and the computer is on no other.

Whether a network wants a sign-in page, and whether the internet is there (T751), is asked of another program, `rouge-online`: this service has no network, and what strangers send is not read beside passwords.

- It asks only when somebody calls `CheckInternet`, at most once in 3 s, and one at a time. Whoever calls meanwhile hears the same answer. No other call waits for it.
- What was found holds for the networks that the computer was on at the start and at the end of the check. With another network, or a cable more or less, it is forgotten for good, and the file has no `internet_checked`. So it is when the computer goes to sleep and when it wakes, which the login service says.
- The reply is the word that the file has when the reply goes out.
- With `sign_in` the file may name an address to open (`sign_in_open`): the server of ours that the network caught the question to. Without it, that is `http://192.0.2.1/`.

The saved networks and their passwords are in NetworkManager's folder in the machine area. A profile in memory that no join of this process made is of one before it: joined, it is saved; else it is taken away. So is one that could not be saved, once the computer is off that network. One of a join that was given up is never saved, also when it is joined all the same.

## What the cables cost at rest

Only where the cables are networkd's. While a card has a carrier, one wake-up every 15 s: 240 an hour. At each, the cards are looked at, since networkd says nothing when an address takes the place of one of the same kind (on the bus 4 messages with one card, 960 an hour, and 2 more for each further card). While a card has an IPv4 address too, [rouge-online](../online/README.md#whether-a-router-answers) is asked about the routers every 30 s: 120 programs started an hour, each about 30 ms of processor time with what systemd does for it (measured in a container on aarch64), so some 4 s an hour. With no carrier on any card, no wake-up: everything that can change is told. The links of containers are not asked about; what they say still wakes the service when they come and go.

## Whose the switch and the networks are

A network is saved for the whole computer: everybody at the screen may join it, and change whether it is joined by itself ([D462](../../../decisions/D462-who-forgets-a-network-and-whose-wifi-switch.md)). Two things belong to a person.

- **The switch.** Whoever comes to the screen finds Wi-Fi as they left it, and on if they never chose. Root and the setup of a new computer have no choice of their own.
- **Who saved a network first**, and nobody else but an administrator may forget it ([D465](../../../decisions/D465-who-saved-a-network-may-forget-it.md)). Joining it, a new password and a change do not alter that. A reply says `me`, `another` or `unknown`, and never who.

Both are in one file, `people.json` in the service's folder of the machine area. An account in it is its number and the UUID of its encrypted folder.

- **When nothing changes.** Nobody is at the screen, the same person comes back, or their account cannot be told: Wi-Fi stays as it is. An account that cannot be told is asked for again every 10 s, and what its person has chosen meanwhile is kept then.
- **When the service starts**, with the computer or in the middle of a session, Wi-Fi is set as the person at the screen left it. What root has set since does not count then.
- **An account that is gone** stays in the file until the service starts anew, another person comes to the screen, or somebody asks for the list. Then its networks are `unknown`. Where its number was given again, they read `another` until the new person first comes to the screen, and never `me`.
- **The order.** Who saves a network is written before the network is tried. A cut in between leaves a note about a network that is not there, and never a network that is nobody's. The note of one that is gone, forgotten ones too, goes when the next new network is tried.
- **A file that cannot be written**, on a full disk for example: a choice holds until the service ends, and is written at the next chance. `SetWifi` is done all the same, since Wi-Fi is as it was asked, and the log says so once.
- **A file that cannot be read** counts as empty, and the log says so: everybody has Wi-Fi on, and each network is `unknown`.
- **The computer's start.** NetworkManager reads the switch from a file of its own, which is in the machine area too ([os/files/network](../../files/network)): Wi-Fi that was left off is off from the first moment. Where that file is broken or missing, NetworkManager starts with Wi-Fi on, until the person who has it off comes to the screen.

**The hardware address.** Each network sees another one, which is made up when the network is saved and stays the same. It is in the network's profile. One that has none, saved before this or by root's own tools, is given one at once, and sees it from the next join on; until then NetworkManager makes up another one for each join. One that does not keep it is given one three times, and then not again until somebody has changed it or the service starts. So none sees the card's own, unless root wrote `permanent` there. A cable does.

## Threat list

- **Who can reach the socket.** Every local process (mode 0666). A Flatpak app does not see it by default.
- **What it can do that its caller cannot.** Join and leave networks, save them, and turn Wi-Fi off, for the whole computer. It has no capability and no network of its own.
- **Who gets what.** Every call: a program of the person at the screen or of the setup of a new computer while that is at the screen, outside a sandbox; and root. Everyone else: `not_allowed`, someone signed in behind another person or from afar and the sign-in screen included. The desktop cannot be told from that person's other unsandboxed programs ([D183](../../../decisions/D183-an-apps-name-only-restricts.md)).
- **Who may forget a network.** Whoever saved it first, and an administrator, which is asked of the account service at each call. When it does not answer within 2 s: `not_administrator`. No password is asked, so an administrator's other programs outside a sandbox can forget networks too.
- **What it keeps of people.** Account numbers, folders' UUIDs and networks' identifiers, in a folder that it alone can enter. No name of a person or a network.
- **Who can read the file.** Every program outside a sandbox: the name of the network that the computer is on, never the networks near by, which say where the computer is. Those go only to whoever has a list open. The joined Wi-Fi network has the port's addresses there too (T2764), which help to say where the computer is: they are never logged. A Flatpak app does not see the file: of the run folder it can be given only the few names that the [permission ceiling](../../docs/flatpak-ceiling.md) lists. A grant of `host` or `host-root` would reach it, as it reaches every file, and an app with the network can ask the kernel for the addresses itself.
- **What it reads that others control.**
  - From a caller, one message of at most 4096 bytes within 10 s, into its type. A name of 1 to 32 bytes, a password of 1 to 64, an identifier of letters and digits.
  - From the air, the names of networks: any 32 bytes. Shown without control characters, unseen ones and those that turn the direction of writing. They are never logged and never become a file's name.
  - From `rouge-online`, one of four words, and with `sign_in` an address in numbers, of which the web address is made here. Anything else is no answer.
  - From the system bus, messages that say they are NetworkManager's. Any program may send one, and the bus library does not check a sender that is known by name: only those of the connection that has the name now are heard. The same holds for the login service's word that the computer sleeps, the one message of its that is listened to.
- **What NetworkManager lets it do.** The calls and messages listed by name in [rouge-network.conf](../../files/network/rouge-network.conf), and four of its rights in [60-rouge-network.rules](../../files/network/60-rouge-network.rules). The call that gives a kept password back is not among them.
- **Passwords.** One comes in with a call and goes to NetworkManager. All memory of the service is overwritten when it is given back, the bus library's too, so no copy outlives the join. No reply, no file of the service's and no line of its log ever holds one, there is no core file and no swap, and no call gives a kept one back.
- **When it cannot tell.** Who is at the screen is not known: `not_allowed`. How things are is not known: no file. How a join ended is not known: `NotKnown`, never a success.
- **Limits.** Eight connections per user ID and 32 in all, root apart: 42 threads, made at the start, and up to 16 more for the questions about administrators (`TasksMax=60`). Four open lists per account. An order waits only as long as the thread of its caller does, so one account has eight at the most. `MemoryMax=64M`.
  - Another account's call is answered before it is read, so a silent connection holds its place for that moment only.
  - The programs of the person at the screen can fill their eight and end each other's joins; they could end the desktop too.

## Tests

`src/tests.rs` runs the calls against a list and a joining thread of its own, and holds every line of `examples.jsonl` to the code. `src/network/tests.rs` runs the joining thread against a NetworkManager of its own. On the TEST image: NW4 to NW10, NW13, NW14, NW16 to NW18 and NW26 of `os/tests/integrity.py` (`os/tests/network-service-guest.py`), with virtual radios (`os/tests/network-radios.py`).
