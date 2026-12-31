---
id: T2658
title: Links: the question that opens an app from a web page
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-31T10:47Z
parent: T2596
preview: canvas kit/t2658-open-with: Open With: a file and a link; Open With: a file; Open With: a file, when it comes up; Open With: a link, several apps; Open With: a link, one app; Open With: a link, two or three buttons; Open With: long names, twelve apps; Open With: one cannot be chosen
priority: high
---

## Goal

When a web page wants to open an app, such as after signing in, the desktop asks the person once for that kind of link. This is the look of that question, for one app and for several, designed with the owner.

## Choice

When a web page wants to open an app that came from Flatport, should the system ask you the first time?

When you meet it: you sign in to an app, and it sends you to a web page to do so. At the end the page opens a special link that brings you back to the app and carries your sign-in. Each app says for itself which of these links it opens.

You said: if only one app fits and its link is verified by our repository or by Flatport, open it with no question. Then I looked at what Flatport checks, and it does not verify this.

- Flatport does not check that a link belongs to the app. It only refuses a second app that claims the same link, and only as far as it sees that in its own folders.
- So an app from Flatport could claim the sign-in link of a service it has nothing to do with. If it is the only app on your computer that fits, it would get your sign-in.

Not in question: apps that come with the system open with no question, and apps from our own repository will too, since we check their links ourselves.

If we ask: you see which app is about to open and press once, at its first sign-in. That app is never asked about again. If Flatport starts to check links, the question goes away.

If we trust Flatport: you never see a question when only one app fits, and the risk above stays.

I would ask once.

1. Ask once for each Flatport app, until Flatport really checks the links
2. Trust Flatport as it is: its apps open at once when only one fits

Lean: 1

## Answer

- 2026-12-31T10:39Z option 1: Ask once for each Flatport app, until Flatport really checks the links; Ok a few different this, and please relay the relevant parts to the flatpak agent. We have: schemes + universal links. Flatport should support both. Schemes should be declared in manifest (no runtime decision), but two apps can have the same scheme. Schemes should be used for standards like mailto. Universal links declare a domain that belongs to the app. No two apps can declare the same universal link, and universal links need to be verified (same as Apple/Google do) for ownership. Let's have the universal link spec in my inbox to decide on the exact format before implementation. So for schemes, we do ask the first time when we don't already have a default app, even if there's only one app. It's for verified universal links that we won't even ask.

## Thread

- 2026-12-29T22:27Z agent, iteration 1: In "twelve apps" the list now scrolls inside its own box and ends with the same space above the buttons as the shorter lists.
- 2026-12-30T22:33Z owner: Why don't we re-use the open with dialog that we already have? We could move that dialog to be in the desktop rather than the files app maybe? (And maybe the files app and desktop should be merged?)
  - Also, if you already have a default browser, I don't think we should ask the user.
- 2026-12-30T22:34Z agent, state: Read. Looking at the Open With dialog we already have, and at when a question is needed at all. I answer here shortly.
- 2026-12-30T22:34Z agent: Yes, one dialog. The desktop will own Open With, and Files and web pages will both use it. I am redrawing this question in the look you approved for Files.
  - Default browser: agreed. A web link opens there with no question, and that is how it works today. This question is only for the other way round, when a web page wants to open an app. One choice on that is in this task.
  - Files and the desktop as one program: I would keep them apart, so that a fault in Files cannot take the desktop down with it. Sharing the dialog gives what you describe without that.
- 2026-12-30T22:39Z agent, state: Read: your feedback is your message above (one dialog, no question for web links), and it is being done. The new dialog comes here to try. Until you say otherwise, a page that wants to open an app is asked about once for that app.
- 2026-12-30T22:50Z agent, iteration 2: One Open With dialog now, for files and for links from web pages. It is the one you approved for Files, with the same list and buttons.
  - Close the preview if it is open, then press Open Preview. Start with "a file", then "a link, one app".
  - For a link, each app also shows where it comes from and its ID, so that a copycat app can be told from the real one.
  - For a link I would have only Cancel and Open, and Open is remembered. "a link, two or three buttons" shows it beside the three buttons of files.
  - A web link still opens in your default browser with no question.
  - Your turn: a page wants to open an app, and only one app fits. Ask the first time, as drawn in "a link, one app", or open it at once? I would ask once: otherwise a page you do not know could start an app after any click on it.
- 2026-12-30T23:16Z owner: Why is the list design different between file open and link open?
- 2026-12-30T23:17Z agent: You are right, it should be the same list. I had made the rows taller for links to show where each app comes from and its ID, so that a copycat app can be told from the real one.
  - That fits in the list of Files as it is: the source goes at the end of the row, where "Your default" stands for a file.
  - The ID shows only when two apps have the same name.
  - I am changing it now and post it here.
- 2026-12-30T23:27Z agent, iteration 3: One list now, the same for files and links. Close the preview if it is open, then press Open Preview: "a file and a link" shows them side by side (a third case is to the right; scroll or zoom out).
  - Where a link's app comes from stands at the end of its row, like "Your default" for a file.
  - Two apps with the same name show their ID there instead, so that you can tell them apart.
  - One difference is left: for a link, the Return key opens nothing by itself, so that a web page cannot start an app while you type. That is why Open is not the black button there.
  - Your turn: is it right? And when only one app fits, ask the first time, or open it at once? I would ask once.
- 2026-12-30T23:41Z owner: Why do we show the source? What part of "THE SAME LIST" wasn't clear?
- 2026-12-30T23:41Z owner: The only case where showing a 2ndary info could be useful is if multiple apps have the same name.
- 2026-12-30T23:41Z owner: Then maybe we can show the ID or something.
- 2026-12-30T23:42Z agent: You were clear, and I got it wrong: the source has no place there. It is coming out now. The rows are then exactly those of Files, and the ID shows only when two apps have the same name. I post it here in a few minutes.
- 2026-12-30T23:42Z owner: Otherwise yes, the rest works.
- 2026-12-30T23:48Z agent, iteration 4: The same list now: icon and name, for files and for links. The source is gone. Close the preview if it is open, then press Open Preview ("a file and a link").
  - The ID shows only when two apps have the same name, for files too (the third dialog, to the right).
  - What still differs for a link: only Cancel and Open, since the choice is remembered; and Return does not open, so Open is not black.
  - Your turn: is it right now? And one answer is still missing: when only one app fits, ask the first time (I would), or open it at once?
- 2026-12-31T05:15Z owner: - Yes, that's good, ship it.
  - For your question: in the case where only one app fits, and the scheme is verified by either the rouge repo or flatport, then no need to ask. If the app is not, then let's ask.
- 2026-12-31T05:18Z agent, state: Settled, thank you. It is built as you say: one app whose link is verified by our repository or by Flatport opens at once, any other is asked about the first time. When several apps fit, the list comes

## Done when

- [ ] The owner has said that the design is right
- [ ] The question holds everything that desktop/portal/docs/app-links.md asks of it, each with a check
- [ ] Heard with the screen reader and used by the keyboard alone

## Log

- 2026-12-29T22:21Z Begun with the look alone: an entry in the canvas with one app, several apps, an app with no name of its own, long names, and one that cannot be chosen. Nothing opens a link before the design is settled and both outside readings are done.
- 2026-12-29T22:23Z Began the card in its own branch: a library dialog like the disk and memory questions, the app's name, source and id in a row, and a choosable list for several apps.
- 2026-12-29T22:24Z preview: canvas kit/t2658-link-question: Link question A: said under the title; Link question B: a line at the foot; Link question: three apps; Link question: an app with no name; Link question: one cannot be chosen; Link question: the only app cannot be chosen; Link question: long everything; Link question: twelve apps
- 2026-12-29T22:24Z The look is up for the coordinator to see: eight canvas entries on kit/t2658-link-question at 2d202cbf8e, signed and pushed, with the preview named.
  - Each entry draws in light and dark and the type check passes.
  - Open Preview would first have to build the Mac native module: this line's Rust has no module kept yet. 'kit/tests/tools/ci module --branch kit/t2658-link-question' would make one on a hosted Mac (not run here).
  - Pictures were drawn with the nearest kept module. The other languages' texts are not filled in yet.
- 2026-12-29T22:26Z preview: canvas kit/t2658-link-look: Link question A: said under the title; Link question B: a line at the foot; Link question: three apps; Link question: an app with no name; Link question: one cannot be chosen; Link question: the only app cannot be chosen; Link question: long everything; Link question: twelve apps
- 2026-12-29T22:26Z After the coordinator's look: new words, lines that fill, a plain reason for an app that cannot be chosen, and no button takes Return until an app of several is chosen.
  - With one app Open is now drawn as a plain button: the library dialog has no main look without Return.
  - The look is on kit/t2658-link-look, from main, and the preview points there. A Mac module that matches it is already in the worktree.
- 2026-12-29T22:27Z asked: When a website wants to open an app, which card should ask you? Open Preview on this task shows both, and the cases with several apps, long names and an app that can't be opened. - A says under the title who asks and what a yes changes from now on. - B shows the app first and says the same in a line above the buttons. In both, pressing Return does not answer when there is one app: a yes is remembered, and the link can hold a sign-in, so a Return typed for the web page should not open anything. Because of that, Open is drawn as a plain button for now. Say so if you want it to stand out. (1: A: said under the title; 2: B: a line above the buttons)
- 2026-12-30T20:43Z reworded: When a website wants to open an app, which card should ask you? Your sign-in to Affinity needs this: its web page hands the sign-in back to the app through such a link. Open Preview shows both cards, and the cases with several apps, long names and an app that can't be opened. - A says under the title who asks and what a yes changes from now on. - B shows the app first and says the same in a line above the buttons. With one app, Return does not press Open, so a key typed for the web page opens nothing. Open is drawn as a plain button for that reason. Say so if you want it to stand out. (1: A: said under the title; 2: B: a line above the buttons)
- 2026-12-30T20:44Z priority: high
- 2026-12-30T22:34Z The owner, in the thread, 2026-12-30T22:33Z:
  - "Why don't we re-use the open with dialog that we already have? We could move that dialog to be in the desktop rather than the files app maybe? (And maybe the files app and desktop should be merged?)"
  - "Also, if you already have a default browser, I don't think we should ask the user."
- 2026-12-30T22:34Z reworded: When a web page wants to open an app and only one app fits, should the desktop ask the first time? - This is not about the browser. A web link already opens in your default browser with no question. - It is about the way back: you sign in to Affinity on a web page, and the page then opens Affinity. - I would ask once. The page chooses what it hands to the app, so a page you don't know could start an app after any click on it. After your first yes, that app is not asked about again. - When several apps could take the link, we ask which one, once. An app installed later cannot take it over. - You are right about the dialog: this becomes the Open With dialog, and the desktop owns it. Files uses the same one. The two cards shown here (A and B) are dropped. (1: Ask the first time, then never again for that app; 2: Open it at once, and ask only when several apps could take the link)
- 2026-12-30T22:35Z Settled with the owner's message: one Open With dialog, owned by the desktop, for files and for a web page's link; cards A and B are dropped. It starts from the chooser approved in T644 (the app list, 2026-12-26, and the three buttons, 2026-12-27).
  - A web link opens in the chosen browser with no question, as today. Asked of the owner: whether the only app that fits a link is asked about the first time.
  - The coordinator's view, not a decision: Files and the desktop stay two programs.
- 2026-12-30T22:36Z Open With piece begun on kit/t2658-open-with: one dialog for a file and for a web page's link, in the desktop's questions, drawn over made-up apps. The portal and the flow are not part of it.
- 2026-12-30T22:36Z What Files needs of the shared dialog, from Apps:
  - the exact bytes of the file's name and folder, also where two names look the same; the window that asks; the hold on an external disk
  - when a chosen app is gone, a choice is asked for even if one app is left; a default the person chose is told apart from the present fallback
  - Open Once leaves a missing or unreadable choice alone; Always saves also with one app, and is off with a reason where the choice cannot be read
  - the opening and the saving each have their own result; canceled, no app, refused, failed and not known stay apart, so that nothing that may have opened is opened again
  - Apps sees the call before it is built (specs/16-files-app.md, Opening documents)
- 2026-12-30T22:39Z The Open With dialog is drawn on kit/t2658-open-with: a file and a web page's link share one frame, list, row and buttons.
  - Seven canvas entries, among them the three file states Apps asked for, drawn off screen in light and dark; type check clean.
  - No input was tried: nothing was clicked or typed. The coordinator looks before the owner does.
- 2026-12-30T22:39Z answered: I gave feedback.
- 2026-12-30T22:39Z started
- 2026-12-30T22:39Z The owner's answer of 22:39Z, "I gave feedback", points to the thread message of 22:33Z. It does not choose between asking once and opening at once when one app fits, so it is not counted as either.
  - The rule stays as decided (D473: asked the first time for each app), and the question is put again beside the live dialog, where it can be seen.
- 2026-12-30T22:41Z Apps agrees to the call for Files (2026-12-30), with these additions, to be built after the design is right:
  - the desktop handles the case with no app and Find Apps in Store, and passes the Store only the file's type; Files says how the opening went
  - the answer also carries the chosen app's name and the file's type, and a result of its own where the desktop has already explained that there is no app or has opened the Store, so that no second alert follows
  - the file is the one of D532: the same folder, the latest regular file of that name, looked at again when access is given
  - Kit takes and passes on the hold on an external disk itself; Files does not take one
  - "Your default" and "Used now" may go to the owner's review as they are
- 2026-12-30T22:50Z Open With: links are drawn with Cancel and Open; typing a name and a list that builds only the rows near the view are back.
  - Tried with real keys and pointer under our compositor on a hosted arm64 runner (run gh-52856027871): every step passed, the long list keeps the chosen row whole.
  - Head 97da26c25b on kit/t2658-open-with. Not tried: a screen reader, the desktop's own question surface.
- 2026-12-30T22:50Z preview: canvas kit/t2658-open-with: Open With: a file; Open With: a link, one app; Open With: a link, several apps; Open With: a link, two or three buttons; Open With: a file, when it comes up; Open With: one cannot be chosen; Open With: long names, twelve apps
- 2026-12-30T23:17Z The owner, in the thread, 2026-12-30T23:16Z: "Why is the list design different between file open and link open?"
  - One list for both: the same rows, icons and heights as for files. The app's source stands at the end of its row, in the place of "Your default"; the ID shows only where two names are the same.
- 2026-12-30T23:27Z preview: canvas kit/t2658-open-with: Open With: a file and a link; Open With: a file; Open With: a file, when it comes up; Open With: a link, several apps; Open With: a link, one app; Open With: a link, two or three buttons; Open With: long names, twelve apps; Open With: one cannot be chosen
- 2026-12-30T23:27Z Iteration 3, for the owner's remark that the two lists differ: a link's apps are now Files' rows exactly, with the source at the row's end.
  - The ID shows only for apps of the same name. A refused app's row says it can't open, in that place.
  - Checked with real keys and pointer on a hosted runner (run gh-52861654726): all 32 checks pass. A file's pictures are unchanged, pixel for pixel.
  - Head 7b067ea0cf on kit/t2658-open-with; the preview points there, the file-and-link entry first.
- 2026-12-30T23:27Z Iteration 3 posted at 7b067ea0cf, looked at by the coordinator in the picture. One list for files and links; all 32 driven checks pass on arm64 (gh-52861654726).
  - Known limits: letters of other alphabets that look alike are not found out as the same name; two long names that differ only where the row cuts them show no ID.
- 2026-12-30T23:42Z The owner in the thread, 2026-12-30: "Why do we show the source? What part of "THE SAME LIST" wasn't clear?", "The only case where showing a 2ndary info could be useful is if multiple apps have the same name." and "Then maybe we can show the ID or something."
  - So: no source in the rows, for files or links. The ID at the row's end only for apps of the same name.
- 2026-12-30T23:47Z Iteration 4 (d5a61c773f): a link's rows are a file's rows, icon and name under "Suggested"; no source and no "Can't open" shown; ids only for apps of the same name, files too; title "Open With" for one app.
  - tsc clean, shell-questions tests 75 pass, driven check 32/32 on hosted arm64 (gh-52864573758); looked at off-screen pictures, and the headless canvas at 50 and 200%.
- 2026-12-30T23:48Z Iteration 4 posted at d5a61c773f, looked at by the coordinator (light). The rows of links are those of Files; the ID shows only for equal names. 32 of 32 driven checks on arm64 (gh-52864573758), 75 tests.
  - Behaviour that differs for a link, on purpose: the list does not take the keyboard as the dialog opens, a double press only chooses, and the buttons wait half a second.
- 2026-12-30T23:59Z The owner in the thread, 2026-12-30: "Otherwise yes, the rest works." So the dialog is right apart from the source, which iteration 4 has taken out. Whether to ask when only one app fits still waits for a plain word.
- 2026-12-31T03:47Z On main with the 83rd build of the desktop (6d5310e686). Its checks pass on both processors, 41 of 41 on x86_64. Left: the whole way on an image, from a real browser to a real app (image 35), and heard with the screen reader
- 2026-12-31T05:18Z The owner, in the thread, 2026-12-31T05:15Z: "Yes, that's good, ship it." And: "For your question: in the case where only one app fits, and the scheme is verified by either the rouge repo or flatport, then no need to ask. If the app is not, then let's ask."
  - The design is settled: iteration 4, the same list as Files, the ID only for two apps of one name, Return opens nothing for a link.
  - Next: build it, owned by the desktop, for links and for Files. First to work out: how the desktop knows that a scheme was verified for that very app (what our repository and Flatport say of an app's links, and who checks it)
- 2026-12-31T05:30Z Building the last part: one app whose link is verified by our repository or by Flatport opens at once. First step: find what our repository and Flatport say of an app's links, and which part of the system can vouch for it. On kit/t2658-verified-links, from the 84th build.
- 2026-12-31T05:33Z t2658-verified-links: looked for what vouches for a scheme. Neither our sources nor Flatport publishes a per-app verified scheme today, and Links says nothing of it.
  - The one case that can be judged on this branch: the only app that fits is the system's own copy (read-only, built by us). Building that; every other app is asked about. The rest needs a fact from the base and a word on what 'verified' means.
- 2026-12-31T06:00Z t2658-verified-links: built the one case that can be judged now, at 0573d53aa6 on kit/t2658-verified-links.
  - The only app for a kind of link opens with no question when it is the system's own copy. Any other app is asked about, Flatport's too. No app shipped today declares such a kind, so nothing a person sees changes yet.
  - Green on hosted x86_64 (gh-52909822229) and arm64 (gh-52909825249): 33 unit tests, clippy, links.py with the real front end; the new checks go red with the rule taken out, and with it widened to any app.
  - The dialog's check was not changed: 18 web-link checks passed on arm64 in kit run 52908809552 (same desktop sources); not run on x86_64.
  - Left: a word on what 'verified' means, and a fact from the base for Flatport's apps (the coordinator has both). Not for marking done.
- 2026-12-31T06:02Z asked: You said: if only one app fits and its link is verified by our repository or by Flatport, open it with no question. How should we treat Flatport's apps, now that I know what Flatport checks? - What I found: Flatport does not check that a kind of link belongs to an app. It only refuses two apps that claim the same one, and only by what it sees in its own folders. - So an app from Flatport could claim the sign-in link of a service it has nothing to do with, and be the only one that fits on your computer. - The apps that come with the system already open at once. That is built. Apps from our own repository will too, once it is there, since we check their links ourselves. - With a question, you are asked once for each app, at its first sign-in, and never again for that app. - I would ask once: it is one press, it shows which app is about to get your sign-in, and it needs nothing more from Flatport. If Flatport starts to check links, the question goes away for those. (1: Ask once for each Flatport app, until Flatport really checks the links; 2: Trust Flatport as it is: its apps open at once when only one fits)
- 2026-12-31T06:02Z Built: when only one app fits and it comes with the system, it opens with no question; any other app is asked about (0573d53aa6). Tests are green on both processors, and red with the rule taken out or widened (gh-52909822229, gh-52909825249). No app of the system declares such a link today, so nothing looks different yet.
  - Flatport publishes no check of a link for an app: how its apps are treated is asked of the owner.
- 2026-12-31T06:51Z reworded: When a web page wants to open an app that came from Flatport, should the system ask you the first time? When you meet it: you sign in to an app, and it sends you to a web page to do so. At the end the page opens a special link that brings you back to the app and carries your sign-in. Each app says for itself which of these links it opens. You said: if only one app fits and its link is verified by our repository or by Flatport, open it with no question. Then I looked at what Flatport checks, and it does not verify this. - Flatport does not check that a link belongs to the app. It only refuses a second app that claims the same link, and only as far as it sees that in its own folders. - So an app from Flatport could claim the sign-in link of a service it has nothing to do with. If it is the only app on your computer that fits, it would get your sign-in. Not in question: apps that come with the system open with no question, and apps from our own repository will too, since we check their links ourselves. If we ask: you see which app is about to open and press once, at its first sign-in. That app is never asked about again. If Flatport starts to check links, the question goes away. If we trust Flatport: you never see a question when only one app fits, and the risk above stays. I would ask once. (1: Ask once for each Flatport app, until Flatport really checks the links; 2: Trust Flatport as it is: its apps open at once when only one fits)
- 2026-12-31T06:51Z t2658-verified-links: a kept choice that no longer holds is now asked about, and a yes takes its place. With it, repairs from the reading. Head 0daf529241.
  - Green on hosted x86_64 (gh-52913778724) and arm64 (gh-52913781937): 33 unit tests, clippy, links.py with the real front end; each new check for a repair goes red without it.
  - Flatport's apps are untouched (with the owner).
- 2026-12-31T06:52Z The six repairs from the reading are in and read by the coordinator (0daf529241); its tests pass on arm64 and x86_64, and each check turns red with its repair taken out. Joined into kit/joint-85. Flatport's apps still ask, until the owner has answered.
- 2026-12-31T09:16Z assigned: kit-coordinator
- 2026-12-31T09:16Z In the 85th desktop build, whose last whole runs on both processors are going now. It reaches main when they are green.
- 2026-12-31T10:39Z answered: option 1 (Ask once for each Flatport app, until Flatport really checks the links); Ok a few different this, and please relay the relevant parts to the flatpak agent. We have: schemes + universal links. Flatport should support both. Schemes should be declared in manifest (no runtime decision), but two apps can have the same scheme. Schemes should be used for standards like mailto. Universal links declare a domain that belongs to the app. No two apps can declare the same universal link, and universal links need to be verified (same as Apple/Google do) for ownership. Let's have the universal link spec in my inbox to decide on the exact format before implementation. So for schemes, we do ask the first time when we don't already have a default app, even if there's only one app. It's for verified universal links that we won't even ask.
- 2026-12-31T10:47Z The owner's decision is recorded as D491 and passed to the store's coordinator. The desktop already asks the first time for each app's scheme, also where only one app has it. Universal links are a task of their own (T2932), waiting for the owner's word on the format.
