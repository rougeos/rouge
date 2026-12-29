# 42. The computer's networks: a manager of our own

**Status: decided are the manager itself ([D411](../decisions/D411-networkmanager-now-our-own-later.md)), what it is made of and its order of building ([D461](../decisions/D461-networkd-for-the-plumbing-our-own-choosing.md)), who may change what ([D462](../decisions/D462-who-forgets-a-network-and-whose-wifi-switch.md)) and how a computer learns that it is online ([D453](../decisions/D453-a-small-server-says-whether-a-computer-is-online.md)). The rest is a design (T1901). What it leans on was tried in a virtual machine. Of the first stage (T2345) networkd's settings for a cable, the service's half and the word that switches them are built. Every computer has the word `present`, so nothing uses them until root sets another.**

A network manager joins the computer to Wi-Fi and cables, keeps the saved networks, and chooses between them. Today that is NetworkManager, behind a small service of ours. This page is about what takes its place. What is in the image today is in [spec 04](04-state-model.md), section 3.3, and in [the service's README](../os/services/network/README.md).

**Who may build from this page.** NetworkManager's licence lets us read its code but not copy it into this repository, so reading and writing are kept apart (D411). This page was written without that code, from public standards, the manuals and sources of the programs we build on, and our own trials. Whoever writes the manager works from this page and does not read that code either.

## 1. What is decided

| Decision | In short | Record |
| --- | --- | --- |
| A manager of our own | NetworkManager now, behind a service of ours; ours takes its place when it is good enough | D411 |
| What it is made of | Our program chooses. systemd-networkd gets addresses and sets routes | D461 |
| The order | The cable, then Wi-Fi as it is today, then phones and hotels, then organizations, then synchronized networks | D461 |
| Saved networks | They belong to the computer, and everybody who uses it is on them | [D35](../decisions/D035-share-wifi-bluetooth.md) |
| Who changes networks | Only the person whose session is on the screen | D462 |
| Forgetting a network | Whoever saved it, and an administrator any; everybody else with an administrator's password. Then it is gone for everybody | [D465](../decisions/D465-who-saved-a-network-may-forget-it.md) |
| Wi-Fi on or off | Remembered for each account; the choice of the person at the screen counts | D462 |
| The computer's hardware address | On Wi-Fi another one for each network, always the same one for the same network. On a cable the card's own | D462 |
| "Am I online?" | A small server of ours is asked when a person joins a network, wakes the computer or opens the menu, every few seconds while a sign-in page is open, and in the setup of a new computer. Otherwise never by the clock, and never from the sign-in screen. The server does not run yet | D453 |
| VPNs | Sandboxed apps. Each carries its own person's session and nobody else's | [D412](../decisions/D412-vpn-apps-in-the-sandbox.md), [D455](../decisions/D455-a-vpn-carries-one-persons-whole-session.md) |

The owner asked for four things that need a manager of our own: networks that follow a person to their other computers, a phone's hotspot that is joined by itself, easier hotel Wi-Fi, and networks that an organization sets up. All four are about choosing. None needs a new way to ask a router for an address.

**Everything from here on is the design. It is a proposal where it says nothing else.**

## 2. What it is made of

### 2.1 The parts

| Program | What it does | Runs as | Change from today |
| --- | --- | --- | --- |
| `rouge-network`, ours | Chooses: which network to join, when to leave it, which link carries the traffic, what is saved, what a person is told | Its own user, with no right over the network and no network of its own | The part that speaks to NetworkManager is replaced. What programs see stays |
| wpa_supplicant (BSD licence), "the Wi-Fi helper" here | The handshake with a Wi-Fi network | Its own user, with two rights (T2201) | None |
| systemd-networkd (LGPL, a program of its own) | Asks for addresses, sets addresses and routes | Its own user, in systemd's own locked-down unit | In the image, switched off today; it is switched on |
| systemd-resolved (LGPL) | Looks up names | As today | None |
| `rouge-online`, ours | Asks the one question whether a network wants a sign-in page or lets the computer out | Its own user, no rights | It must be able to ask through one given link (stage 2) |

The programs that read what strangers send are other people's and have been in use for years. Our program writes small settings files and makes calls.

**One process chooses, not two.** The process that answers programs will then also keep the saved networks, which today is NetworkManager's part. Two processes would keep these apart, for one more part and a channel between them. One is recommended, as it is small, in Rust, and has no rights and no network. The two outside reviews that such a service needs are asked about this first.

### 2.2 How it steers networkd

The image holds networkd's settings files: one for cables, one for Wi-Fi, and a few for links that need settings of their own, such as a fixed address. The additions to these files are in folders that are empty at every start of the computer.

**The cable's additions are written by a small program of their own**, `rouge-cable-write` ([os/services/cable-write/](../os/services/cable-write/README.md)), so that `rouge-network` needs no right that reaches further than asking for a card's place. It runs as a user of its own, not as root. It takes three requests (give a card a place, ask again, free a place), reads the card's name, kind and addresses from networkd itself, and keeps a budget for each card.

networkd offers two commands that matter here:

- **Read the files again.** When a link's file has been written anew, networkd starts asking for an address at once and *keeps* the one it has. This is used for a switch that opens its port late, for the check after a move between two base stations, and to change which link comes first.
- **Begin afresh.** networkd drops everything of a link and starts over. This is used when a move has ended in another range of addresses. Without it the old network's IPv6 router stays beside the new one, and IPv6 stays broken. It costs about a second.

On the cable it is not used, and `rouge-cable-write` cannot ask for it: a router that was replaced by one with another range is met by reading the files again, which keeps the address until another is given (measured on 28 December 2026, in a container).

A router on a cable counts as gone when the kernel has looked for its hardware address in vain for a minute; then the card asks once. `rouge-online` reads the kernel's tables every 30 s and sends nothing of its own ([its README](../os/services/online/README.md#whether-a-router-answers)). This does not see a router that dies while nothing is sent, nor anything on a network with IPv6 alone.

Two limits belong to the first command:

- It throws away an answer that is on its way. So on a cable it is used late and twice, 30 s and 44 s after the cable went in, and not once there is any address: the port is then open and networkd does the rest. Measured on 28 December 2026 in a container, from the cable to the IPv4 address: a quick server, about 1 s with or without it; a server that takes 10 s for each answer, IPv4 alone, 21 s without it, 51 s when asked at 12 and 30 s, 65 s when asked every 4 s; a port that opens after 30 s, IPv4 alone, 31 s when asked at 30 s, 60 s by networkd alone. While IPv4 is being fetched, an address that comes first is not written into the card's file until then, or until 45 s.
- networkd's manual does not promise that the address is kept. It was so in the trial, and a test watches it at every update of systemd.

**Each link gets a route table of its own**, with a rule that whatever carries this link's address uses this link's table. Without it, open connections stall as soon as another link comes first. The rules are written into the same small file once the address is known. Before that rule stands a second one, for what `main` has a route of its own for: a neighbour on any link, or a container, is answered directly and not through this link's router. A VPN's own rules must come before both. The numbers of rules and tables, for this and for a person's VPN, are one list: [os/docs/network-numbers.md](../os/docs/network-numbers.md).

**Two additions in the image**, both from the trial (D461):

- networkd leaves alone every route, rule and gateway that it did not make.
- The companion unit that keeps networkd's data loses its stop command. With it, a networkd that was killed came back after 45 s; without it, after 0.2 s.

On the cable, networkd answers root, `rouge-cable-write` (three calls) and `rouge-network` (reading only); the Wi-Fi helper answers `rouge-network` and root.

**What a network sets on the computer:** an address, a gateway, further routes, and endings of names with the server that answers for them (`UseDomains=yes`). The present manager takes the same, as far as its manual says. In stage 1 it stays so. From stage 2 only the first network adds further routes and name endings, and every other link gets its gateway only; our manager is not switched on by default in any image before that is in and tested ([D472](../decisions/D472-first-network-only-adds-routes-and-name-endings.md)). A VPN's own rules come before all of it.

### 2.3 Saved networks and passwords

- One small file for each network, in `rouge-network`'s own folder of the encrypted machine area ([D110](../decisions/D110-machine-area.md)). The area is open before anybody signs in, so the computer is on its network at the sign-in screen, as today. At most 300 networks.
- A network is saved once it was joined. A new password takes the old one's place only after it has worked.
- A password goes from there to the Wi-Fi helper's memory, for the one network that is being joined. It is never in networkd's files, in a log or in an answer.
- Each account's choice of Wi-Fi on or off is kept beside the networks, and goes when the account is removed.

### 2.4 What does not change for programs

Everything behind `com.rougeos.Network` stays: its calls, its errors, its state file, and that a network is saved only once it is joined. The menu, Settings, the first setup and the updates of apps see no change on the day of the switch.

Three other listeners were looked at:

- **The clock.** systemd's time client hears networkd directly. The step of ours that wakes it today stays only as long as NetworkManager keeps Wi-Fi.
- **`rouge-apps`** reads our state file. No change.
- **The portal that tells sandboxed apps "you are online"** should see no change; a test confirms it.

### 2.5 The border: VPNs, and the network of each person's apps

This manager is about the **computer's** links: cables, Wi-Fi, phones. It knows nothing of persons, except whose choice of Wi-Fi on or off counts. Two other services do, and what they do is not this manager's:

- **The VPN's service** (T1114, D455) makes a tunnel, sends one person's traffic into it, and looks up that person's names through it. The computer's own traffic, such as updates and the time, never goes through a person's VPN.
- **The network of each person's apps** ([D454](../decisions/D454-each-persons-apps-share-a-network-of-their-own.md), T2143) lies between the apps and the computer's network. Its helper goes out by whatever link this manager has put first.

What this manager owes them:

1. It never touches a link, a route or a rule that is not its own, and never offers a tunnel in a list of networks.
2. Rules have an order in the kernel. A VPN's rules come before ours. The two services share one agreed range of numbers, written down in both.
3. When a link's address was made anew, a route that another program had laid through that link's router is gone. The manager says that the link has changed, and the VPN's service puts its own route back.
4. It gives systemd-resolved the name servers of its own links, and no others. Which person's names go elsewhere is decided above it.

Whether a person's traffic and names stay in their VPN, whatever a network announces, is tested with the VPN's service. Those tests run again on this manager before each stage becomes the default.

## 3. How it decides

Ten rules. Each should be easy to explain to a person who asks "why did it do that?" The numbers in rules 4 to 7 and 10 are starting points, and the tests settle them.

1. **It joins only networks that were joined on this computer before, and only when it hears them.** Or ones that came from the person's other computers or their organization, once there is such a thing.
   - A hidden network is called by its name only if it was saved as hidden.
   - An open network, one without a password, is joined by itself only within 14 days of the last time somebody joined it by hand.

2. **Of several, the one that somebody picked last comes first.** After it come those with a password, then open ones, each by when they last worked. A phone's hotspot always comes last. There is no score.

3. **A person's choice holds.** While the computer is on a network that somebody picked, no other is joined.
   - Somebody leaves a network by hand: the computer does not go back to *that one* by itself until somebody joins it, turns Wi-Fi off and on, or starts the computer again. It may go to another saved network.
   - Wi-Fi on or off follows the person at the screen (D462). An account that never touched the switch has it on. With nobody signed in, it is as the last person left it. When somebody else comes to the screen and Wi-Fi goes off and on because of that, a network that was left by hand stays left.

4. **A working network is not left for a better one.** It is left when somebody says so, or when it is gone. Base stations of the *same* network are changed freely, by the Wi-Fi helper. One exception: a phone's hotspot that was joined by itself is left once another saved network has been heard for a minute.

5. **A short gap is not a loss.** The address stays for 10 s after the signal is lost, and nothing is shown. Then the next network is tried.

6. **Each failure makes the pause longer.** 10 s, 30 s, 2 min, 10 min. After that nothing, until something changes: a much better signal, a wake, or a person.

7. **It asks for a password only when it is sure, and once.** For a new network, at the first clear "wrong password". For a saved one, after three in a row at a good signal. A question that was dismissed does not come back by itself.

8. **All links stay up, and the traffic takes the best one.** The order is cable, Wi-Fi, phone. A link without an address or a router carries nothing.
   - A link that is known not to reach the internet goes behind the others. It is never disconnected for that.
   - What is known comes from the check of D453, so from the moments when that check may run: a join, a wake, an opened menu. A line that dies in between is noticed at the next of them.
   - Until the server runs, only a link that was caught by a sign-in page is known to be bad. All others count as equal and keep the order cable, Wi-Fi, phone. The same holds at the sign-in screen, and for a person who has turned the check off.

9. **A new network is treated as public, without a question.** The computer finds printers there, but does not announce itself or share. The network's proxy settings are not followed. The first time somebody shares something, they are asked whether to trust this network. Only a network with a password can be trusted.
   - Each network sees a hardware address made up for it, always the same one (D462). So a hotel recognizes the computer the next evening. Looking around uses random ones.

10. **A wake is a fresh start that tries the last network first.** Everything heard before the sleep is forgotten. If the last network answers within 2 s, only the address is confirmed. Otherwise the computer looks around in full. If the Wi-Fi card does not answer in 5 s, the helper is started again, then the card's driver, once each, and then a person is told.

**What is said when it goes wrong:** always the first thing that failed, in this order: no signal, refused, wrong password, no address, no names, sign-in page, no internet. An address that the computer had to make up, because nobody gave it one, is "no address" and not "joined".

## 4. The four wishes

### 4.1 A phone's hotspot by itself (stage 3)

What is possible depends on the phone.

| Way | For a person | What it needs |
| --- | --- | --- |
| A Wi-Fi hotspot that is on | Joined once by hand and marked as a phone. From then on it is joined when it is heard and nothing else is there | Nothing. Android phones announce that their data costs money; for others there is a switch |
| A USB cable | Plug the phone in. It is a link like a cable, and ranks last | The drivers are in the image. iPhones need a pairing helper that must be added |
| Bluetooth | Pair the phone once. With no other network, the computer connects through it. Slow, but the phone stays in the pocket | Bluetooth, which is in the image. What each kind of phone allows with its screen off must be tried |
| The phone turns its hotspot on when it is asked | Open the laptop on a train, and it is online | An app of ours on the phone. Android has a public call for it, but who may use it is not clear. For iPhones we know of no way |

Stage 3 brings the first three. The fourth is a task of its own, once there is an app for phones.

*An example.* A laptop wakes on a train and hears no saved network. Ten seconds later it joins the phone. The menu shows a phone and "Uses your phone's data", and updates of apps wait. At home, a minute after the Wi-Fi is heard, it moves over.

Mobile modems, built in or on USB, come in the same stage. networkd works with ModemManager, a program that is not in the image and must be added. USB sticks that show themselves as a cable work from stage 1.

### 4.2 Hotel Wi-Fi (first version on `main`, the rest in stage 3)

Today the sign-in page is found by a small question and shown in a window of its own (T751). A manager of our own adds:

- **The network's own announcement of its page,** which networkd reads. There is nothing to guess, and some networks say how much time is left.
- **The order of links.** A hotel's Wi-Fi that wants its page first does not take the traffic from the phone.
- **The same hardware address every evening,** so the hotel recognizes the computer.

### 4.3 Networks of an organization (stage 4)

**By hand (4a), with nothing needed from elsewhere.** A person picks "Acme" and is asked for name and password. Then: "This network is run by login.acme.example, checked by Acme's own authority. Is that right?" The answer is kept. If the network later shows another name, no password is sent and the person is told. A company password that has changed is asked for once, and not tried until the account locks.

**By the organization (4b).** The computer joins whatever network is at hand and signs in to the organization ([spec 40](40-organizations.md)). It gets a signed list of the organization's networks and of what proves the right server. It makes a key in its security chip and asks for a certificate. In the office it joins "Acme" by itself, before anybody signs in. The menu says "Set up by Acme". When the computer leaves the organization, these networks go.

4b waits for the enrolment service, the computer's identity in its chip and the signed rules file of spec 40. That such a computer may contact its organization before a sign-in is decided ([D458](../decisions/D458-organizations-what-comes-first.md)). Cables with a login come here too, by the same helper.

### 4.4 Synchronized networks (stage 5)

*For a person:* you join your sister's Wi-Fi on one laptop. Next month you visit with the other one, and it is online by itself.

- **What goes along:** networks with a password, with name, kind of security, password, and whether they are joined by themselves.
- **What does not:** networks of an organization, open networks, and what is each computer's own: its hardware addresses, and whether a network is trusted.
- Only a password that has worked is sent, and the newest one that worked wins.
- Forgetting is sent too, or a computer that was off would bring the network back.

It needs a store that does not exist yet: an account with a list of its computers, up to 300 small items that change one by one, content that the service cannot read, and marks for deleted items. It belongs in the synchronized keychain ([Q180](open-questions.md)) if that is built.

## 5. The stages

| Stage | What a person gets | Size |
| --- | --- | --- |
| 0. The trial | Nothing. It showed that the design holds (section 8). **Done** | Small |
| **1. The cable** (T2345) | At a switch that opens its port late, online a few seconds after it opens. Two cables, or a dock, used in a sensible order. NetworkManager keeps Wi-Fi | Small: settings files, one part of our service |
| **2. Wi-Fi as today** (T2460) | The same as now, and the ten rules. **After it NetworkManager may go** | The largest |
| **3. Away from home** | Phones, the rest of hotel Wi-Fi, this computer as a hotspot | Medium |
| **4. Organizations** | 4a by hand, 4b by the organization | Medium; 4b waits for others |
| **5. Synchronized networks** | The same networks on all of a person's computers | Small here; waits for the store |

Stage 1 is useful by itself. It also puts networkd to work on every computer and in every test machine, which all use a cable, before Wi-Fi depends on it.

If logins of an organization by hand are added to today's service first, they move into stage 2: nothing may be lost at the switch.

### Two managers in one image, and the way back

- **One word in the machine area says who is in charge:** `present`, `cable` or `own`. It is read at the start of the computer, so exactly one program ever holds a link. If it cannot be read, it counts as `present`. Only root sets it.
- **Who writes `/run/rouge/network-cable`** (the word `cable`, in the running system) is `rouge-network-word`, a program of root's: `rouge-cable-write-ask.socket` and `rouge-online-router.socket` listen only where the file is. When the word comes while the computer runs, that program starts the two sockets and starts the network service again; when it goes, it stops them and starts the service again, which ends its watch on the cables. At a start it does the same once the machine area is open, before either manager and the network service. That is after `sockets.target`, so it starts the two sockets itself.
- With `cable`, NetworkManager is told to leave cables alone. It lets go before networkd starts, and networkd stops before NetworkManager takes them again, so no card has two managers. networkd and its sockets start only while `/run/rouge/network-cable` is there.
- **The way back is owed until it has happened.** Two records in `/run` say so: `taken`, from before anything is taken from NetworkManager until it holds the cards again, and `trial`, the end of a change with a time limit. A run of the program that fails or is killed is run again by systemd, 10 s later, without end; every run does the whole of its change again. The way back acts on the records, so it also works with the machine area closed or full; the word is then written when it can be.
- **`present` ends only when NetworkManager holds each card.** Cards that it does not hold are first cleared of the addresses and rules that networkd left (stopped in order networkd removes them itself; killed it does not, and a NetworkManager that starts anew then shows such a card as "connected (externally)" and renews nothing; seen on the image). A card with a link is then on a connection of NetworkManager's own, or has been asked to connect.
- **A check once networkd is up:** every wired card with a link is networkd's. If not, within half a minute the word becomes `present` and the cards go back, with a time limit or without one.
- **Root sets the word with one command:** `rouge-network-word present`, `cable` or `own`. `own` is stage 2: it counts as `present`, with a line in the journal.
- **Going over to stage 2:** a helper that runs once writes our files from the networks that are saved, with the same hardware address for each and the same name towards the router. The old files stay for the way back, but a network that is forgotten later is taken out of them too.
- **Going back:** set the word to `present` and start again. Networks that were added in between must be joined again. This is accepted, and the release's notes say so.
- **A computer that can be reached only through its network** changes with a timer: `rouge-network-word cable --until-confirmed`, then `rouge-network-word confirm`. Without the confirmation within ten minutes the word is `present` again. The clock runs before the word is written; a trial with no running clock goes back at once, a confirmation after the end is refused, and the expiry of an earlier trial leaves a newer one. A computer that was restarted or lost power before the confirmation starts with `present`, whatever the time.
- **The default is `present` in every image**, the TEST image too. One reason is a gap that is not this stage's to close: at a wake networkd can lose a wired address (T1547).

Which program writes what:

| File | Written by | Read by |
| --- | --- | --- |
| `shared/network-word/word` in the machine area, root's: one of `present`, `cable`, `own`, or the word with `until confirmed` | `rouge-network-word` | `rouge-network-word` |
| `/run/rouge/network-cable` | `rouge-network-word` | networkd and its sockets, the two sockets, `rouge-cable-write`, `rouge-network` |
| `/run/NetworkManager/conf.d/50-rouge-cable.conf` | `rouge-network-word` | NetworkManager |
| `/run/rouge-network-word.taken`, there while NetworkManager is owed the cards | `rouge-network-word` | `rouge-network-word` |
| `/run/rouge-network-word.trial`, the end of a change with a time limit, in seconds of this run; 0 is a way back owed at once | `rouge-network-word` | `rouge-network-word` |
| `/run/systemd/network/50-rouge-cable-N.network.d/10-rouge.conf` | `rouge-cable-write`; removed by `rouge-network-word` when the word goes | networkd |
| `/run/rouge/network/state.json` | `rouge-network` | everyone |
- NetworkManager stays in the image, switched off, for one release after stage 2 is the default. Then it goes, with its files.

## 6. The tests

"Joined" means an address, names, and a page from a test server. "VM" is our virtual machine, with virtual networks and virtual radios. Random choices use a fixed seed that is written in the result. Every test runs in every build unless its last column says otherwise.

IPv4 and IPv6 are the old and the new kind of internet address. Most networks have both.

### Before stage 1 is the default

| # | Test | Passes when | Where |
| --- | --- | --- | --- |
| C1 | A switch opens its port after 30 s | Joined within 6 s of the opening, 20 of 20, over IPv4 and IPv6, also on a first visit | VM, then a real computer |
| C2 | The address server answers after 40 s, and after 3 min | 40 s: joined within 10 s of it. 3 min: within 70 s, networkd's longest wait. Before that "joining", then "no address" | VM |
| C3 | No server at all | "No address", never "joined" | VM |
| C4 | Odd answers of an address server, each kind that we know of, and 10,000 damaged ones | Joined, or "no address" within 75 s. No service starts again | VM |
| C5 | The offered address is already taken | Declined, and joined with another one within 30 s | VM |
| C6 | At renewal the server is gone, refuses, or is silent | Silent: kept until its time is up. A refusal: another address before that, as networkd hears one only once it asks every server (section 7) | VM |
| C7 | IPv4 only; IPv6 only; IPv6 only with a translator; IPv6 announced but dead | Each named rightly within 15 s, and pages open within 5 s where they can. A program that speaks only IPv4 on an IPv6-only network is a known gap (section 7) | VM |
| C8 | The router changes its range; two routers of different preference | The new address is used within 10 s; the preferred router carries the traffic | VM |
| C9 | The name server is slow, the first one is dead, answers are cut short | Every name is found, the first within 6 s, the next ones within 1 s | VM |
| C10 | A second cable is added, taken away, renamed | Traffic goes on over the other one within 3 s | VM |
| C11 | Containers and bridges are there, and 10,000 routes; networkd and our service are killed 20 times under a download | The download goes on, and no route, rule or link of another program is touched. A route that ran through our router after networkd was killed: its own program puts it back within 5 s | VM; the last part once there is a VPN's service |
| C12 | Damaged answers from networkd and from callers | One hour, or a million; no crash | VM |
| C13 | The clock is wrong by years at the first start | Right within 30 s of joining | VM |
| C14 | The word is changed; it is damaged; the change is not confirmed; the computer starts with no network and goes back | One program holds each link at every moment; back on the network with the present manager each time | VM, then a real computer |
| C15 | With stage 1: the word `cable` comes while the computer runs, and goes again | Within 5 s of its coming both sockets listen and the cables are watched; within 5 s of its going they are closed and the watch has ended | VM |

### Before stage 2 is the default, so before NetworkManager may go

| # | Test | Passes when | Where |
| --- | --- | --- | --- |
| W1 | Every kind of network: WPA2, WPA3, both, open, encrypted open, hidden, a name that is not text | Joined within 10 s, 20 of 20 each | VM |
| W2 | A new network with a wrong password; a saved one with the right password and 30 % of all frames lost | Asked at the first try; never asked in 100 joins | VM, with a small new tool that loses frames |
| W3 | The password was changed at the router | Asked once, after three failures and within 2 min | VM |
| W4 | The question is dismissed | No try in 15 min; one after a wake | VM |
| W5 | A saved network with a password, and an open one of the same name | The open one is not joined in 15 min | VM |
| W6 | A base station that throws the computer out at every join | Another saved network within 30 s; the first is tried again after the pauses of rule 6 | VM |
| W7 | A network is left by hand, and its base station goes and comes back; another is picked by hand while a favourite appears | Not back on the first in 15 min, and on another saved one within 30 s. Back on the first after Wi-Fi off and on, and after a restart. The picked one is kept for 15 min | VM |
| W8 | A network without internet, alone and beside a phone | It stays joined and ranks last; the phone carries the traffic within 5 s of the check. Until the server runs: only one with a sign-in page | VM |
| W9 | A move between base stations, in one range of addresses and between two; two of equal strength for 10 min | Traffic over IPv4 and IPv6 within 1 s (same range) or 5 s (another), nothing left of the old range; at most one move at equal strength | VM; one real house |
| W10 | The base station is gone for 3 s, and for 60 s | 3 s: same address, nothing shown. 60 s: the next network within 20 s of the loss | VM |
| W11 | Sleep and wake at the same network, at another, at none | VM: the right end state, 20 of 20. Real: over 30 wakes, half no slower than today and the slowest at most 1 s slower | VM, then a real computer |
| W12 | The radio is turned off by software, and by a switch; over restart and sleep | The state is right within 2 s; off stays off | VM; the switch needs a laptop |
| W13 | Two people with different choices of Wi-Fi on and off (D462) | Each finds it as they left it, after a sign-out, a change of person and a restart; nothing of a removed account is left | VM |
| W14 | Cable and Wi-Fi: one is pulled, put back, has no internet | The traffic moves within 3 s. A download over the pulled one may end; one over a link that only changed its place goes on | VM |
| W15 | A network announces that its data costs money; a person says otherwise | Shown within 5 s; the person's word counts, after a restart too | VM |
| W16 | An ordinary program asks for passwords and changes, by every way in; a person who is no administrator forgets another person's network | Refused each time; no password in any answer, file or log | VM |
| W17 | 50 saved networks are carried over, and back | All join with the same hardware address and the same IPv4 address. The IPv6 address may change once. Back: all as before | VM |
| W18 | Damaged names and announcements from the air | As C12 | VM |
| W19 | Which names the computer calls while it looks around | None that was not saved as hidden, in one hour, as a listening radio hears it | VM |
| W20 | Hardware addresses | Random while looking around; for each network another one, the same over restarts; never the card's own | VM; one card of each maker |
| W21 | A new network announces a proxy and names for itself | Not followed; followed once the network is trusted | VM |
| W22 | A sign-in page in each way that networks show one, and one of three steps | The window opens within 5 s and closes by itself (T751's own tests) | VM; two real places |
| W23 | Names split over two links | Each name is asked at the right server only, as the servers see it | VM |
| W24 | Two docks and two USB adapters, over sleep | Traffic within 5 s of plugging in | Real |
| W25 | Each Wi-Fi card that we name as supported, for a week | Losses, time to join and use of power at most 10 % worse than the present manager on the same desk | Real |

### With the later stages

| # | Test | Stage | Where |
| --- | --- | --- | --- |
| L1 | An announced sign-in page; the sign-in ends after 2 min, and the window is back within 30 s | 3 | VM; a real hotel |
| L2 | This computer as a hotspot: a phone gets internet, and nothing is left when it stops | 3 | VM; real phones |
| L3 | A hotspot's channels follow the country; with none known, only 2.4 GHz, channels 1 to 11 | 3 | VM; a real card |
| L4 | A phone by Wi-Fi, USB and Bluetooth; its hotspot is gone after a sleep | 3 | Real phones |
| L5 | Each common login of an organization; a wrong server name; an expired certificate; a refused login; an old server | 4 | VM. Wrong server: no password is sent. Refused: two tries at most |

**Stage 1 and these tests.** The interface has no word for "no address" on a cable until stage 2. So stage 1 passes C2 and C3 with "joining", and never "joined".

**How C1 is counted.** A build does it three times. Before the cable is the default it is done 20 times in all, as four runs of five at the same time, each on a machine that starts afresh, and then on a real computer.

**How long it must run.** All tests of a stage pass in five builds in a row. Then the test computer and the ones we use ourselves run it for four weeks without going back. Then it is the default.

**On both kinds of processor.** The build's own machines for aarch64 cannot start a virtual machine at a usable speed. There the tests of a stage run by hand on a Mac before the stage becomes the default, and are not in every build.

## 7. What networkd cannot do

We can do only what networkd can do, until we replace that piece. Our interface hides it, so one link at a time can move to code of ours later without a change above it.

- **Programs that speak only IPv4, on a network that has only IPv6.** networkd knows how to run without IPv4, but there is no translator beside it yet. Some phone hotspots and large offices are such networks. If it matters before systemd has one, the translator is a small program of its own beside networkd.
- **Set its waiting times.** Between two requests it waits 4, 8, 16, 32 and then 64 s. We can only make it start anew.
- **Change a link's place without a gap in IPv6.** That link has no IPv6 route for up to 1.5 s, until the router has answered again.
- **Keep the IPv6 addresses of today.** NetworkManager makes the lasting part of an address in another way. Each network sees another IPv6 address once, on the day of the change. The hardware address and the IPv4 address can stay.
- **Know that a cable was plugged in at another place.** It asks for its old address first, is refused, and starts anew, which takes a moment.
- **Hear a refusal at once.** When it renews an address it first asks its own server alone, and listens at its own address alone. A refusal is sent to everybody, so it is not heard. After seven eighths of the address's time it asks every server, hears the refusal, and has another address.
- **Come back from being killed without a trace.** It makes its addresses anew: IPv4 is silent for about 1.4 s, IPv6 for about 3 s. Downloads go on: two of them lived through 20 kills.
  - Most of the time without IPv4 is networkd looking whether another computer has the address already. Measured: with that look the address is gone for 0.7 to 0.9 s, without it for under 0.01 s. The look stays: without it, two computers can end up with the same address and neither works properly (C5).

### What was weighed against it

- **Everything of our own but the Wi-Fi handshake.** It would be up to five seconds quicker at some switches and close the gaps above. It would cost clients for both kinds of address, won again one odd router at a time, in a program with full rights over the network. In systemd that part is about 40,000 lines with its library.
- **NetworkManager for longer.** It works today, and it is right until stage 2 is proven. It cannot be the end, because the choice of network and the order of links are then made in a program that we steer from outside.

## 8. The trial

On 27 December 2026 the question was whether networkd's two commands do what its source says, and whether it leaves everything else alone. It ran on our x86_64 image in a virtual machine, with virtual cables and radios; NetworkManager was stopped, and a script played our program. The answer was yes, with two changes to the design: a route table for each link, and beginning afresh after a move to another range.

- **A late port.** Asked again every 5 s, an address came within 4.2 s of the opening, 25 of 25 times. networkd alone needed 29 to 31 s on a first visit.
- **Read again under load.** In 100 times under two downloads not one packet was lost, and no address or route was ever missing.
- **Two links that change places.** New connections went over at once with IPv4 and within 1.5 s with IPv6. Open ones went on 50 of 50 times with a table for each link, one of them after a pause of 3.1 s. Without the tables all of them stalled.
- **Moves between base stations.** In one range the address was kept, with 0.04 s of silence. To another range it took 0.2 s with IPv4 and 1.3 s with IPv6, and up to 4.7 s where the new network did not refuse the old address.
- **Other programs' routes.** Ten restarts of networkd beside 10,000 foreign routes and a tunnel changed nothing and lost no packet.
- **The Wi-Fi helper under its own user.** 140 joins and moves of 140, over five kinds of network. It is built since (T2201).

What it does not show: real cards and routers, a busy computer, aarch64, moves on a network with only IPv6, and how NetworkManager does at the same points.

## 9. What is open, and whose it is

| Question | Whose | When |
| --- | --- | --- |
| **Which networks follow a person to their other computers?** Recommended: all with a password, by themselves, but not those of an organization; one switch turns it off for a computer | Owner | Before stage 5 |
| **On a shared computer, whose synchronized networks come for everybody?** Recommended: those of its administrators. Another person's stay in their account, and are added when they join them there | Owner | Before stage 5 |
| **A network that was forgotten on one computer: does it go on the others too?** D465 lets a person forget what they saved, and an administrator any. Recommended: it goes where they may forget it, and stays elsewhere | Owner, with the two above | Before stage 5 |
| **Does the computer use the phone's internet without asking?** Recommended: it asks once for each phone and then connects by itself; the menu always shows it, and large downloads wait | Owner | Before stage 3 |
| **A cable with a login: the computer's or the person's?** Spec 04, section 3.3, has it for each person, and today's service offers none. This design has it for the computer, with the organization's networks. From stage 1 on cables are networkd's, so it must be settled before such a login is offered at all | OS coordinator, or the owner if D35 changes | Before stage 4 |
| **May the online check also run when a link comes up or changes its place by itself?** Not for now: D453 names a join, a wake and an opened menu. Looked at again if rule 8 notices a dead line too late | OS coordinator, or the owner if it is more than D453 allows | Before stage 2 |
| **One process or two?** Proposed: one (section 2.1) | OS coordinator, after both outside reviews | Before stage 2 |
| **The numbers that order the rules,** shared with the VPN's service (section 2.5) | OS coordinator | Before stage 1 is the default |
| **Pressing a button on the router instead of typing a password:** do we offer it? | Kit and OS coordinators | Not planned |

**For the interface.** The later stages need words that `com.rougeos.Network` does not have. They are named here and not designed:

- *Sync:* save a network without joining it, hand saved networks over in a sealed form, say that one was forgotten and when.
- *Phones:* "this is your phone", "by itself" or "ask", and a link that is neither Wi-Fi nor a cable.
- *Hotels:* the time or data that is left, where the network says it.
- *Organizations:* a name beside the password, the server's name to confirm, who has set a network up, and a reason for a bad certificate.
- *Any network:* trusted or not, and "costs money" as a person sets it.

**One thing is needed from the kernel.** A route table for each link, over IPv4, needs an option that our aarch64 kernel was built without. Every kernel of ours is told to have it, and the build stops where one lacks it (T1917).

## 10. What is hard

In this order:

1. **Telling failures apart.** With virtual radios it is always clear that a password was wrong. In the air it is not: a bad signal can break the handshake at the same point. A full base station and a stuck driver add to it.
2. **Cards and drivers.** Virtual radios have none of their faults. Only weeks on real cards show them.
3. **When to move.** Too eager, and the computer goes back and forth. Too lazy, and it clings to a dying network. The rules are few so that this can be tuned by numbers.
4. **The wake.** Everything happens at once, and people count the seconds.
5. **Sign-in pages.** Each hotel is its own case.
6. **Leaning on what networkd's manual does not promise.** C1, C11, W9 and W14 watch it at every update of systemd.

**Not checked:** Wi-Fi with networkd on real cards, which systemd's own tests do not cover either; what phones allow over Bluetooth with the screen off; whether keys in the security chip work with our build of the Wi-Fi helper (4b); and which programs, beyond the ones named here, notice that NetworkManager is gone.
