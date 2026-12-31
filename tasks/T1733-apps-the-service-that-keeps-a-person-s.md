---
id: T1733
title: Apps: the service that keeps a person's answers to an app's permissions
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-29T02:46Z
blocked: The base's half is done. It is switched on together with the desktop version that has the dialog (T1734).
parent: T277
---

## Goal

A person decides once what an app may do, and the system keeps to it.

The owner decided the form in D143 and D196: one dialog at an app's first start, with where the app comes from, whether there is a potential risk, and a switch for every permission it asks for. An update that asks for more shows it again.

The base's half exists as far as Flatpak: every app is held to a list, and what an app gets beyond it stands in a file of its own that only root writes (os/docs/flatpak-ceiling.md). Nothing writes that file yet, so on a released image no app would get anything it asks for.

This is the service that writes it: it is asked when an app starts for the first time or asks for more, keeps the answers for each person, puts them where Flatpak and the portals read them, and lets Settings change them. The dialog itself is drawn by the desktop (Kit).

It is what the notifications, the camera and the microphone of apps wait for.

## Choice

Four choices about the dialog that asks what an app may do.

You decided that an app asks once, in one dialog at its first start. While we designed it, one fact got in the way: an app's package says that it wants your files or notifications, but it never says that it will record sound or use the camera. So the first dialog cannot know.

- a) When do we ask for the microphone and the camera?
Example: a week after you installed a chat app, you press its record button for the first time.
My advice: at that moment, once. The other way is to put them into the first dialog for every app that could, and then most games would ask for a microphone.

- b) When does the dialog warn of a risk?
Example: a chat app that a stranger packaged, not the company that makes it.
My advice: when nobody has confirmed who publishes the app. That is about 1 in 4 of the most used apps. Warning of every app that has both your files and the internet would hit more than half of them, and nobody would read it any more.

- c) Which switches are on when the dialog opens?
Example: a photo editor asks for your files and for notifications.
My advice: on if its maker is confirmed, off if not. The microphone, the camera and the location always start off.

- d) Does an app that asks for nothing show the dialog at all?
Example: a calculator. About 1 in 3 of the most used apps have nothing to switch.
My advice: no, it just opens, unless there is a risk to tell.

Nothing waits for this today: notifications come first, and they need none of the four.

1. All four as advised (Recommended)
2. I answer point by point

Lean: 1

## Answer

- 2026-12-27T13:34Z wrote: a. I don't understand your question. My initial flow was clear: first dialog asks for everything declared in the flatpak manifest that the app requests. That includes mic cam. If not allowed then, they can ask once for that specific permission later on. b. Yes, when nobody confirmed who published. Our own registry flatport will sign apps. c. Yes for recommendation. d. No.

## Thread

- 2026-12-27T13:42Z agent: Your answer is recorded as D443, and your flow stands: the first dialog asks for everything the app declares, microphone and camera included. What was refused can be asked for once more.
  - What I failed to say clearly: today's packages have no word for "microphone". They only say "sound", and a game says the same as a chat app. So this is how I carry your rule out:
  - Apps in our own registry have to say that they record or film. They ask in the first dialog.
  - For well-known apps from elsewhere, such as chat and meeting apps, we keep a list. They ask in the first dialog too.
  - An app that neither says it nor is on the list gets no microphone, and may ask once when it first wants it.
  - If you see it differently, say so here. Nothing of the dialog is built yet.
- 2026-12-27T13:45Z owner: How do you propose extending the flatpak format so that we can separate mic?
- 2026-12-27T13:45Z owner: Are there proposals already in the spec?
- 2026-12-27T13:46Z agent: We don't change the format. A Flatpak package may already carry groups of its own words, and Flatpak skips the ones it does not know. So we add a group of ours, and the package still installs everywhere else.
  - What an app's maker writes, with the option that Flatpak's build tool has for this today:
  - `--socket=pulseaudio` as now: the app wants sound.
  - `--metadata=X-Rouge Permissions=microphone=To record voice messages`: it also records, and why.
  - `--metadata=X-Rouge Permissions=camera=For video calls`: the same for the camera.
  - The text after the word is the reason the first dialog shows (D204). It can be given in several languages.
  - The words only decide what is asked. What keeps the microphone apart is the sound server:
  - On our system "sound" then means playing only.
  - An app gets the microphone from the sound server after the person's yes, and not before. It does not matter what the package says or leaves out, so an app cannot get around it by staying silent.
  - An app from Flathub that says nothing plays sound as before. If it is on our list, the first dialog asks for its microphone. If not, it may ask once when it first records.
  - For our registry, we refuse a package that records and does not say so. The check is a run of the app, since nothing in the package shows it.
  - Flatpak's makers plan a microphone permission of their own, but it does not exist yet. When it comes, we read their word too, and ours goes away over time.
  - The sound server's part is designed and not built. It comes after the first dialog.
- 2026-12-27T13:46Z agent: In Flatpak's own project: ideas, but nothing agreed and nothing built. I looked at their pages today.
  - An "Audio portal" is discussed since October 2023: an app would ask for "microphone" and "speakers" one by one while it runs. The last comment, from February 2026, asks "did this get anywhere?" and has no answer. (github.com/flatpak/xdg-desktop-portal/discussions/1142)
  - A request for "sound, but only playing" is open since January 2025. One comment there suggests permissions named output and input. A maintainer answers that Flatpak cannot do it before the sound server can. (github.com/flatpak/flatpak/issues/6082)
  - A first attempt in code, from 2021, was closed without being taken.
  - So there is no word of theirs that we could use today. The sound server is what everybody waits for, and that is the part we do ourselves: we own both sides on our system.
  - In our own spec: that the microphone must be separate (D143), and that an app may give its reason (D204). The spec names three ways to separate it. The design for this task picks one of them, the rule in the sound server. The words in the package, as I wrote them above, are in that design and not yet in the spec. They go in with the next step, after Kit and Apps have read them.
  - If Flatpak agrees on words later, we read theirs beside ours. If you like, we can also offer them our way once it runs here. That is your call, and not needed for us.
- 2026-12-27T13:49Z owner: Ok. Present me a new task with the choice of approach then.
- 2026-12-27T13:54Z agent: The choice is in your inbox: T2079. One correction to what I wrote above: Flathub's own check refuses extra sections in a package today. So our words work for apps in our registry, and apps from Flathub come from the list.
- 2026-12-27T13:57Z agent: Nothing more to answer here. The first piece is being built; the microphone's words follow your answer in T2079.
- 2026-12-27T13:57Z owner: Good!

## Done when

- [x] A design that answers Q141, (a) to (f), and says how the answers of two people on one computer stay apart; the owner's questions in it are few and plain
- [x] The interface is agreed with Kit (the dialog) and Apps (Settings) before it is built
- [ ] The service writes the answers; Flatpak and the portals keep to them; tried in a VM with three real apps
- [x] Read by both outside readers before it merges

## Log

- 2026-12-26T17:27Z started
- 2026-12-26T17:28Z Read the decisions, the ceiling's page and the notifications proposal. Kit asked, through the coordinator, for a section on what the dialog is given and gives back (T1734): it goes in the design.
- 2026-12-26T17:31Z Finding, to be settled in the design: an app's package names no portal it uses, so the first dialog can only list what the package says; and Flatpak decides which portals an app may call when it starts, so an app that was refused there can never ask 'once more'.
- 2026-12-26T17:40Z The design is written and handed to the coordinator (not in the repository yet). Nothing is built or tried.
  - Answers are kept per person by a small service with a user of its own, not root. Flatpak reads that person's folder.
  - flatpak run itself holds the first start until the answer.
  - The microphone, the camera and the background are in no package's list, so they are asked alone at first use.
  - Counted on Flathub's 200 most used apps: 137 would show the first dialog, with 1 switch in the middle and 3 at most.
  - Four questions for the owner are in it. First piece: notifications, with no change to Flatpak.
- 2026-12-26T17:41Z The design is written, read and accepted.
  - Each person has their own answers, kept by a small service without root. The start of an app waits for the answer.
  - A finding: an app's package does not say that it records sound, uses the camera or runs in the background. The first dialog cannot list these, so they need a question of their own.
  - Counted on the 200 most used apps of Flathub: 137 would show a dialog, with one switch as a rule and three at most.
  - The first piece is notifications, and it starts now. Four questions go to the owner.
- 2026-12-26T17:41Z asked: Four choices about the dialog that asks what an app may do. You decided that an app asks once, in one dialog at its first start. While we designed it, one fact got in the way: an app's package says that it wants your files or notifications, but it never says that it will record sound or use the camera. So the first dialog cannot know. - a) When do we ask for the microphone and the camera? Example: a week after you installed a chat app, you press its record button for the first time. My advice: at that moment, once. The other way is to put them into the first dialog for every app that could, and then most games would ask for a microphone. - b) When does the dialog warn of a risk? Example: a chat app that a stranger packaged, not the company that makes it. My advice: when nobody has confirmed who publishes the app. That is about 1 in 4 of the most used apps. Warning of every app that has both your files and the internet would hit more than half of them, and nobody would read it any more. - c) Which switches are on when the dialog opens? Example: a photo editor asks for your files and for notifications. My advice: on if its maker is confirmed, off if not. The microphone, the camera and the location always start off. - d) Does an app that asks for nothing show the dialog at all? Example: a calculator. About 1 in 3 of the most used apps have nothing to switch. My advice: no, it just opens, unless there is a risk to tell. Nothing waits for this today: notifications come first, and they need none of the four. (1: All four as advised (Recommended); 2: I answer point by point)
- 2026-12-26T17:42Z The design is accepted. The first piece is made smaller: rouge-answers alone (Read, Save), with the desktop's receiver and dialog. The interface comes first, then the service on the branch base/answers.
- 2026-12-26T17:44Z The interface of the first piece is written as a draft: Read, Save and Forget, with the word notifications. The service is being built on base/answers. The answers are tied to the file system of the person's folder, which the kernel names, so a new account with an old number starts with none.
- 2026-12-26T17:48Z Kit and Apps have read the interface, and its fields are fixed now.
  - Read gives a revision, Save can carry it, and a stale switch is answered with Changed.
  - Save gives the new revision back too, so that Settings need not read again after each switch.
  - Forget always raises it. The largest answer is 1 MiB, never cut.
- 2026-12-26T17:48Z The interface of the first piece is read by Kit and Apps and is final. The service is being written; Settings' side is T1743 and T1744, the dialog T1734.
- 2026-12-26T17:57Z For the later change notice (Watch): it also tells of a Forget, so that an open Settings window never shows an answer of an app that was removed meanwhile (asked by Apps, T1743).
- 2026-12-26T18:03Z The service is written and committed on base/answers (not pushed): 22 unit tests pass, and the interface's file, the code and the page say the same.
  - The image part AN1 to AN7 is written too. Next it is tried in a virtual machine of the TEST image, with the real unit, two people signed in and a power cut.
- 2026-12-26T18:18Z Tried in a virtual machine of the TEST image, with the real unit and all its locks: AN1 to AN7 pass.
  - The kernel's UUID of the folder can be read with /home hidden, for two people, for folders opened after the service started, and for one that was closed and opened again while a program still held the first.
  - The access list works on the run folder: nobody else can list a person's folder, or read a file in it by its name.
  - A cut during saves left a whole file (revision 223, the last one answered was 207), and a new account with the removed one's number had no answers.
  - A Read takes 0.4 ms, with 1,000 apps 0.9 ms; a Save 6.5 ms.
- 2026-12-26T18:34Z The second commit is made, on base/answers-apps, from base/joint-2 (neither branch is pushed): rouge-apps has an app's answers forgotten at its removal, at a new install, and at its own start for what is no longer installed.
  - All 108 unit tests of rouge-apps pass, twice. In the virtual machine the units did it too, and an image without rouge-answers works as before.
  - Found on the way: rouge-apps' own unit reads what sources send and could reach the socket of the answers. It is closed to that unit now, tried from inside it.
  - A test of rouge-apps, what_the_person_asks_for_does_not_wait, fails about once in 30 runs, without this change too: its stand-in for the first half can take a word after the service has ended it.
  - Still to come: the two outside readers, the build of the element, and AN1 to AN7 in a run of the workflow.
- 2026-12-26T18:43Z The service that keeps a person's answers is written and read by me: base/answers (532a159e1), and the apps service's part on base/answers-apps (ea05442e5).
  - Seven checks in a machine pass, AN1 to AN7: two people with their own answers, a folder closed and opened again, an account removed and its number given again, a power cut during a save.
  - Both outside readers have it now. Then the element's first build in the cloud, and a joint branch.
- 2026-12-26T19:02Z Both commits are read by the coordinator and by three outside readers. One round of repairs begins, on one branch: base/answers is merged into base/answers-apps, and work goes on there.
- 2026-12-26T19:02Z Three independent readings are in; none found a way to another person's answers or in for a sandboxed app. The review points go back to the task's agent in one round.
  - Both halves, the service and the change in the apps service, become one branch, with a test of the two together.
- 2026-12-26T19:31Z Review points repaired, on one branch (base/answers-apps, local, signed, not pushed).
  - Unit tests of both services, service-check, own-elements and clippy pass.
  - AN1 to AN8 pass in a VM (47 checks), with one hard power cut.
  - The service's memory is measured with every connection in use: a peak of 20 MiB of its 64.
  - Not run yet: the element build, and the same tests in the workflow. Ready for the coordinator's reading.
- 2026-12-26T19:34Z The review points are repaired and the result is read and accepted: one branch now, both services together.
  - What a person's answers are kept for holds when an app is removed, comes anew or goes by the command line; the system's own apps keep theirs. Memory is a third of before. Tests AN1 to AN8, 47 checks, pass on arm64.
  - It is built in the image for the first time now, together with the sleep guard (T090), on base/joint-5.
- 2026-12-26T22:29Z The first piece is on main: the service that keeps each person's answers. Its tests AN1 to AN8 pass in the full run. The next piece is the start of an app that waits for its answer; what the dialog asks is with the owner.
- 2026-12-27T13:34Z answered: a. I don't understand your question. My initial flow was clear: first dialog asks for everything declared in the flatpak manifest that the app requests. That includes mic cam. If not allowed then, they can ask once for that specific permission later on. b. Yes, when nobody confirmed who published. Our own registry flatport will sign apps. c. Yes for recommendation. d. No.
- 2026-12-27T13:42Z checked: A design that answers Q141, (a) to (f), and says how the answers of two people on one computer stay apart; the owner's questions in it are few and plain
- 2026-12-27T13:42Z The owner's answer of 13:34Z is recorded as D443.
  - The first dialog asks for everything the package declares, the microphone and the camera included. A package says it in a word of ours; for well-known apps that do not say it, the system carries a list.
  - The dialog warns when nobody has confirmed the publisher. Switches start on for a confirmed one, except the microphone, the camera and the location. An app that asks for nothing opens without a dialog.
  - Next: the start of an app that waits for its answer (the second step).
- 2026-12-27T13:43Z Begun on D443: the design is brought in line with it, then a first list of apps that record or film, then a draft of what the dialog is given and gives back. No code before Kit has read the draft.
- 2026-12-27T13:54Z The design follows D443 now, and the draft for the dialog (T1734) is with the coordinator, who brings it to Kit. No code yet.
  - A first list of apps that record or film: 35 of the 200 most used on Flathub, judged from what each app is. A line can only add a question, and its switch starts off.
  - Counted with it: 141 of the 200 would show a dialog with switches, 10 one that only tells a risk, 49 none. One switch in the middle, five at most.
  - A start waits only for a question that is on the screen in front of the person. At sign-in, for an agent, behind the lock or with no desktop it goes on or ends within 10 seconds.
  - Next, once Kit has read the draft: the change to Flatpak.
- 2026-12-27T13:55Z The second step is begun on a branch of its own: Flatpak asks for the person's answers at each start and waits when a question is open, up to the point where the question would be shown. Only files and notifications for now.
- 2026-12-27T13:57Z The design follows D443 and is accepted. Flatpak's half and the holding of a start are begun, for the person's folder and notifications.
  - The desktop has the draft of the dialog's words, with four questions.
  - How a package says microphone and camera waits for T2079.
- 2026-12-27T14:01Z Three choices before the code, so that this can land before the desktop's dialog is there.
  - The question is switched on by lines in the image's ceiling: `ask files` and `ask notifications`. Without them Flatpak does exactly what it does today. With them and no dialog, no newly installed app would start.
  - Flatpak reads from the app's metadata which of the two it asks for, and says so when it asks to start. So there is one place that decides it.
  - An answer is tied to one install of the app (its folder's number and birth). So an app that was removed and installed again, by whatever program, never gets an old yes.
- 2026-12-27T14:26Z First dialog, OS side (branch base/first-dialog, nothing pushed yet).
  - rouge-answers keeps which install and build an answer is about, and rouge-apps tells who an app is from: their tests pass (120 in rouge-apps; one of 26 in rouge-answers had a wrong number in the test, corrected).
  - rouge-permissions is written with its tests, not compiled yet. The ceiling lint knows the ask lines and refuses a product ceiling without them, shown red.
  - Next: compile and test the service, then our Flatpak with it in a machine.
- 2026-12-27T14:36Z The TEST image will confirm the tests' own apps itself, in a file that no product image may have. So only tests about the question, or whose app asks for files or notifications, save an answer.
  - rouge-permissions passes its 19 tests, rouge-apps its 120.
  - Waiting for the shared build lock for the machine's trial of our Flatpak; writing the pages meanwhile.
- 2026-12-27T14:59Z First run of our Flatpak, rouge-answers, rouge-permissions and rouge-apps together, in the local machine: 44 of 48 checks of the new part RP pass.
  - Two of the other four were the test's own (the way it links rouge-apps on the build machine, a service file that Flatpak rewrites).
  - One was real, from today's change to the variable: a copy that a running app makes of itself after an update did not start. The portal now says so with an option of its own; the variable has only the value 1.
  - The fourth check (permissions of an app the person said no to, by rouge-apps) waits for the corrected build.
- 2026-12-27T15:03Z Correction to the entry before: the part has 44 checks and 40 passed, not 44 of 48.
- 2026-12-27T15:13Z The whole of it ran in the local machine: all 45 checks of part RP hold, with our Flatpak (patch 0014), rouge-permissions, rouge-answers and rouge-apps.
  - A real fault found and put right: after an update, an app that was still open lost its person's answers for the copies it makes of itself, since Flatpak moves the open build to another folder.
  - The call that an ordinary start pays is 0.7 ms in the middle of 40.
  - Pushed base/first-dialog (switch off) for a full run, run 52128027634. A second pass in the machine then showed a race in the test itself (it counted the questions too early); put right, and it goes up as one more push, which starts the run anew.
- 2026-12-27T15:18Z Pushed again with the test corrected: full run 52128884611 on base/first-dialog (c8afb361e, switch off). Part RP also holds in the local machine with its processors kept busy. The machine is off. Next: the commit with the switch on, base/first-dialog-on, prepared here and pushed only when this run is green.
- 2026-12-27T15:27Z Red in run 52128884611: lint (sources), because settings-notices.toml named neither the LICENSE nor the Cargo.lock of os/services/permissions.
  - The two entries are in the work folder; every one-line check of that job was run there and passes, but the seal test, which needs a Linux machine.
  - Added as asked: what --running-copy means, in os/docs/flatpak-ceiling.md, and a check in RP6 that an app's own words in the portal's call bring it nothing.
  - Prepared, not pushed: base/first-dialog-on, one commit, the TEST image's ceiling with the two ask lines. It is being tried in the local machine.
- 2026-12-27T15:35Z Part RP with the new check passes in the local machine: 46 of 46. The TEST image's new ceiling was tried there too, with the tests' own helper: an app that asks for files does not start before a yes (194), has them after it, and an app that asks nothing starts at once.
  - Two signed commits, not pushed: the notices and the check on base/first-dialog, the switch on base/first-dialog-on.
  - Waiting for run 52128884611 (its image is built, its tests started at 15:33 UTC), then for the twelfth joint branch on main.
- 2026-12-27T15:43Z Both outside readings of the first dialog's branch are started (the change to Flatpak, the new program, the two older services' differences, the tests).
- 2026-12-27T15:52Z Run 52128884611 is still going; two test jobs are red so far, both read.
  - RP4: the check of an app that a system's service starts. The service had no home, and on the image Flatpak ends there before it looks at the app. A fault of the test. The service has a home now, and the check reaches the refusal it is about (no scope for its app). Mended in a commit, 46 of 46 in the local machine, not pushed.
  - NW4 (the computer's networks, T898): right after Leave ends a join, NetworkManager is already joining the network that is kept, and the test wants to see no join. This branch changes nothing there; the evidence is in the run's report.
- 2026-12-27T15:55Z Two more red jobs of run 52128884611 are read, both faults of tests that this branch's change left behind. I had not run these two parts before the push.
  - AN1 to AN5: the test took an app's answer for one word only, and there are two words now. 38 of 38 checks in the local machine after the change (all but the power cut). The slow sign-out in it is the test's own held folder, which a green run leaves out.
  - F14: the script that kills rouge-apps six times put its question without the new field, and got no answer. It answers now, in the local machine.
- 2026-12-27T15:56Z Both outside readers have read the first dialog's branch, and every point is checked in the source.
  - Sixteen repairs, most of them small: the order and the time of waiting questions, calls that are tried again, one text of the question.
  - They are with its agent; then main is merged in and one full run follows.
- 2026-12-27T15:58Z Both outside readings are in and judged. Working on the review points: repaired on the branch, each with a test, before the next push.
- 2026-12-27T16:01Z The 10.3 s sign-out in RT-AN is no service's: AN5 signs a person out while its own program (a sleep) holds their folder, to see both openings at once. The first sign-out of the same start, with nothing held, took 0.35 s. In a green run the power cut that follows takes that start's journal with it, so the slow one is never counted; here the part ended before the cut.
- 2026-12-27T16:08Z Run 52128884611 is read to its end: products, aarch64 and all updates groups are green. Red were five jobs, each explained:
  - lint (sources), accounts short-1 (F14), short-3 (RP4), short-9 (AN): the branch's own tests and notices, repaired in three local commits.
  - integrity network-calls (NW4): NetworkManager was already joining the network again; nothing of this branch.
  - The review points are repaired in the sources, each with a test; the builds wait for a slot of the shared lock.
- 2026-12-27T16:51Z Review points repaired; main is merged in (0013 before 0014), and base/first-dialog is pushed at abbbbd989 for its full run.
  - In the local machine: part RP 56 of 56 checks, part AN 38 of 38 (without the power cut). Unit tests: rouge-permissions 23, rouge-answers 26, rouge-apps 124.
  - Each repair was taken out once, and a test failed for each.
  - The log lines of rouge-answers and rouge-permissions go through rouge_peer::log! (T1988).
  - RT-AN on run 52128884611: main's green run 52119376345 has the same sign-out of 10.3 s, on purpose held by the test's own program. It is left out there only since the power cut follows.
- 2026-12-27T17:06Z accounts-root 52140463431 is red in one test, and not by this branch: space::root::a_request_does_not_wait_for_a_resize_that_nobody_waits_for (space.rs:5984).
  - Main's own run 52137629692 at fc0859799 and base/module-ancestor fail in the same line; base/joint-13 passes it.
  - os/accounts and os/peer are main's here, without a change.
  - The full run 52140463555 goes on; lint (sources) is green.
- 2026-12-27T17:11Z Second look by two outside readers, at the changed parts only: small review points, no third round.
  - The repairs and the merge of main go up in one push after the thirteenth has landed.
- 2026-12-27T17:16Z Eight small review points repaired, each with a unit test that fails without its repair (rouge-permissions: 29 tests). Committed on the branch, not pushed: the full run 52140463555 still goes.
  - rouge-answers follows in a commit of its own: only what was said about an install counts for it. 26 tests.
  - The last push comes with main, once the thirteenth joint branch has landed.
- 2026-12-27T18:02Z Full run 52140463555 of base/first-dialog (abbbbd989), read to its end: all green but G7 in integrity play, which is the crash of Tasks at its start (T1887) and not of this branch. All accounts groups are green, part RP on the image too.
  - Since then on the branch, not pushed: eight review points, rouge-answers' rule for an answer that names no install, and Access.first_start in rouge-apps. In the local machine part RP holds 57 of 57 checks.
  - Waiting for the thirteenth joint branch on main. Then the merge and the last push.
- 2026-12-27T18:21Z Two small pieces for the last push, while it waits for the thirteenth joint branch.
  - Access says which words an app declares (asks, asks_missing): the reading of Flatpak's patch, not a second one. 128 unit tests with the real library.
  - rouge-answers tells that a person's answers have changed: a file for each person in /run/rouge/answers, with the number alone. 30 unit tests; the new checks of part AN (AN9) are next, in the local machine.
- 2026-12-27T18:35Z Both pieces are on base/first-dialog, not pushed yet: 9aa0702bb (Access says which words an app declares) and ada3b3a59 (a file in /run says that a person's answers have changed).
  - Part RP 58 of 58, part AN without the power cut 44 of 44, in the local machine with the real programs.
  - Unit tests: rouge-apps 128 and 3, rouge-answers 30, the account service 314 (79 need root and run in the cloud).
  - Two things outside the service itself: the folder is the base's (rouge/answers-rights.bst), and the account service takes a person's file away at the sign-out and with the account.
  - Waiting for the thirteenth joint branch on main: then the merge and the one push.
- 2026-12-27T18:47Z Main with the thirteenth joint branch is merged into base/first-dialog, and the branch is pushed once: head 83422926c. The full run is 52154778128, the account service's own 52154777946.
  - Before the push: log-lines, service-check, own-elements, notices and the other source checks pass; the unit tests of all four programs pass on the merged tree.
- 2026-12-27T20:14Z Run 52154778128 is still going; accounts-root 52154777946 is green. One red so far, F14, two checks, both from my change.
  - The test asks rouge-apps-rules itself, and that program's own reply has another form since Access says which words an app declares. The program answered as it should each time; the test compared the old form.
  - Repaired in the test alone and tried in the local machine with the real programs. The commit is local; it is not pushed while the run goes on.
- 2026-12-27T20:22Z The full run 52154778128 (head 83422926c) has ended: everything green but F14, the two checks told before.
  - The repair of the test is pushed as aa8235baa, without a new full run. The group short-1, which holds F14, runs again on the same images: 52166164376.
  - Kit, the apps and the desktop read none of the reply that changed its form: it is between two units of the service.
- 2026-12-27T20:42Z base/first-dialog is ready to merge at aa8235baa.
  - F14 passes with all 80 checks in run 52166164376, on the images of the full run 52154778128; everything else in that run is green, and so is accounts-root 52154777946.
  - The coordinator merges it with kit/t2156-apps-access into the fifteenth joint branch, whose full run holds F14 again.
  - base/first-dialog-on, the switch in the TEST image, stays local until the desktop's dialog.
- 2026-12-27T22:26Z The first half is in the fifteenth joint branch, switched off. Nothing to do here until that branch is on main; the second half waits for the look with the owner and for T2079.
- 2026-12-28T00:06Z blocked: The service is accepted and lands with the fifteenth joint branch (its full run is going). The question itself stays switched off until its look is settled (T1734).
- 2026-12-28T01:45Z blocked: The service is on main with the fifteenth joint branch. The question itself stays switched off until its look is settled (T1734) and the owner has answered T2079.
- 2026-12-28T08:47Z unblocked
- 2026-12-28T08:47Z The owner approved the dialog's look on 2026-12-28 (T1734): "Ok. Good. Ship it." T2079 was answered the same day (D450).
  - What is left is switching the question on: the base's half (kept ready on a local branch) lands in the same update as the desktop version that holds Kit's dialog, never one without the other. The eighteenth at the earliest.
  - It is switched on first in the development image. An image for people also waits for the microphone's rule and the base's next release (T2299, T1693).
- 2026-12-28T08:48Z What the base's switch needs from the desktop is agreed.
  - The desktop's half is in an image when `/usr/share/rouge/shell.d/shell.shell` has a line that begins with `questions = `. The switch is refused without it, so that no image asks with nobody to answer.
  - An app that comes back by itself after a restart is never asked about: it is started with ROUGE_START_WITHOUT_QUESTIONS=1, and stays closed if something is still open.
  - One small gap: an app that the message bus starts at such a return does not get that word, and its dialog would show. It asks nothing it was not going to ask, so it holds nothing up.
- 2026-12-28T10:42Z Nothing in work here: my part is done, and the switch-on waits for the desktop's dialog. The work goes on in T2299.
- 2026-12-28T11:36Z checked: The interface is agreed with Kit (the dialog) and Apps (Settings) before it is built
- 2026-12-28T11:36Z blocked: The base's half is done. It is switched on together with the desktop version that has the dialog (T1734).
- 2026-12-28T15:13Z started
- 2026-12-28T15:26Z The switch is on a new branch from the nineteenth joint branch, for the TEST image only.
  - Every test that starts an app was read again: G36's app with the menu now asks for nothing, and its namesake counts as confirmed.
  - A trial of the question on the real desktop is written as integrity G38: launcher, dock, the desktop's program killed, an app used before, the way back, and an app that comes back by itself. It has not run yet.
- 2026-12-28T15:29Z The switch and its trial G38 are two local commits, for the coordinator to read before the push.
  - The source checks pass, and G38's flow was rehearsed against a small model: green with the question, red without it, red when a start hangs. Nothing has run on an image yet.
- 2026-12-28T15:30Z The switch for the development image and its test are read. Next: its run on an image. It joins tonight's last image only if that run is green.
- 2026-12-28T15:35Z The switch is pushed on its work branch, and its image run has started (run 52326529768).
  - G38's own steps are to be tried first on an image without the switch, where they have to be red. No finished image has the desktop with the dock yet, so this waits for the nineteenth joint branch's.
- 2026-12-28T15:40Z Corrected: the gap noted at 08:48Z does not exist in the desktop's own starts.
  - The desktop never starts a Flatpak app through the message bus. Flatpak marks each entry it exports, and since 2026-12-23 the desktop starts a marked app by its line only. So an app that comes back at a session's return is told not to ask.
  - That was read in the code of both sides. G38 tries it on a running machine.
  - What is left is an app that another program calls on the bus. T2422's second half needs no change of code in the desktop.
- 2026-12-28T15:43Z G38 runs on two finished images without the switch: the eighteenth joint branch's (run 52327619262) and the nineteenth's, which has the dock (run 52328889819).
  - Its next version also tries the case corrected at 15:40Z: the app that comes back then says that the bus can start it. The two runs under way do not have that yet.
- 2026-12-28T15:53Z G38's first try stopped in its own setup, before any app was opened: the test installed its apps without the folders that a person's session names. It says nothing about the switch.
  - The setup is repaired and is being read. The try on the nineteenth joint branch's image was stopped, since it had the same fault, and starts again with the repair.
- 2026-12-28T15:54Z G38's repaired setup is read. It runs now on the nineteenth joint branch's image, which has no switch (run 52330672001).
- 2026-12-28T16:17Z G38 on the nineteenth joint branch's image, which has no switch, ran to its end (run 52330672001, 553 s). It is red, as it has to be.
  - All 19 red checks are red because no question comes. The 6 that need no question are green: an app used before keeps its data and its files, an app with an answer comes back by itself, and the way back works.
  - "The second start asks nothing" is red by its count of starts. Without the switch the app really starts when it comes back after the restart, so it has one start more than with it.
  - Next: the same test on the image with the switch, as soon as that image is there (run 52326529768).
- 2026-12-28T16:27Z The image with the switch is built (run 52326529768). G38 runs on it now (run 52336802490).
- 2026-12-28T16:52Z G38 on the image with the switch (run 52336802490) ran to its end: the question comes, from the launcher and from the dock, and it works.
  - Seen there: Don't Open leaves nothing running. Open and Return open the app in front. The second start asks nothing. An app used before keeps its data and its files. After a restart nobody is asked.
  - With the desktop's program ended while the question stood, the question came back, and Open opened the app.
  - The run is still red, by a fault of the test: its apps had no name where the question reads it, so the question showed their ids and the test did not know them. They have a name now, and the test runs again (run 52341248499).
- 2026-12-28T16:59Z The image run of the switch (52326529768) is read, each red row by itself.
  - Seven rows of the accounts tests are red because of the switch: F2, F4, F14, F17, F18, F23 and F29. In each the system does what it should; the test expected an app to have the person's files without an answer.
  - Their repair is written and is to be read. It has not run on an image yet.
  - Not the switch's: G3 (the dock's space, T2434), two points of G7 (repaired on the next branch), and the service test SV-after, which fails the same way in a run without the switch (52317993045).
- 2026-12-28T17:00Z The repair of the seven rows is read, and the accounts tests run with it on the image with the switch (run 52342506635).
  - The switch goes in with the twenty-second joint branch, not the twenty-first. It then needs: G38 green (run 52341248499), those seven rows green, and one merge of the joint branch with the repairs of G3, G7 and the service test.
- 2026-12-28T17:11Z G38, the trial of the first-start question, is green on the image with the switch (run 52341248499): all 25 rows, 215 s.
  - Launcher and dock: Open opens the app in front, Don't Open leaves nothing running, a second start asks nothing.
  - With the desktop's program ended while the question stands, the question came back in 0.8 s and Open opened the app.
  - An app used before the switch is asked about at its first start by hand and keeps its data and files; after a restart its own return asks nobody.
  - The accounts tests on the same image (run 52342506635) are still running.
- 2026-12-28T17:14Z The question before an app's first start works on an image: all 25 rows of its test are green (52341248499), also after the desktop's program was ended in the middle of it.
- 2026-12-28T17:28Z The accounts tests on the image with the switch ended (run 52342506635): 225 rows pass, 2 are only recorded, 2 are red.
  - F2, F4, F17, F18, F23 and F29 are green after their repair.
  - F14 is red in one of its 83 checks: the kept example of Look was wrong, the system's answer is right. Look tells of an app before anybody was asked, so the person's files are not in it. The example is repaired and waits for its reading; F14 then runs once more.
  - SV-after is red by the known Bluetooth cause; its repair comes with the merge.
- 2026-12-28T17:28Z The repaired example of Look is read; F14 is judged by the base run after the merge.
  - Added to the same change: Look says what the first start will ask (asks), as Access does, so the App Store can say it before an install.
- 2026-12-28T17:28Z The accounts tests on the image: all rows of this task are green but one, and that one was a wrong example in the test (repaired). The store will be told before an install what an app is going to ask about, so that it does not call it refused.
- 2026-12-28T17:52Z Look says what an app's first start will ask (asks, asks_missing), so that the App Store can say it before an install; the change is local and waits for its reading.
  - On an image that asks about nothing it is empty.
  - F14 has an app that asks for the person's files, which are asked about, and for the whole session bus, which is refused.
  - The service's unit tests: 141 pass. Kit's reader has to read the new field in the same merge, or its test against the interface file is red.
- 2026-12-28T17:53Z The change to Look is read. Kit's reader comes as a commit of its own in the same joint branch.
  - Next: the merge with main, once the twentieth joint branch is there.
- 2026-12-28T18:42Z Ready, and waits for one thing: tonight's landing on main (its full run ends at about 19:20Z). This piece is merged onto that and gets its own run then.
- 2026-12-28T19:19Z Merged main (the eighteenth to twenty-first) into the switch's branch, not pushed: no conflict, 17 files changed on both sides.
  - A new test on main (F31) starts two stand-in apps from the tests' source. With the switch they would have met the question of an app that nobody confirmed; two lines in the TEST image's list of confirmed apps repair that.
  - The sentence on when the question has the keyboard is in os/docs/flatpak-ceiling.md.
  - The source checks and the service's tests run on the merged code now.
- 2026-12-28T19:22Z On the merged code: source checks 37 passed, 0 failed (4 need Linux); the service's tests 168 passed, 0 failed.
  - Kit's test of the interface file is red until T2441's reader is beside it, and green with it. It is not in Kit's sixty-fifth as pushed.
  - Not run on an image yet: that is the twenty-second's run.
- 2026-12-28T20:23Z In the twenty-second joint branch, whose full run is 52378108775 since 20:22Z. Its rows are read when that run's tests have ended.
- 2026-12-29T00:02Z checked: Read by both outside readers before it merges
- 2026-12-29T00:02Z On main (463cddb27f, full run 52404729987). The question at an app's first start is switched on in the development image. Read by both outside readers, twice. Left: three real apps in a VM.
- 2026-12-29T02:46Z On the test PC, with the twenty-second image: the question came before the first start of Firefox and of Chromium, both from the store. After Don't Open nothing started and nothing was kept; after Open with one switch on, the app started and the answer was kept.
  - Firefox was first said to be of a publisher who is not confirmed, though its source confirms it. The list of the source there was from 2026-12-23, fetched by an older image, and one whose origin is not known is not read. After the store's own fetch the service says that it is confirmed. A computer that is set up with this image has no such list.
