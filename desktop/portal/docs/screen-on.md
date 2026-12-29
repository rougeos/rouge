# Keeping the screen on, asked through the portal

The design page of T1119, read by the coordinator on 2026-12-24 and built as written here (`src/awake.rs`, `src/awake/compositor.rs`). It adds a second way in to the list that the compositor has (T868, `desktop/compositor/src/awake.rs`).

**The rule is the owner's** (D241): an app may keep the screen on while its window can be seen. The menu bar shows which app does it, with a way to stop it. A closed lid and Sleep always win. It holds "for every way an app has to ask".

**In short**

- An app asks the portal, this service answers "taken" at once and tells the compositor "this app asks". The compositor's own rule does the rest.
- It counts while any window of that app is seen, and ends with the request, the app's connection, the front end or this service.
- 64 requests an app, 1,024 in all. Only the flag "idle" is held: not sign-out, not switching user, not sleep.
- Firefox, Chromium and Showtime use it. Of the players tried, Haruna alone needs an older way, which is proposed to be left out for now.
- One question for the owner is left for later, in section 10.

*Read* means in public source, *tried* means seen on 2026-12-24 with store apps in their real Flatpak sandboxes (section 6).

## 1. Who calls what

1. The app calls `Inhibit(window, flags, reason)` on the portal's front end, with the flag "idle".
2. The front end calls the same method on this service, with the app's id and a path that stands for the request. **The service answers at once**: a newer front end holds the app's call until then (read, 1.22.2).
3. When it is an app's first request, the service tells the compositor one thing: "this app asks". When the app's last request ends, it takes that back.
4. The compositor puts the app in the list it has. From there on nothing is new: the same rule of what is seen, the same line to the menu bar, the same stop.

**The way into the compositor is a small Wayland protocol of ours**, `rouge_awake_v1`: an object for an app's id, and its end. No answer comes back.

- The compositor has no connection to the session bus, and needs none for this.
- When this service ends, its connection does too, and the compositor drops all it said. Nothing is left behind.
- It is offered to programs outside a sandbox only, as the use of a window's handle is. Such a program can already put itself in a unit named after any app (D183), so this gives it nothing new.

**What "seen" means here.** The request names no window: of the apps tried, one writes its own name in that place and the others nothing. So it counts while the last frame showed any window of that app. That is less exact than the app's request with a window. A browser's video in a covered window counts while another window of that browser is seen.

## 2. When it ends

| What happens | What follows |
| --- | --- |
| The app closes the request | It ends |
| The app's connection to the bus goes | All its requests end. The service follows that connection itself, by the name in the request's path, and does not rest on the front end for it |
| None of its windows is seen any more | It does not count, and is off the menu bar's list. It counts again when one is seen, as with the compositor's own request |
| The person stops the app | Nothing the app asks counts, through either way, until the person allows it or its last connection to the desktop has gone |
| The front end goes | All requests end: no app could close one any more |
| This service goes | All requests end. An app that still plays asks again at its next start of playing, not before |
| The compositor goes, or the connection to it | The requests stay, and new ones are taken. The service connects again, every two seconds while an app asks, and says its list again |
| The compositor stands still with its connection open | After 5 seconds in which it reads nothing, the service ends that connection and connects again. What it was told may be over by then |
| The bus does not tell when the app goes | Its requests end, and the journal says so once |

**Why the service does not end with the compositor.** Open file dialogs and the settings would go with it, for the sake of the screen. When the compositor itself stops, the session stops this service with it and starts it after (spec 34, section 3). What is described here is for a connection that breaks alone.

**Where the compositor is** is asked of the person's service manager at each connection, which is made when the first app asks. The service may have been started before the session was there, and its own environment is from then (`os/docs/service.md`, "The portal's front end").

**A compositor that hangs** holds up nothing. The service says what is, not each change: some of it at a time, and the next part once the compositor has read this one.

**What is open outlasts a restart of this service.** No app is told that it went, so none would ask again. The open requests are in a file of the service's own runtime folder (`awake.json`), with the bus and the front end they are of. Started again, it goes on with them, and looks up whether each app is still there. With another front end, or another bus, it begins with none.

**A part of this service that ends, ends the service**, and it is started again. One of the parts is what tells the compositor: without it, apps would go on being told "taken" while nothing kept the screen on.

**A request that never closes** has no limit of time: a film has none either. It is held by the rows above: the app has to run, be seen and be in the menu bar's list.

**A request's path** is `…/request/1_42/t`: the app's connection (`:1.42`) and a word the app chose. Where the front end still has that path it adds a word of its own, `…/1_42/t/9f3a…`. Firefox always chooses the same word, so each of its requests after the first comes that way (tried, 1.22.1).

**A `Close` that comes before its request** is possible with the image's front end (read, 1.22.1). For 5 seconds such a path counts as closed, and the request with it is not taken.

- 1.22.2 waits for this service's answer before the app can close anything, so there it is not possible (read).
- In neither version can a new request come before the `Close` of an older one with the same path. The front end gives a path free only once this service has answered that `Close` (read).

**What is remembered of a path that is not open** is kept by the connection it names: 16 paths each, of 64 connections. Only a connection's own later paths push one out. Of one connection more nothing is remembered, and its requests are served as any other's. One exception: a `Close` that came early takes the place of another connection's refused paths, for it says more than they do.

- Paths closed before they were asked for, as above.
- Paths of what was refused here, and of the file dialogs' requests. Their `Close` is not taken for one that came early, or the app's next request with that path would be refused.
- After this service was started again with another front end, the end of an older request looks like one that came early. If the app asks again with the same path within 5 seconds, that one request is not taken. (Its own `Close` then looks early too: if the app closes that one and asks once more within 5 seconds, it is not taken either.) **Firefox does not notice**: the front end says a refusal in a signal that Firefox does not listen to (read). It asks again at the next pause and play.

## 3. What an app can learn

- **"Taken" or "not taken"**, at once, and nothing after that. A request that is dropped is never answered "taken". Not whether the screen is kept on, whether its window counts as seen, whether the person stopped it, or whether the menu bar runs.
- **Nothing about the person.** The portal can also tell an app when the screen is locked or dark (`CreateMonitor`). That says when somebody is away, which is private (D184). It is refused, always the same way.
  - Chromium, Epiphany and Showtime ask for it at every start and go on without it (tried).
- The app's reason ("Playing video") is dropped. It is not shown and not in the log.

## 4. Limits

- **64 requests at once for one app**, the compositor's own number for windows. The most seen from one app is 2. One more is answered "not taken".
- **1,024 at once for all apps.** The compositor hears of each app once, whatever number it has. It takes 1,024 apps from one client, so another program that speaks the private protocol takes no room of this service's.
- An app without an id, or with one that is not in an app id's form, is "not taken": the person could not be told who it is. That is a program outside a sandbox that is no installed app.
- A path or an id over 255 bytes is "not taken".
- **What was refused leaves only its path here** (section 2). Some apps never close a refused request: Chromium left eight open until it ended (tried). So it goes with the app's connection too.

## 5. What is not held

| Flag | Answer |
| --- | --- |
| idle (8) | Taken |
| sign out (1), switch user (2) | Not taken. They are T858's and T859's, and whether a sandboxed app may ask the person to wait is the owner's to rule on |
| suspend (4) | Not taken. D241 is about the screen |
| idle with others | Taken, for the screen alone. The portal has one answer for the whole request, so the app is not told that the rest is not held. Refusing it all would leave OBS Studio, which asks for idle and suspend together, with nothing (read) |

**Suspend is what browsers ask for while sound plays**, with or without a video (tried). Nothing puts this desktop's machine to sleep by itself today, so nothing is lost yet. When something does, the owner has to say whether music may hold it off with the screen dark.

## 6. What other apps send

Store apps for aarch64 on 2026-12-24, in Flatpak 1.18.6 with the front end 1.22.1, under sway. Each was tried with no such portal, with one that grants, with one that refuses, and with the older name of section 7 beside it.

| App | With no portal for it | With one | Notes |
| --- | --- | --- | --- |
| Firefox 162 | Its window's own request | **The portal alone**, also when it refuses | Ends it itself when its tab or window is hidden, asks again when seen. Its own name in the window's place |
| Chromium 159 | Its window's own request | Both at once | Keeps both while its window is hidden |
| Showtime 50 | Nothing at the first play, its window's own after a pause | The portal at the first play, its window's own after a pause | |
| mpv 0.42 | Not tried | Its window's own request only | |
| Haruna 1.9 | Nothing | Nothing | Only the older name |
| Epiphany 51 | | | **Not known.** Its player did not take the trial's clip. By its source it asks the portal for a video with sound that does not loop |
| VLC | | | Did not start: its package is for X11 only |

- Firefox and Chromium ask with "idle" for a playing video, muted or not, and for a page's own request (Screen Wake Lock). For a video without a sound track they ask nothing.
- By source only: OBS Studio, Telegram and SDL's games ask through the portal; Kodi by its window.

**What this portal changes for the person.** Firefox and Chromium keep the screen on today without it, by the exact window. With it Firefox goes by "any window of the app" instead, and ends its request itself when hidden, so little is lost. What is gained is Showtime's first play and the apps that ask in no other way.

**One app, two ways at once.** Chromium asks by its window and through the portal. Both reach the list under the same app id, so the menu bar has one line and its stop ends both.

## 7. The older name: org.freedesktop.ScreenSaver

A service on the session bus that some apps call directly, with a name they give themselves.

- **Who needs it:** of the apps tried, Haruna alone.
- Firefox tries it first, but its package may not call it. Outside a sandbox it would use it before the portal (read).
- Chromium's package may call it, and by its source it would when the portal fails. In the trial it did not, with the portal refusing or missing.
- **What it would cost:** the front end is not in between, so this service would have to find out by itself which app calls. The name given is a claim.

**Not now** (decided by the coordinator, 2026-12-24). One player is little for a second door that every program outside a sandbox can reach. It is open again when an app we ship or recommend needs it.

## 8. What could go wrong

Beyond the limits and the ends above:

- **An app asks in another's name.** The id comes from the front end, which reads it from the sandbox. A program outside one can claim an id, as it can today (D183).
- **An app ends another's request.** The front end lets only the caller close a request.
- **Another program uses the private protocol.** It is refused to anything in a sandbox, by the table all globals go through.

## 9. Checks

`test/awake.py` has the service's, with a stand-in for the compositor; the step `kept_awake` of the compositor's check has the compositor's. Each is first seen failing with the fault put in.

1. A request with "idle" keeps the screen on, is in the menu bar's list under the right id, and ends with `Close`.
2. It ends with the app's connection and with the front end. This service, started again, goes on with it, unless one of the two went meanwhile (step `goes_on`).
3. It does not count while no window of the app is in the last frame, and counts again after.
4. **An app that is gone before its request arrives**, and **one that goes between the two steps** (the request written down, then its name looked up): nothing stays. The test holds each moment open; it does not sleep.
5. A connection's name that comes back as another process is never the same holder. The bus gives no name twice, so the test says it in the bus's place.
6. A stop ends both ways of one app, and holds for its next request. One that comes once the app has gone does not hold for its next start.
7. The limits: the 65th request, the 1,025th, a long path, an app without an id. In the compositor, another client's 1,024.
8. Sign-out, switch and suspend alone are not taken; idle with suspend is, for the screen.
9. `CreateMonitor` is refused, the same way with the screen locked and not.
10. A sandboxed client does not see the private protocol.
11. The compositor goes and comes back: it is told again of what is still asked. One that hangs is told how things are once it reads. One that stands still while an app closes its request holds nothing of it after, and another one in its place is told.
12. A `Close` that came early, two of them with one path, that of a refused request, of a file dialog's and of `CreateMonitor`'s, with 170 other paths of other connections in between. One that comes early while 64 connections have something refused.
13. An answer of the bus about an earlier request of a connection does not end its next one. One that says no ends that one, and is not asked again for nothing.
14. The bus goes while the service starts, and a second copy that does not get the name: each ends.
15. The real Firefox and Chromium in Flatpak, by hand, before it lands.
    - Done on 2026-12-24, arm64, with the front end 1.22.1, this service and this compositor without a screen: a video plays, pauses and plays again; the window is covered and seen again; the person stops the app and allows it again; the page's own request; the app is killed.
    - The first time Firefox failed from its second request on, since the service refused a path with the front end's added word. The check has that case now.

## 10. Open, for the owner

**May music hold off sleep** with the screen dark? To be asked once something puts the machine to sleep by itself. Until then "suspend" is not taken.
