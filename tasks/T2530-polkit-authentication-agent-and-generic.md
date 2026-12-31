---
id: T2530
title: Polkit: authentication agent and generic auth_self policy for sandboxed Flatpaks
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-30T04:16Z
priority: high
---

## Goal

Owner, 2026-12-28 (via flatpak-coordinator #18104): ensure Rouge OS supports OS-native user reauthentication for sandboxed Flatpak apps such as browsers and password managers.

Sandboxed Flatpak apps run with PR_SET_NO_NEW_PRIVS (blocking setuid PAM helpers) and cannot install root .policy files into /usr/share/polkit-1/actions/. Instead, they call org.freedesktop.PolicyKit1 over the system bus to trigger an OS-native password or biometric prompt without ever seeing the user's secret.

Provide:
- Full Polkit support (polkitd plus Rouge's own Polkit Authentication Agent wired to password / Touch ID / fingerprint via PAM, coordinated with Kit for the prompt surface).
- A default OS-provided Polkit policy / generic auth_self action that sandboxed Flatpak apps can call, plus evaluation of standard .policy actions for known high-demand apps (such as dev.ardia.linux.reauthenticate and 1Password's Polkit action ID) where apps require fixed action names.

## Choice

Which apps may ask the computer to check that it is really you?

Some apps want to be sure that you are the one at the keyboard before they show something secret. A password manager does it before it opens, a browser before it shows a saved password. You said on 28 December that sandboxed apps should be able to do this with the computer's own password prompt.

**How it is today:** they cannot. A password manager has to ask for its own long password every time.

**Settled in any case:**

- The app asks, and the computer shows its own prompt. You type your account's password there. The app never sees it and is told only yes or no.
- A yes counts once. The next time, the app has to ask again. It gives the app no right to change anything on the computer.
- The prompt says which app asked. That name comes from the computer. Where we do not know the app, the prompt shows the app's own name and says that it is only the app's word.
- After a no, the same app has to wait 5 seconds before it can ask again, and a minute after three times no.
- A fingerprint comes later, once the computer can read one.

**What you decide** is who may bring up that prompt:

a) Every app. It works in any app as soon as it is installed. The other side: any app, also a bad one, can make the prompt appear when it likes, and you may get used to typing your password when an app wants it.

b) Only apps on a list that we keep, for example 1Password. You see the prompt less often, and only from apps that we have looked at. The other side: in every other app the feature does not work until we add it with an update of the system, which can take weeks.

c) Every app, but you are asked once for each, when you open it for the first time, and can change it later. You keep the say. The other side: one more question for each such app, before you have seen what the app wants it for.

**An example:** you install a password manager that we have never heard of. With a) it opens with your account's password. With b) you type its own long password until we have added it. With c) it is as with a), if you said yes at its first start.

I lean to a). A yes is worth little to a bad app, since it counts once and opens nothing on the computer, and with b) small apps would always come last. If you would rather see this prompt seldom, b) is the better choice. It costs us about the same to build.

1. Every app may ask
2. Only apps on a list that we keep
3. Every app, after a yes at its first start

Lean: 1

## Answer

- 2026-12-29T06:43Z option 3: Every app, after a yes at its first start; This is a portal in the appstream right? In which case, it can be part of standard permissions? And we default it to on? If it's too annoying after some use we can always move to A instead later.

## Done when

- [ ] polkitd and Rouge's Polkit Authentication Agent prompt for password or biometric reauthentication through PAM when a sandboxed Flatpak calls org.freedesktop.PolicyKit1
- [ ] A default OS-provided generic auth_self Polkit policy is shipped and verified from inside a sandboxed Flatpak (with PR_SET_NO_NEW_PRIVS)
- [ ] Fixed Polkit action IDs needed by high-demand Flatpaks (such as Ardia and 1Password) are evaluated and supported cleanly
- [ ] Security review confirms sandboxed callers never see secrets and cannot escalate beyond self-authentication

## Log

- 2026-12-29T04:09Z Verified exact Polkit action IDs from flatpak-coordinator (#18107):
  - 1Password 8.12.50 removed its legacy setuid helper and calls org.freedesktop.PolicyKit1 directly (EnumerateActions + CheckAuthorization) without probing /usr/share/polkit-1/actions/ on disk:
  - com.1password.1Password.unlock (auth_self)
  - com.1password.1Password.authorizeCLI (auth_self + org.freedesktop.policykit.owner)
  - com.1password.1Password.authorizeSshAgent (auth_self + org.freedesktop.policykit.owner)
  - Ardia's action ID: dev.ardia.linux.reauthenticate (auth_self).
  - Both Flatpaks already grant --system-talk-name=org.freedesktop.PolicyKit1.
- 2026-12-29T04:17Z started
- 2026-12-29T04:44Z assigned: t2530-reauth
- 2026-12-29T04:47Z A design page is being written: who asks, who checks, what the person reads. Nothing is built.
- 2026-12-29T04:48Z assigned: os-coordinator
- 2026-12-29T04:48Z The design page is read and accepted by the coordinator. Nothing is built yet.
  - The desktop shows the prompt, the same as the administrator's question (T878). The account service checks the password. The app is told only yes or no.
  - A yes means only that it is this person, for this one call. It gives no right on the system.
  - The names that apps may use are one list in the image. A new name is added by a reviewed change; one that needs more than the person's own password is the owner's to decide.
  - The desktop's half is with Kit as a proposal. Which apps may ask is a question for the owner.
- 2026-12-29T04:49Z t2530-list: trial of the yes to polkit, then the list and its build check, on base/reauth-list
- 2026-12-29T04:49Z asked: Which apps may ask the computer to check that it is really you? Some apps want to be sure that you are the one at the keyboard before they show something secret. A password manager does it before it opens, a browser before it shows a saved password. You said on 28 December that sandboxed apps should be able to do this with the computer's own password prompt. **How it is today:** they cannot. A password manager has to ask for its own long password every time. **Settled in any case:** - The app asks, and the computer shows its own prompt. You type your account's password there. The app never sees it and is told only yes or no. - A yes counts once. The next time, the app has to ask again. It gives the app no right to change anything on the computer. - The prompt says which app asked. That name comes from the computer. Where we do not know the app, the prompt shows the app's own name and says that it is only the app's word. - After a no, the same app has to wait 5 seconds before it can ask again, and a minute after three times no. - A fingerprint comes later, once the computer can read one. **What you decide** is who may bring up that prompt: a) Every app. It works in any app as soon as it is installed. The other side: any app, also a bad one, can make the prompt appear when it likes, and you may get used to typing your password when an app wants it. b) Only apps on a list that we keep, for example 1Password. You see the prompt less often, and only from apps that we have looked at. The other side: in every other app the feature does not work until we add it with an update of the system, which can take weeks. c) Every app, but you are asked once for each, when you open it for the first time, and can change it later. You keep the say. The other side: one more question for each such app, before you have seen what the app wants it for. **An example:** you install a password manager that we have never heard of. With a) it opens with your account's password. With b) you type its own long password until we have added it. With c) it is as with a), if you said yes at its first start. I lean to a). A yes is worth little to a bad app, since it counts once and opens nothing on the computer, and with b) small apps would always come last. If you would rather see this prompt seldom, b) is the better choice. It costs us about the same to build. (1: Every app may ask; 2: Only apps on a list that we keep; 3: Every app, after a yes at its first start)
- 2026-12-29T04:49Z The desktop's coordinator read the design. It fits but for one point, answered by message: the account service and not the compositor should be the one that polkit asks.
- 2026-12-29T05:14Z Tried on polkit 128: a root service outside a login session cannot be polkit's agent; the yes carries the person's uid.
  - Two other forms were tried and compared in the design; the coordinator decides. Nothing is built.
- 2026-12-29T05:15Z The trial with polkit is done (in a container, not on an image), and the form is decided.
  - A small program of the system, one for each signed-in person, passes polkit's question to the account service. The service checks the password and gives the answer.
  - The other form, a program that runs as the person, is left out: the account service could not be sure what is being asked.
  - Next: the list of names with its build check. The rest waits for T878.
- 2026-12-29T05:33Z Piece 1 committed on base/reauth-list, not pushed: the list of names, the polkit file made from it, the build check with its planted faults, and an image test row (not run on a machine). Nothing answers the questions yet.
- 2026-12-29T05:36Z The list of names is built and read by the coordinator: five names, the polkit file made from the list, a check that refuses anything wider, and a row for the image test.
  - 33 planted faults were all refused. It goes into the twenty-fifth image. Nothing answers these questions yet.
- 2026-12-29T05:42Z priority: high
- 2026-12-29T06:43Z answered: option 3 (Every app, after a yes at its first start); This is a portal in the appstream right? In which case, it can be part of standard permissions? And we default it to on? If it's too annoying after some use we can always move to A instead later.
- 2026-12-29T06:46Z The owner chose: every app may ask, as one of the ordinary permissions in the dialog at its first start, with the switch on. Written as D475.
  - It is no portal, and the store's description file does not hold it. But an app has to declare in its package that it talks to polkit, so the dialog can list it before the app runs.
  - Next: the base's half, so that a no is really a no.
- 2026-12-29T07:04Z Base half of the permission is written on base/reauth-permission (not pushed): the word reauthentication, the narrowed bus rules in our Flatpak. Proxy tried against a real polkit: only the asking calls pass. Flatpak builds; unit tests pass for the two services. A real run is being set up.
- 2026-12-29T07:25Z The permission's base half is committed locally (0a2a0dad99, not pushed). A real run of the patched Flatpak with a real polkit: after a yes an app can ask and nothing else; after a no it cannot reach polkit; a running app keeps what it started with. No shipped ceiling asks yet: the dialog must know the word first.
- 2026-12-29T07:38Z The permission is built and read by the coordinator: an app that declares it gets one more line in the first dialog, switched on for every app.
  - After a yes it can ask whether it is you and nothing else of that service; after a no it cannot reach it.
  - Tests on the elements pass, and it was tried with the real programs in a container. Not run on an image yet: it goes into image 26.
  - The dialog and Settings need the new word first (Kit), then the image switches it on. Left after that: the prompt itself.
- 2026-12-29T19:15Z Base half of the question itself is being written on base/is-it-you: polkit's agent, the list, the question with the person's own password. Switched on in the test image alone.
- 2026-12-29T19:39Z Base half of the question is on base/is-it-you: unit tests of the new parts pass. It has not run on an image yet, and is switched on in the test image alone.
- 2026-12-29T19:40Z Coordinator: the base's half stands on base/is-it-you (73da2a2c0a): the program that asks the desktop, and the yes given to the system's rights service.
  - It has only run in tests of its own, never on an image. That row comes next, then both outside readings.
  - Decided: an administrator's question ends an app's standing question. A no given later in Settings counts for the very next question.
- 2026-12-29T20:05Z The base half is being built as the image builds it and checked by the linter, on a hosted runner; the image test row is written and not yet run.
- 2026-12-29T20:26Z The base half builds as the image builds it, and the linter passes. First image run: the agent stands and the app may ask, but the account service does not take the app as the caller yet; looking into it.
- 2026-12-29T20:40Z Found on the image: polkit names the app's bus proxy as the caller, which the account service did not take as the app. Repaired; a second image run is going.
- 2026-12-29T20:52Z The image test row is green on a test image: a sandboxed app asks, the person's desktop (a stand-in) is asked, and yes, no, a wrong password and a vanished app end as they should. Checking next that it fails with the switch off.
- 2026-12-29T21:16Z The image row passes on the branch's last state, and fails with the repair or the switch taken out. Not yet seen with a real desktop or a built image of the branch; the outside readings are still to come.
- 2026-12-29T21:16Z Coordinator: on a test image, an app in its sandbox asked whether it is really the person, the desktop's stand-in was asked, and the app heard yes or no (test G49, hosted, x86_64). A wrong password, an app that goes away, a restart of polkit and a sign-out were tried too.
  - Next: an administrator's question goes before an app's, and a later no in Settings counts at once. Then both outside readings. The real prompt is Kit's and comes with its 77th.
- 2026-12-29T21:22Z Base half: review points repaired in how the account service reads the app's bus proxy; crate tests pass. Next: the order of the two questions, then the answer read at each question.
- 2026-12-29T21:41Z Base half: review points repaired; an administrator's question now comes before an app's, a later no counts at once, and polkit's helper is left to the test image. Unit tests pass; the image row is running on a hosted runner.
- 2026-12-29T21:59Z Base half on base/is-it-you: the image row with the new checks is green on a test image (hosted), and red without the changes. Next: the two outside readings.
- 2026-12-29T22:10Z Coordinator: the second round of outside readings is judged. No way to a yes without the person's password was found; one reader looked at correctness only. The review points, mostly on restarts, signing out and many questions at once, are being repaired.
- 2026-12-29T22:12Z Repair round started: the review points of the second reading, on base/is-it-you.
- 2026-12-29T22:28Z Review points repaired on the branch; new unit tests seen red then green. Next: the whole crates' tests, then the image rows on a hosted runner.
- 2026-12-29T22:54Z Coordinator: the repairs after the second reading are read and accepted. What is left is their image run; it lands with image 31 if that is green.
- 2026-12-29T23:09Z Image rows: G16 passed; one row on who registers an agent was red (rule read in the wrong order), repaired; second run gh-52634007299.
- 2026-12-29T23:34Z Added: an image row with the real desktop, which does not know the question yet (run gh-52637846258).
- 2026-12-29T23:38Z The rule on who registers an agent was dropped by the bus (it lacked an interface): repaired and tried on a private bus; new full run gh-52638483882.
- 2026-12-30T00:05Z G16 passes with the rule in force. One fault of the new real-desktop row itself repaired; rerun gh-52642547013.
- 2026-12-30T01:04Z Real-desktop rows of G49 now require the administrator's question to be shown, answered, cancelled and locked away (commit pushed). Waiting for the x86_64 TEST image of run 52635974972; one look every 4 minutes.
- 2026-12-30T02:08Z Review points repaired (base/is-it-you, 23b2d1b37b). On image 30's own desktop G49 passes: the app gets a plain no, and the administrator's question is shown, answered by the right password, cancelled and locked away (gh-52658044382).
- 2026-12-30T02:10Z Coordinator: seen in pictures on image 30's own desktop. The question "Restart the Computer?" is shown with the administrator's name and a password field; the right password goes through, Escape and locking the screen end it with a no, and an app's own question gets a plain no.
  - Test G49 passes there with nothing red. It lands with image 31, switched on in the test image alone.
  - Not tried yet: a wrong password on the real desktop, the Cancel button, arm64.
- 2026-12-30T04:16Z The pace of an app's questions is already limited (5 s after one that is taken back); a test now holds it (base/is-it-you-pace). No program change.
