---
id: T769
title: Compositor: a closed menu in its own surface fades
status: done
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-26T15:26Z
---

## Goal

A menu that has a surface of its own closes at once today, while a menu drawn in its window fades (T760).

The app cannot keep the surface for the fade: the popup holds the keyboard and the next press until it is destroyed, so the press after a menu closes would be lost.

So the compositor fades the last picture of a popup that has gone. It animates nothing today, so this is a piece of its own.

## Choice

When a menu closes, it fades out (you settled that on T760). For a menu that reaches past its window's edge, the desktop has to draw that fade, because the app must let go of the menu at once or the next click would be lost.

Our own apps can use this. May every other app use it too?

What an app gets by it: a picture of its own menu, where it was, fading for at most 0.2 s. It takes no click and no key, the app cannot choose how long it lasts, and all the pictures together never cover more than one screen. The app learns nothing.

Without it, other apps' menus close at once, as today. An app has to ask for the fade, so apps that do not know about it change nothing either way.

1. Yes, every app may use it
2. Only our own apps

Lean: 1

## Answer

- 2026-12-26T09:15Z option 1: Yes, every app may use it

## Done when

- [x] A popup of ours that is destroyed fades by the standard exit (D229), drawn by the compositor from its last picture; a press during the fade goes to what is behind it
- [x] Reduce Motion: the standard's short fade, in place
- [x] What it costs a frame is measured, and nothing is drawn once the fade has ended

## Log

- 2026-12-23T14:56Z started
- 2026-12-23T15:02Z Read: the compositor's popups, materials and frames, and how the framework closes a popup. The design, before any code:
  - The app says it, at the close: one request of a small protocol of ours, 'this popup leaves by the standard exit' (or by the short fade, with Reduce Motion), sent right before it destroys the popup. The compositor cannot know it by itself: whose popup it is, whether it has an exit at all, and T760's rules (a menu that another replaces, or whose page went, goes at once) are known only in the app.
  - The app names no number. The spring, 96% and 0.2 s are the compositor's own, from the standard.
  - As the popup goes, the compositor draws it once into a picture of its own: its surfaces, its tint and its blur as last shown. After that, one element fades, so parts that overlap fade as one, and nothing of the app's is held.
  - It is drawn in its window's place in the order, under any popup opened later, and moves with the window. It is no surface, so it takes no press and no key.
  - What was never on screen does not fade. What has no picture (the app crashed, a size past the bound) goes at once, as today.
  - Bounds, since any app may ask: the length is fixed, and the pictures together hold at most one screen's pixels; past that the oldest goes.
  - The checks hold the fade's clock still, to read a frame partway; the cost of a frame is measured with and without one, and the frames are counted after its end.
  - Next: the compositor's half with its checks, on a hosted run. The framework's half follows, once T760 is on main.
- 2026-12-23T15:03Z From T535's agent, by reading, not run: a press outside does not pass by the place where the framework would say the exit.
  - The compositor sends popup_done; the renderer destroys the popup by itself, and our backend hears of it afterwards. So 'sent right before it destroys the popup' covers Escape and a pick, not a press outside.
  - Suggested: the app says the exit once, when the popup is made, and takes it back before a close that must be at once. The compositor applies what stands when the popup goes. No renderer change is needed.
- 2026-12-23T15:04Z The overlay surfaces' agent read the design and found a hole: a press outside. There the renderer destroys the popup by itself, and the app hears of it only after, too late to ask for a fade. So a pick and Escape would fade and a press outside would not.
  - Changed: the app says it as it opens the popup, it holds until the popup goes, and the app takes it back before a close that must be at once. The check closes a menu all three ways.
- 2026-12-23T15:14Z The compositor's half is written and on kit/t769-popup-fade (46c24d845), not compiled before its first hosted run, 51365974317.
  - What is in it: the protocol, the kept picture and its fade for both painters, the check's step popup_exit (24 checks a painter) and the README.
  - Next: the run's result, then an outside reader on bounds and lifetimes.
- 2026-12-23T15:26Z First hosted run (51365974317): it compiles, and of the 26 checks a painter all pass but the ones below. Everything else of the compositor's check passes.
  - On both painters: held at its start the screen is the one with the popup open (0 apart; 1 with a material); half way it has the curve's strength and size on each edge; reduced motion stays in place; 16 frames, then none, and the screen byte for byte as before.
  - Failed, the check's own faults: the window was not moved, since the probe asked with an older press; and three large popups covered each other whole, so the bound on pixels was not what stopped them.
  - Failed, looked at: at 1.5 on the CPU painter an opaque popup's outermost pixels differ by up to 81. The painter writes a scaled opaque buffer with a dark line round it; the picture mixes those pixels with the window instead. The check now judges them for that.
  - Making a picture of 700x500: 2.0 ms on the CPU, 0.5 ms with OpenGL ES on llvmpipe. The outside reader is at it now.
- 2026-12-23T15:30Z The outside reader's nine findings are read against the source. Real, and being changed:
  - A popup counted as on the screen when it had been shown once, however long ago: now only if the last frame showed it.
  - A popup dismissed by a press outside left the screen before its client destroyed it, so a frame could pass with neither: the picture is now made when it leaves the screen, whichever comes first.
  - The work of making pictures was bounded only while they were held; closing the window gave the room back at once. It is now charged for a quarter of a second whatever happens to the window.
  - Three menus deep, the innermost was drawn under the outermost for the time of the fade.
  - Smaller: the size is known before anything is read, dead surfaces are refused, and a blur made for another shape is left out.
  - Does not apply: the renderer is made once, at the start; and the popup's place is no longer added up from its parents.
- 2026-12-23T15:37Z The outside reader's findings are taken: a popup leaves when it goes from the screen (destroyed, or dismissed by a press outside), and what pictures cost is counted by time. New checks for both. A desktop run on the head is started by hand.
- 2026-12-23T15:40Z The framework's half is written on a local branch, not pushed and not compiled: an overlay in a surface of its own tells the compositor how it leaves, and takes it back when another menu replaces it or its page goes. It waits for T760 on main and for the compositor's run, which is going (51370970496).
- 2026-12-23T15:48Z Desktop run 51370970496 on 8ebecdc5f: everything passes on both painters but one new check, a menu dismissed by a press outside.
  - The cause is the check's own: the pixel it found different, (570, 420), is where the pointer had stood, and the press moved the pointer. One picture was made, as it should be. The check now has the pointer in place first and leaves its spot out. It is not run yet: it goes in the next run, with main.
- 2026-12-23T15:49Z Head 8d005aa3b: the corrected check, and the pin's landing branch merged in (three conflicts, resolved by hand: the frame's end in render.rs, the check's lists, the probe's commands), so that the run is of what would land. Desktop run 51373458384 is started on it.
  - The run before, 51370970496, ended with that one check as its only fault, on each painter.
- 2026-12-23T15:53Z asked: When a menu closes, it fades out (you settled that on T760). For a menu that reaches past its window's edge, the desktop has to draw that fade, because the app must let go of the menu at once or the next click would be lost. Our own apps can use this. May every other app use it too? What an app gets by it: a picture of its own menu, where it was, fading for at most 0.2 s. It takes no click and no key, the app cannot choose how long it lasts, and all the pictures together never cover more than one screen. The app learns nothing. Without it, other apps' menus close at once, as today. An app has to ask for the fade, so apps that do not know about it change nothing either way. (1: Yes, every app may use it; 2: Only our own apps)
- 2026-12-23T15:55Z The framework's half is pushed to its own branch, kit/t769-framework (6b3a30533), on top of T760's and the compositor's: its first compile and the popups' check run hosted, gh-51374896916. It lands after T760.
  - Who is offered it: every client but an app in a sandbox, until the owner rules on those (the coordinator's word). Such an app's menus go at once, and a new case checks that.
- 2026-12-23T16:02Z Desktop run 51373458384 on 8d005aa3b is green on both painters, with nothing left unjudged: the compositor's half is ready for the coordinator's reading.
  - On top of it, 97ba3d2e4: an app in a sandbox is not offered the exit, until the owner rules on it. The two steps this touches (sandboxed, popup_exit) run hosted, gh-51376310553.
  - It lands after the renderer's pin.
- 2026-12-23T16:06Z The framework's half compiled at the first try, and the popups' check passes whole on it (gh-51374896916, arm64): a menu closed with Escape is shown leaving by the compositor, one whose choice takes away what it is on goes at once, and in an app from a sandbox every menu goes at once and the app goes on.
  - Next, two faults put in on purpose, to see that check fail. Then it waits for T760 and the renderer's pin on main, and a full run.
- 2026-12-23T16:07Z Who is offered the exit: the shell's pieces and the person's own programs, not a sandboxed app (97ba3d2e4). Checked hosted on both painters, nothing failed (gh-51376310553): an app that binds it by its number is refused.
- 2026-12-23T16:14Z The framework's check sees both faults put in on purpose, and nothing else fails with them (gh-51377162501).
  - The app never says that a menu leaves: no menu is shown leaving.
  - The app never takes it back: a menu whose choice removes what it is on is shown leaving, where it has to go at once.
  - The framework's half waits now for T760 and the compositor's half on main, then one full run.
- 2026-12-23T16:19Z The renderer's pin is on main, so main is merged into both of the compositor's branches it needs: kit/t769-popup-fade is at 087e877a1. The compositor's drawing changed on main meanwhile, so the whole desktop check runs again on it (run 51379967743).
- 2026-12-23T16:32Z The compositor's half passes the whole desktop check on the new main (run 51379967743, 087e877a1), on both painters, with nothing failed and nothing left unjudged. It is ready to land.
- 2026-12-23T16:33Z The framework's half is on its new bases, kit/t769-framework at e02c0adb0: main, T760's branch and the compositor's half. Beside them it changes 9 files of its own. The popups' check runs on it (gh-51382913349).
- 2026-12-23T16:51Z The popups' check passed on the framework's merged branch, 47 checks (gh-51382913349), but one was missing: the sandboxed app's case. My merge had lost it, since it was first written inside an earlier merge and not in a commit of its own.
  - It is back in 4da72233c, as it was when it passed. The other merges were looked through for the same and hold everything. The check runs again, and now fails if that case is not there.
- 2026-12-23T16:54Z Tonight's batch on main (829a6291c) is merged into the compositor's half: kit/t769-popup-fade is at 75043154d.
  - Main now bounds the lists that all of an app's surfaces send together, so a leaving popup's picture is made under that bound too. That is new code, so its steps run again before it lands (gh-51387350143).
- 2026-12-23T16:57Z The framework's half passes the popups' check whole again, 48 of 48 with the sandboxed app's case (gh-51386883033, 4da72233c). They are the same 48 as before the merge. Next for it: tonight's batch from main, once T760's run has ended, then one full run.
- 2026-12-23T17:00Z The compositor's half passes its steps on tonight's main, on both painters (gh-51387350143, 75043154d). It is ready for the coordinator's next joint tree, whose run checks the rest.
- 2026-12-23T18:03Z The compositor's half is on main (171946f81). The framework's half has that main and T760's newest head in it: kit/t769-framework, 5e57e3204, its own change the same line for line. It is being checked (gh-51401734372).
- 2026-12-23T18:13Z Checked with T760 on tonight's main (gh-51401734372, arm64): it compiles, the types are clean, no plain test fails, the popups' 48 checks and the menus' 22 pass. Ready to land after T760.
- 2026-12-24T00:11Z The framework's half is ready for the seventh tree: kit/t769-framework 5eb6dc32d, on T760's head, with main and the sixth tree in it. The popups' check passes whole (65 checks, os.surface.exit and os.surface.sandboxed among them; gh-51467110663, arm64).
- 2026-12-24T05:05Z The framework's half and the compositor's protocol are on main in 7bc111e50. Who may use it for apps that are not ours is with the owner; until then our own apps only.
- 2026-12-26T09:15Z answered: option 1 (Yes, every app may use it)
- 2026-12-26T09:19Z The owner: every app may use it (D244). Written on kit/t769-every-app: the request is offered to every client, and the two checks that held the old rule hold the new one. Nothing has run on it yet.
  - It lands after both outside readings, since an app in a sandbox can now call this code. The first is under way.
  - The image's list of what a sandboxed app is offered changes with it (OS).
- 2026-12-26T09:19Z assigned: kit-coordinator
- 2026-12-26T12:35Z The owner's answer is recorded as D244 (3967ee1c0): every app may have its menus fade. The code follows once the points of its outside reading are repaired.
- 2026-12-26T13:09Z The repairs are proved, and the change is ready for the twenty-eighth build (kit/t769-bounds, d3ad37c0d).
  - With them: 522 checks in the six steps it touches pass on both renderers, 380 unit tests, no warning (hosted, gh-51950723545); the check of two screens again after it was rewritten.
  - With each taken out, its own check fails, that of two screens too since it dismisses the menu with a press and does not destroy it.
  - Both outside readings are done.
  - Left: the landing with a line in kit/docs/changes.md, and telling the OS coordinator the line for the list of what apps are offered.
- 2026-12-26T15:26Z checked: A popup of ours that is destroyed fades by the standard exit (D229), drawn by the compositor from its last picture; a press during the fade goes to what is behind it
- 2026-12-26T15:26Z checked: Reduce Motion: the standard's short fade, in place
- 2026-12-26T15:26Z checked: What it costs a frame is measured, and nothing is drawn once the fade has ended
- 2026-12-26T15:26Z done

## Result

On main in 4d1679ffb: a menu of any app fades as it closes, drawn by the compositor from its last picture (D244); the whole runs 51964774395 (kit) and 51965202683 (desktop) read job by job.
- A press during the fade goes to what is behind it, and an app that misuses the fade can only spend its own share of it.
- With Reduce Motion there is a short fade in place.
