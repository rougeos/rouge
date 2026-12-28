---
id: T1934
title: Compositor: say when its first picture is on the screen, for the sign-in that waits for it
status: done
owner: t1934-shown
area: kit
created: 2026-12-27
updated: 2026-12-27T14:15Z
parent: T1276
---

## Goal

The compositor tells its unit that a picture of it is on the screen, so that the program in front knows when it may go.

Agreed in T1276 on 2026-12-24 and built on the base's side (T1306): once its first frame after coming to the front was on the screen, the compositor says `STATUS=shown N` to the service manager, N one higher each time. The account service waits 3 s at most for a new N before it ends the sign-in screen, and takes the sign-in back when none comes.

No version of the desktop says it yet, the thirty-fifth included. So a sign-in from the sign-in screen, or at the end of a new computer's setup, always ends as failed on a real session.

It blocks: the end of the setup on a new computer (T1757), and the sign-in screen itself (T1306).

The place that writes "the first frame after the session's return is on the screen" already knows the moment. A session that starts in front needs it for its first frame too.

## Done when

- [x] The compositor says shown N after its first frame each time it comes to the front, and after its first frame when it starts in front
- [x] A check sees N go up over two switches between two sessions, and sees no word while the session is behind
- [x] On an image, the setup's test G26 signs a person in with the desktop's own word

## Log

- 2026-12-27T03:18Z Goes to an agent now, for the next build: it blocks every sign-in from the sign-in screen. Branch kit/t1934-shown.
- 2026-12-27T03:18Z assigned: t1934-shown
- 2026-12-27T03:18Z started
- 2026-12-27T03:20Z Plan sent to kit-coordinator. STATUS has one other writer (READY's 'listening on'), which must not follow a shown N.
- 2026-12-27T03:22Z Built and pushed on kit/t1934-shown: the word at flip completion and first setup, one count, unit tests, test/shown-check.py with a step in the scanout job. Now: hosted unit tests and clippy; the card check needs a runner with vkms.
- 2026-12-27T03:23Z Runs started: hosted unit tests, clippy and four faults (gh-52050107873), and the card job alone with shown-check clean and three faults (desktop run 52050160609 on the never-to-land branch kit/t1934-shown-trial, whose desktop.yml holds only that job).
- 2026-12-27T05:05Z Taken for the thirty-seventh build of the desktop, which is on its whole run. The check on a virtual card passes there: 16 of 16.
  - The last item waits for an image with that build in it.
- 2026-12-27T05:42Z checked: A check sees N go up over two switches between two sessions, and sees no word while the session is behind
- 2026-12-27T05:42Z blocked: Its last item needs an image with this desktop version (67e6c0310): the setup's test G26 signs a person in with the desktop's own word. The base pins it next.
- 2026-12-27T06:07Z checked: The compositor says shown N after its first frame each time it comes to the front, and after its first frame when it starts in front
- 2026-12-27T06:07Z On main (3eecc0e78): the check in the scanout job sees the word at a start in front and over two switches. What is left is the setup's test on an image: the thirty-seventh is being put into one (T1966).
- 2026-12-27T14:15Z checked: On an image, the setup's test G26 signs a person in with the desktop's own word
- 2026-12-27T14:15Z done

## Result

The desktop says when its first picture is on the screen, each time it comes to the front. On an image a person signs in and the computer ends the sign-in on that word (T1966, G26).
