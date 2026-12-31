---
id: T1897
title: Desktop: the Wi-Fi menu, its tile and the data for Settings, over the base's network service
status: in-progress
owner: t1897-show
area: kit
created: 2026-12-27
updated: 2026-12-28T16:00Z
parent: T193
preview: canvas kit/t1897-password-field: Desktop/Wi-Fi/Password, with Show Password; Desktop/Wi-Fi/Password, without Show Password; Desktop/Wi-Fi/Password, wrong; Desktop/Wi-Fi/Password, joining
---

## Goal

A person sees which network they are on, joins another one and turns Wi-Fi off, from the menu bar, the Control Center and Settings.

The owner decided the ground for it on 2026-12-27 (T197): NetworkManager for now, hidden behind a service of our own, "to unblock", and a second track for a manager of our own later.

- So nothing of ours names NetworkManager. The desktop, Settings and the first setup speak only to the base's service (T898), and nothing above it changes when the managing part is replaced.
- The menu, the tile and the icon with its bars are drawn already (T193, T430, T203; `kit/design/status-items.md`). They show made-up networks today.

It begins when the base's interface is written down.

## Choice

The Wi-Fi password question: with a Show Password switch, or without?

1. With the switch
2. Without it
3. Change something first (I say what in the thread)

Lean: 1

## Answer

- 2026-12-28T10:28Z option 1: With the switch; I added context.

## Thread

- 2026-12-27T03:58Z agent, iteration 1: The Wi-Fi item is in the menu bar and in the Control Center, with one menu. A press on a network that the computer knows, or an open one, joins it.
  - One thing that is not finished: a network that needs a password is dimmed, because the password field is still being built. It works as soon as that field is there.
  - Two questions, my pick first: (1) a join that fails says so in a notification, "Couldn't Join Studio", since the menu is closed by then; today it is only a gray line in the menu. (2) The tile in the Control Center stays lit while Wi-Fi is on and nothing is joined, as the text under it says.
  - your turn: is the look right, and yes or no to the two picks
- 2026-12-28T05:20Z owner: Let's have a toggle like macOS to turn on/off, not this weird first item.
- 2026-12-28T05:21Z agent, state: Seen. A switch at the top of the menu, as on a Mac, is being built now
- 2026-12-28T05:21Z agent, state: working on it: a real switch in the menu, after a merge of main
- 2026-12-28T05:24Z agent, iteration 2: The menu now starts with "Wi-Fi" and a real switch, in the bar and in the Control Center; turning it leaves the menu open and the list goes or comes under it.
  - Look at "Joined", "Off" and "Off by a switch", and try the switch; close the preview and open it again first.
  - Still open from before: may a failed join be told in a notification, and may the tile stay lit while nothing is joined (yes to both is my pick)? your turn: the switch and the heading, yes or what to change
- 2026-12-28T05:24Z agent: The note under the switch ("Couldn't Join Studio" and the like) now starts at the left, under "Wi-Fi". Close the preview and open it again to see it.
- 2026-12-28T06:01Z owner: Yes that's good. Ship it!
- 2026-12-28T06:01Z agent, state: seen
- 2026-12-28T06:01Z owner: (Same for bluetooth of course).
- 2026-12-28T06:01Z agent, state: Seen: the design is settled. Writing the checks, then it goes to the coordinator to land
- 2026-12-28T06:01Z agent: Thank you. The switch is a kind of row any menu can have; Bluetooth is its own task, so I have passed your note to the coordinator.
- 2026-12-28T08:35Z agent, iteration 3: The question for a network's password, drawn at the bar's item. Not wired yet.
  - One version with a Show Password switch, one without. The switch does not show the text yet: that is built if you pick it.
  - A wrong password: red border and the reason under the field. It becomes the bubble when that field look (T1900) is in the library.
  - While it waits, the button says Joining… and Escape or Cancel gives it up. A press elsewhere closes it and what was typed is gone.
  - You can type in the field: Join lights up.
  - Your turn: is it right, and with or without the switch?
- 2026-12-28T10:28Z owner: We now have a standard way to show input errors, we should use that.
  - But yes, the design works. Let's have the show password switch.
- 2026-12-28T10:28Z agent, state: Seen: the standard field error and the switch. Working on both.

## Done when

- [x] The names and the ends are agreed with the base's and the apps' coordinators before either side builds
- [x] A family in the system package tells whether Wi-Fi is on, the network joined, the networks seen while a menu asks for them, and each end of a request; a made-up service stands in for tests
- [x] The menu bar's Wi-Fi item and the Control Center's tile are real, with every state of the drawings, and are left out where the service is not there
- [ ] A network's password is typed into the field of T1825 and reaches no program's own code
- [ ] Settings and the first setup have what they need for their network pages, and the apps' coordinator says so
- [ ] Seen on both real machines: join, a wrong password, out of reach, off and on, a network that needs a sign-in page

## Log

- 2026-12-27T01:43Z What the pages need, from the apps' coordinator, sent to the base's as well:
  - Joined and on the internet are two facts, and so are a missing device and a missing service. Refused, unavailable and unknown stay apart.
  - Settings: saved networks also when they are out of range, each with an identifier that does not change and its own "join by itself"; a change by another window is seen; a join under way is kept apart from the connection there is.
  - Setup: joining or going on offline is offered in every case, the state is read again after a restart, and the connection stays for the first account.
- 2026-12-27T02:29Z assigned: t1897-network
- 2026-12-27T02:30Z started
- 2026-12-27T02:30Z Read the interface and the package. Branch kit/t1897-network from main. Plan of piece 1 sent to kit-coordinator; waiting for a yes before code.
- 2026-12-27T02:53Z Piece 1 written and pushed (f2a9b0bcf): network data in @rouge-kit/system, stand-in, 21 tests; 100 clean rounds on the Mac; 25 of 26 faults seen red there (the stale-watch one needs Linux). Hosted job gh-52047102898 runs it on Linux.
- 2026-12-27T02:56Z Hosted job gh-52047102898 (Linux, arm64): 21 of 21, 20 clean rounds, the three watching faults seen red (26 of 26 with the Mac's), types ok. Kit run 52047331920 started on f2a9b0bcf; waiting for it.
- 2026-12-27T02:56Z The coordinator read piece 1 against the interface file and accepted it. It lands with the thirty-seventh build. Next: the plan for the menu bar's item and the column's tile.
- 2026-12-27T02:56Z Piece 1 accepted by kit-coordinator; kit run 52047331920 cancelled on its word; a comment added at READ_MS. Planning piece 2.
- 2026-12-27T02:57Z Piece 2 plan sent to kit-coordinator; waiting for a yes.
- 2026-12-27T03:00Z Piece 2: model, controller, menu, tile and bar item written and committed locally (not pushed); 31 node tests pass. Waiting for kit-coordinator's word that the thirty-sixth is on main before Menu's onOpenChange; then types, canvases, pictures.
- 2026-12-27T03:25Z Piece 1: an end during a reading now ends the wait for it (kit-coordinator's finding); test seen red without the repair; pushed. On a loaded Mac (load 22) one state-file test failed once in 60 rounds, through FSEvents; Linux was clean in 20.
- 2026-12-27T03:26Z Canvas entries written (bar, tile and both menus, one entry a state), committed locally. Waiting for kit-coordinator's word on the thirty-sixth, then Menu's onOpenChange, types and pictures in one hosted job.
- 2026-12-27T03:32Z Piece 1 handed in for the thirty-seventh: e5a57b427 (main merged, clean). Hosted arm64 job gh-52050929096: system package 239 tests, 238 pass, 1 skipped, 0 failed; types ok. Piece 2 is on the local branch kit/t1897-piece2.
- 2026-12-27T03:43Z Piece 2 written: kit/t1897-piece2 at 8b0780899. Hosted arm64 gh-52051322262: types ok, 447 unit tests pass (1 skipped), behaviour parts menus, menubar, column, desktop-program exit 0, 14 canvas pictures light and dark. 9 faults seen red for the model and the look gate. Second job gh-52051974587 running for the whole bar's picture.
- 2026-12-27T03:46Z Piece 2 handed in: kit/t1897-piece2. gh-52051974587: whole bar picture, behaviour parts menus, menubar, column, desktop-program exit 0 (105 PASS lines). Not checked: x86_64, the item against a running service in the desktop, a real machine.
- 2026-12-27T03:57Z Bar item changed on kit/t1897-piece2 (b6fa255e3), on the coordinator's word: not connected (and connecting) is the empty fan drawn whole at the secondary ink; status not known draws no item. Hosted job gh-52053594396 renders it.
- 2026-12-27T03:58Z preview: canvas kit/t1897-piece2: Desktop/Wi-Fi/Not connected; Desktop/Wi-Fi/Joined; Desktop/Wi-Fi/Joined, weak signal; Desktop/Wi-Fi/Joined, no internet; Desktop/Wi-Fi/Joined, sign in required; Desktop/Wi-Fi/Connecting; Desktop/Wi-Fi/A join that failed; Desktop/Wi-Fi/Off; Desktop/Wi-Fi/Off by a switch; Desktop/Wi-Fi/Connected by cable; Desktop/Wi-Fi/Status not known, no item; Desktop/Menu bar/Menu bar: on the laptop
- 2026-12-27T03:58Z preview: canvas kit/t1897-piece2: Desktop/Wi-Fi/Not connected; Desktop/Wi-Fi/Joined; Desktop/Wi-Fi/Joined, weak signal; Desktop/Wi-Fi/Joined, no internet; Desktop/Wi-Fi/Joined, sign in required; Desktop/Wi-Fi/Connecting; Desktop/Wi-Fi/A join that failed; Desktop/Wi-Fi/Off; Desktop/Wi-Fi/Off by a switch; Desktop/Wi-Fi/Connected by cable; Desktop/Wi-Fi/Status not known, no item; Menu bar: on the laptop's screen
- 2026-12-27T03:58Z Iteration 1 posted in the thread; preview set on kit/t1897-piece2. Waiting on the owner's word on the look, and on the coordinator to merge main.
- 2026-12-27T06:07Z checked: A family in the system package tells whether Wi-Fi is on, the network joined, the networks seen while a menu asks for them, and each end of a request; a made-up service stands in for tests
- 2026-12-27T06:08Z From the apps' coordinator (T1971), for the part with a new password: whether the password was kept is its own answer (password_saved) and must reach the caller apart from whether the network is saved. Today both decode to isSaved true. An answer that was lost leaves it unknown, also when the network is in a new reading.
- 2026-12-27T07:34Z From the base (T898), settled: the service's folder is there from the computer's start and stays while the service is stopped or starts again. No folder: this computer has no network service, and the network part is not shown. Folder and no file: not known, go on watching.
  - Measured there with virtual radios: a look around takes about 3 s when the computer is on no network and about 10 s when it is on one. Joining a hidden network while on another takes about 20 s before the password is tried: "Looking for …" stays until the service answers, and no error comes before.
  - A join whose network could not be saved still succeeds, and says that it is not saved.
- 2026-12-27T08:10Z From the base, two sentences of the network service's text (T898, on its branch):
  - A join that is refused only after the computer has looked around has ended the one before it all the same. So after any end of a join the tile shows what the state file says, and never puts the earlier network back by itself.
  - Characters other than plain ones, and passwords shorter than eight, are taken only where a network has WPA3 alone; for a WPA2 network near by they are refused at once, with the password named as the field, and nothing is ended.
  - A call whose caller leaves before it was begun is dropped; one that has begun goes on.
- 2026-12-27T08:24Z Three comments of `network.ts` say too much and are made exact with piece 2 (Apps, on the generated checks of T2005 and T2006): the head of the file, the word `replaced`, and what a refusal leaves behind.
  - A call's answer and the state are two things. A join that is refused after a look has ended the one before it, but the state can still show that one as joining when the two seconds for reading it again are over.
  - A join refused early leaves the one before it running, and one that our own side refuses never reaches the service.
  - So a screen shows the state as it is read, and the answer only as a sentence about the press.
- 2026-12-28T03:06Z priority: high
- 2026-12-28T05:21Z Iteration 2 begun on the owner's word in the thread (2026-12-28T05:20Z): "Let's have a toggle like macOS to turn on/off, not this weird first item."
- 2026-12-28T05:24Z Iteration 2 posted (f187acc26): main merged, the menu has a switch row (MenuEntry isSwitchedOn) in place of Turn Wi-Fi On/Off. 22 Wi-Fi pictures looked at; press, Space and Return tried once in a throwaway render test: the menu stays. No checks or workflow run yet (design round).
- 2026-12-28T05:24Z 637fa9399: a note under the switch begins at the switch's label (coordinator's look). The three states looked at, light and dark.
- 2026-12-28T06:01Z Design declared right by the owner in the thread (2026-12-28T06:01Z): "Yes that's good. Ship it!" Frozen: entries of the preview, kit/t1897-piece2 at 637fa9399. The notification and lit-tile questions had no separate answer. Now: checks, the comments in network.ts, a workflow run.
- 2026-12-28T06:01Z Owner in the thread, after the yes: "(Same for bluetooth of course)." Another change: passed to the coordinator.
- 2026-12-28T06:02Z The owner settled the look: "Yes that's good. Ship it!" (2026-12-28T06:01Z). The two points that stood in the same message are taken as I had proposed them, and the owner is told so: a join that fails is said in a notification, and the tile stays lit while Wi-Fi is on and nothing is joined.
- 2026-12-28T06:04Z priority: cleared
- 2026-12-28T06:04Z Checks written (part menu-switch, wifiMenu.test.mjs), main 0f5b007b3 merged, head a700ae0dd. Running: faults job gh-52236375067, whole run with x86_64. Failed-join notification: a piece of its own after landing. Plan of piece 3 sent to the coordinator.
- 2026-12-28T06:17Z Menu-switch checks failed on the hosted job for the checks' own reasons, not the switch's: an open menu hides the page from the inspect tree, and the window started with no assistive tools. Fixed; the faults job runs again once the red run has ended.
- 2026-12-28T06:22Z Red run 52236393190 read to its end: the other failures were all the missing translations. Pushed 50de4c40b; started the whole run with x86_64 and the faults job gh-52238871826.
- 2026-12-28T06:39Z The switch row's checks had four faults of their own (what an open menu hides, how a toggle button says it is on, where a label is read from, a menu too close to the window's edge). Clean run now passes; the faults job gh-52241181506 is running.
- 2026-12-28T06:50Z Faults job gh-52241181506: the clean run passes and each of the ten faults is seen by a check that passes clean. Whole run with x86_64 started on a87d75aa9.
- 2026-12-28T06:57Z Own whole run 52242712988 cancelled at the coordinator's word: a87d75aa9 is in the build that runs (kit/joint-52b). Next: the two network password calls in the native list.
- 2026-12-28T06:59Z First part of piece 3 written (2fc4438f1): com.rougeos.Network Join and JoinSaved on the native list, held to the service's interface file and examples; the network's examples added to what starts the kit workflow. Its unit tests run on a hosted runner (gh-52243942585). Outside readers not yet asked: that is the coordinator's.
- 2026-12-28T07:08Z gh-52244735845: the ten password-call tests pass at 2fc4438f1 (the list against both services' files, and each example made from what was typed). Ready for the two outside readers.
- 2026-12-28T07:14Z The menu bar's item, the Control Center's tile and their menu are on main: 651375f88. Left out where the service is not there. Next: a notification for a join that failed, then a network's password.
- 2026-12-28T07:14Z checked: The names and the ends are agreed with the base's and the apps' coordinators before either side builds
- 2026-12-28T07:14Z checked: The menu bar's Wi-Fi item and the Control Center's tile are real, with every state of the drawings, and are left out where the service is not there
- 2026-12-28T07:14Z Menu and tile on main (651375f88). Coordinator's test-only list for the password calls and two rules for part 2 received (#15096). Now: the failed-join notification, on kit/t1897-failed-join.
- 2026-12-28T07:15Z Failed-join notification written on kit/t1897-failed-join (f302277d3): a banner alone, kept in no file since it names a network; while the column is open it waits for the column to close. Node tests 45 pass, both new rules seen red. Do Not Disturb hides it, as it hides any notice that is not critical. Whole arm64 run started.
- 2026-12-28T07:21Z Password calls, the outside readings' test points (812486211, on kit/t1897-password-calls from main): done; gh-52246356529 clean 10 pass, and each fault seen (an example in the other file, a renamed parameter).
- 2026-12-28T07:29Z Run 52246272660: typecheck red, the new kind of notice had no glyph; added. Unit's other stages passed; reading the rest of the run before the push.
- 2026-12-28T07:38Z Run 52246272660 read to its end: only the typecheck was red. Pushed bf92639c2 and started its run.
- 2026-12-28T07:59Z Run 52249581672 on bf92639c2 passed (arm64, every job). The failed-join notification is ready to land. It has had no look on a running desktop.
- 2026-12-28T08:00Z Part 2 of piece 3 written on kit/t1897-join-password (80c1b8c40, on top of the password calls): network.joinWithPassword. It never takes the ordinary call, waits 90 s, and says whether the password was kept. 27 network tests pass on the Mac, four faults each seen red. Whole run 52252657065 under way. The field comes next, as a round for the owner.
- 2026-12-28T08:11Z On main with 4646f0429: a Wi-Fi password can go from its field to the network service without passing through the app's own code. Next the notice of a failed join, then the field itself as a small round.
- 2026-12-28T08:14Z Run 52252657065: unit red only because main had not yet the password calls' files in the build key (on main since the 53rd build). Merged main; diff to main is network.ts, its test and a change note. New run started.
- 2026-12-28T08:33Z Run 52254712195 on 1117eee53 passed (arm64). Part 2 is ready to land. Next: the password field, as a small round for the owner.
- 2026-12-28T08:35Z preview: canvas kit/t1897-password-field: Desktop/Wi-Fi/Password, with Show Password; Desktop/Wi-Fi/Password, without Show Password; Desktop/Wi-Fi/Password, wrong; Desktop/Wi-Fi/Password, joining
- 2026-12-28T08:35Z asked: The Wi-Fi password question: with a Show Password switch, or without? (1: With the switch; 2: Without it; 3: Change something first (I say what in the thread))
- 2026-12-28T08:35Z Password popover drawn (kit/t1897-password-field 795decbc1), four states, looked at off screen in light and dark. In the owner's inbox. The snapshot tool ran npm ci in the worktree by itself (the lock file had changed), and memory pressure was at level 2.
- 2026-12-28T08:35Z blocked: the owner's word on the password popover (iteration 3)
- 2026-12-28T09:16Z A failed join told in a notification is on main with 934a62375. The call that takes a password is in the next build's trial (kit/joint-55a).
- 2026-12-28T10:28Z answered: option 1 (With the switch); I added context.
- 2026-12-28T10:28Z Owner on the password popover (2026-12-28T10:28Z): "We now have a standard way to show input errors, we should use that. But yes, the design works. Let's have the show password switch."
- 2026-12-28T10:29Z Owner's answer taken: with the switch, standard error look. The look of the error is T1900's, not on main yet; showing the text needs a renderer change of its own. Coordinator asked whether to land the field before the switch. Wiring the field meanwhile.
- 2026-12-28T10:30Z The password field is wired (kit/t1897-password-field 3ac10562a): a press on a network that needs one opens the popover; wrong password stays asked; Cancel gives up a join under way; drafts in seven languages. Node tests pass (18 and 10), with the controller's own. Show Password is not in it yet, and the error is a plain line until T1900 lands. Not tried against a network service on a running desktop. Run 52276258253 under way.
- 2026-12-28T10:43Z Coordinator's ruling: the field lands first, without Show Password; the switch is its own piece and stays open on this task until it is in. Now: T1900 merged into the field's branch for the error look.
- 2026-12-28T10:44Z T1900 merged and the field gives its reason with `error` (local commit, not pushed until run 52276258253 ends). As the library now has it, Join is not dimmed: pressed with nothing typed, the field says "Enter the password."; after a wrong one the field is emptied and says so. 18 node tests pass. Not looked at off screen: memory pressure 2 on the Mac.
- 2026-12-28T10:50Z Run 52276258253 (the field before T1900) passed. Pushed the field with T1900 and main merged; run with x86_64 started.
- 2026-12-28T11:30Z Run 52279351754 on 2732cd296 passed on both processor types. The password field is ready to land, without Show Password. Not tried against the network service on a running desktop, and its bubble inside the popover's own surface has not been looked at.
- 2026-12-28T11:32Z Show Password written on kit/t1897-show-password (72d807791): the renderer's own revealed mode, a `revealed` prop only a password field takes, the switch going back to dots at the join, without the keyboard and at the lock. Checks in the password part (drawn, tree, copy and cut, keys, memory). On a hosted runner: gh-52286160212.
- 2026-12-28T12:01Z gh-52289246534: the password checks pass clean (43) and both faults are seen; no copy of the typed letters found once the field closed. Whole run with x86_64 and macOS: 52290646775 (990e67b78). Not checked: the blur and lock going back to dots, input methods and spelling while shown (they rest on the renderer's secure field), a reader's text beyond the inspect tree.
- 2026-12-28T12:21Z Run 52290646775: every arm64 job green but unit-rust, which wanted the new revealed prop in packages/cli/interface/core.json; added (fa4a5578b) with main merged. New whole run started.
- 2026-12-28T12:41Z Run 52293865077 on fa4a5578b: every job that counts is green; head sent to kit-coordinator for the two readers. x86_64 still running.
- 2026-12-28T12:47Z Handoff before the coordinator restarts. Ready to land: the field, kit/t1897-password-field 2732cd296. Show Password: kit/t1897-show-password fa4a5578b, arm64 green, x86_64 of run 52293865077 still to read, both outside readers to read it. Then the D465 client types once OS's commit is on main.
- 2026-12-28T13:05Z assigned: t1897-show
- 2026-12-28T13:05Z The field is on main with the 57th build (f2a40ee49): a network that needs a password asks for it where it was chosen.
  - Show Password: both readings received, judged. The repairs are begun on a branch of its own from main, kit/t1897-show.
- 2026-12-28T13:05Z t1897-show begins the Show Password repairs on kit/t1897-show from origin/main.
- 2026-12-28T13:14Z Show Password: the repairs are written on kit/t1897-show (338244672). On the question's keyboard: the bar is never told of it, so the dismissal of the popover is the rule there (coordinator's yes). Node tests pass with their faults red. Hosted job gh-52302640798 runs the rest.
- 2026-12-28T13:40Z Show Password: the repairs' own checks pass clean (hosted). The check in the running shell found that the question does not stay open at the bar; told the coordinator, not yet taken further. gh-52306914890 runs the faults.
- 2026-12-28T14:25Z Show Password: both readings received, judged. Branch merged with kit/joint-62 (deb2075c8); hosted job gh-52314728804 runs the checks and the faults.
- 2026-12-28T14:43Z Show Password: head kit/t1897-show 77ac152bf sent for the next joint build. gh-52314728804: core 39/39, node 30/30, types ok, password and wifi-question parts PASS 58 FAIL 0. The bar's half of the shell check waits for T2389; no x86_64, macOS or whole run.
- 2026-12-28T14:43Z Kit coordinator: Show Password is in the 63rd joint build (77ac152bf). In the menu bar the question stays open with T2389.
- 2026-12-28T15:29Z The red line wifi-question.column.again-starts-as-dots: the check looked for the column once while it was on its way out. It now waits for it to go, as a line of its own (kit/t1897-again 94e68cc1f). gh-52322825477: ten rounds, each 6 pass, 0 fail. The old form also passed 10 of 10 there, so the loss was not reproduced.
- 2026-12-28T16:00Z Kit coordinator: on main with the 63rd build (0076a2596). Whole runs of kit and of the compositor green on arm64 but for one known line of a check (T2396); x86_64 runs on main now.
