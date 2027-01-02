---
id: T3203
title: Desktop: what is shown when an app that needs the computer's commands is not linked
status: in-progress
owner: t3203-needs-link
area: kit
created: 2027-01-02
updated: 2027-01-02T11:13Z
waiting: the owner
parent: T2980
preview: canvas kit/t3203-needs-link: Desktop/Questions/An app that needs an environment; Desktop/Questions/An app that needs an environment, more states
---

## Goal

An app that cannot work without running commands on the computer says so as it is opened, and offers the way on.

The owner's rule (D585, answering T2980): with Developer Mode on such an app can be installed, and it opens only once it is linked. Without the mode it does not open.

- The system refuses the start with an answer of its own (T3202), and the desktop turns that into a question or a message
- With the mode on: the dialog that links the app
- With the mode off: a message that an administrator can turn it on

Waits for the form of the answer, which the base system sends first.

## Thread

- 2027-01-02T08:07Z agent, iteration 1: What you see when you open an app that cannot work without running commands on the computer, and it is not linked to a dev environment yet.
  - Developer Mode is on: a question to link it. Say yes and the app opens, with the file or project you had opened. With several environments you choose one.
  - No environment yet, or it is still being set up: the card says so and opens Settings at that page. The app does not wait; open it again when the environment is ready.
  - Developer Mode is off: a message that an administrator can turn it on in Settings. An administrator gets a button that goes there.
  - Don't Open keeps nothing: the next time you open the app, it asks again.
  - The first entry has the four main cards, the second the rarer ones. The app and the environments are made up, and the buttons do nothing here.
  - Your turn: are the words and the cards right?
- 2027-01-02T10:22Z agent, iteration 2: The card now also offers an environment that is not downloaded yet, so nobody is sent to Settings for it. Close the preview and open it again, second entry, “more states”.
  - Press Link and the app opens right away. The download starts by itself, and the app's commands wait for it.
  - The card says so before you press: not downloaded yet, still downloading, or the last try failed and is made again.
  - On a metered connection it also says that the download uses data.
  - The card “None is ready yet” is gone. All others are as before.
  - Your turn: are the words and the cards right? And is it too much text? (my pick: on these longer cards, leave out “It opens once it is linked to one.”)

## Done when

- [ ] An app that needs the computer's commands and is not linked, started from the Dock, the launcher, a file or a link, brings up the question to link it, and opens once that is answered with yes
- [ ] Without Developer Mode the message says plainly what is missing and who can turn it on
- [ ] An app that works without the commands opens as always, with nothing in between
- [ ] Checked on both processors with the service's own examples, and looked at on an image

## Log

- 2027-01-02T07:43Z blocked: The form of the refused start, from the base system (T3202).
- 2027-01-02T07:49Z unblocked
- 2027-01-02T07:49Z The form came (T3202): the start is held while the question stands and then goes on by itself, with the same file or link. Two new kinds of question, one to link the app and one that says Developer Mode is off.
  - It fits today's question cards. Four cases sent back: no environment yet, the mode changed meanwhile, linked elsewhere meanwhile, and never two questions for one app.
  - To be built against the base system's examples, for the same image.
- 2027-01-02T07:51Z The base system settled the four cases as asked (T3202). Building starts on kit/t3203-needs-link: the dialog that links the app, the one for when there is no dev environment yet, and the message when Developer Mode is off.
- 2027-01-02T07:53Z started
- 2027-01-02T07:53Z Read the form, the two flows and the system client. Plan: the start's question stays in the system question's own flow (same press rules), which gets the environments and links before it answers; the card is the link dialog's with more stages; the link dialog's flow is only told about a link made here.
- 2027-01-02T07:56Z Apps needs the same way into Settings (T3201): the Account page, where Developer Mode is, becomes a page that an app may open by a link. It is made here, as a commit of its own.
- 2027-01-02T07:57Z The cards are drawn, light and dark, and the words sent to the kit coordinator. Two commits of their own: a link to Settings' Account page, and one to its Environments page, which Settings now follows. Unit tests and the desktop check next.
- 2027-01-02T07:59Z preview: canvas kit/t3203-needs-link: Desktop/Questions/An app that needs an environment; Desktop/Questions/An app that needs an environment, more states
- 2027-01-02T07:59Z Pushed kit/t3203-needs-link (head 7a918aaad3) and set the preview with both entries. The environment's name is quoted; an administrator reads 'You can turn it on in Settings.' and has Open Settings; Settings follows the Account link. Unit tests pass. The desktop check and hosted runs next.
- 2027-01-02T07:59Z The cards are drawn and looked at, light and dark: linking the app, no environment yet, Developer Mode off. The owner sees them as soon as the preview is ready. Settings can now be opened at Account and at Environments by a link, as Apps agreed.
- 2027-01-02T08:01Z The desktop check (part needs-link) is written and pushed; waiting for its first hosted run. Translations next.
- 2027-01-02T08:07Z Head 09237fcf9a: the desktop check part needs-link and draft translations are pushed. The preview's macOS module is in place. Waiting for the hosted run.
- 2027-01-02T08:43Z Hosted run 53269551801 on head 09237fcf9a passed on arm64 (all jobs; needs-link 10 of 10, link-question 25 of 25). Without the desktop change the same parts fail on a hosted runner, and 16 new unit tests fail. Starting the x86_64 run.
- 2027-01-02T09:02Z The owner asked on 2027-01-02, for the dialog of T2891: "Dialog could be a bit bigger, so that it doesn't feel too cramped." The card for linking is its sister: it takes the same width and padding once Apps has them, for the next round here.
- 2027-01-02T09:29Z x86_64: a short hosted job passed but judged nothing (no compositor on that runner without a CI run). Waiting for the x86_64 jobs of run 53273810043, which build the compositor.
- 2027-01-02T10:05Z Delegated part finished at 09237fcf9a.
  - Run 53273810043, both processors: needs-link 10 of 10, link-question 23 of 23, questions 73 of 73 on x86_64 (arm64 passed in runs 53269551801 and 53273810043).
  - One x86_64 job failed, behaviour-10: apps/terminal terminal-keys, the app exited while a window closed. The change does not touch the terminal; T3165 logs the same kind of failure on another run.
  - Waiting: the owner's look at the cards, and the base system's examples.
- 2027-01-02T10:07Z The cards are built and pass on both processors (needs-link 10 of 10, link-question, questions; runs 53269551801 and 53273810043), head 09237fcf9a. Not landed.
  - The owner has the design: nothing of the cards lands before the answer.
  - The links to Settings' Account and Environments pages stand alone and go into desktop 100.
  - One repair goes with it: a press that is still being judged when a question's content changes is dropped. Our service never changes a question once it stands, so nobody can meet this today.
  - Asked Apps: whether an environment that still waits for its image can leave a person stuck.
  - To come from the base system: the service's two new questions. Not tried on an image.
- 2027-01-02T10:08Z Commit ca51ea7654: an answer is made from the card as it was pressed, and a press that the compositor has not judged is dropped when the question's content changes (the service does not do that today). New unit test seen to fail before; 141 unit tests and tsc pass. No hosted run: it comes with the join.
- 2027-01-02T10:08Z Read by the coordinator: ca51ea7654 drops a press that was not judged yet when the question changes, and makes the answer from what the card showed when it was pressed. 141 unit tests pass; the run on Linux comes with the join.
- 2027-01-02T10:12Z Settled with Apps: an environment that is not downloaded yet can be linked, and the app's first command downloads it. So the card offers it and says that it is downloaded first, instead of sending the person to Settings, where there is nothing to press. Being built; the owner sees the added words. Asked of the base system: whether one whose download failed is tried again.
- 2027-01-02T10:12Z From the base system, read in its code: a link holds at once, and the app opens while its commands wait for the download. One that failed is tried again. So every environment is offered, and the card starts the download itself after the link, so that Settings can show how far it is.
- 2027-01-02T10:22Z Commit 41d729aed3, after the base system's answer: every environment is offered, a ready one chosen at first; the card says when the chosen one is not there yet; after the link its download is started (Fetch).
  - Unit tests 158 pass, tsc clean; the new ones fail on the code before. Hosted arm64: needs-link 14 of 14, link-question and questions pass; needs-link fails with the sources before. x86_64 waits for the join.
  - Stills of the changed cards are for the owner to see.
- 2027-01-02T10:22Z Correction to the last entry: needs-link is 13 of 13, not 14.
- 2027-01-02T11:13Z On the virtual Mac (arm64, keys image): a linked app's first host command with its environment's image not there. While the command's own download goes on, List keeps saying waiting (metered line, 30 s) or failed (no_network, after the registry was unreachable then back, 20 s), then ready; from fetching it follows fetching to ready. Blocked registry: the command ends 126 after 8 s, setup failed no_network.
