---
id: T1939
title: Desktop: several people signed in at once, the page before it is built
status: done
owner: t1939-several
area: kit
created: 2026-12-27
updated: 2026-12-28T07:14Z
parent: T1276
---

## Goal

A second person signs in to a desktop of their own while the first one's stays open and locked behind it, as on a Mac. It is part of the first version.

The owner, 2026-12-27, answering T1276: "Sign in beside the first one from the start, as on a Mac. The first version comes later for it"

This is the page that comes before anything is built. It says:

- how a person changes to another one, from the locked screen and back, and what is seen in between
- what belongs to the desktop in front alone (the screen, the keyboard, the camera, the microphone, the sound), and what one behind may go on doing (a download, a call, music)
- whose apps are paused first when memory runs out, and what a desktop behind costs while nobody looks at it
- what restarting, shutting down, sleeping and updating do with those who are signed in behind
- how many can be signed in at once, and what happens at the limit
- the order of the pieces, ours and the base system's

The page the lock and sign-in screens are built from is desktop/compositor/docs/proposals/lock-and-sign-in.md (step 13 there). What is the owner's to choose comes to the inbox in plain words.

## Choice

Several people can be signed in at once on one computer (your decision of the 26th). Two things in the design are yours to choose.

(1) Somebody else comes to the front. Does the sound of the desktop behind stop?

- It stops (my pick). Music pauses where it was, other sounds are silent. Whoever sits there has the speakers to themselves. The price: your alarm does not ring and a call goes silent while somebody else is in front.
- It goes on. Good for music in a room, but the person in front cannot stop it, and it needs a sound service for the whole computer that we do not have.
- Each person chooses for their own desktop. The same price as going on.

(2) Who may sign out somebody else, whose desktop is behind?

- An administrator, with their password (my pick). They can already end it by a restart. What the other person had not saved is lost.
- Nobody. Then only a restart helps, and that ends the desktop of everybody.
- Anybody with an account here. A child could end the work of a parent.

The design itself is in desktop/compositor/docs/proposals/several-people.md, sections 1 to 3 for what a person sees.

1. Both as you picked: it stops, and an administrator
2. Sound stops, but another answer on signing out
3. Another answer on the sound
4. Explain more

Lean: 1

## Answer

- 2026-12-28T06:11Z option 1: Both as you picked: it stops, and an administrator

## Done when

- [x] The page is on main, agreed with the base system's coordinator, and both outside readers have read it
- [x] What is the owner's to choose is answered and recorded
- [x] The pieces are tasks, in order, in the plans of both areas

## Log

- 2026-12-27T03:41Z assigned: t1939-several
- 2026-12-27T03:42Z started
- 2026-12-27T03:46Z Reading done, plan sent to kit-coordinator: what the page settles, two questions for the owner, what needs an image.
- 2026-12-27T03:57Z The draft stands: branch `kit/t1939-several`, head 5a5b81ea9, `desktop/compositor/docs/proposals/several-people.md`, with its line in the compositor's README.
  - Sent to the desktop's and the base system's coordinators for their remarks.
  - Two questions for the owner are in its section 14: the sound of a desktop behind, and who may sign another person out.
  - Checked: every link inside the repository resolves, and the sentences of lock-and-sign-in.md that change are quoted word for word. Nothing was built or tried; what needs an image or a real machine is marked.
- 2026-12-27T04:00Z Both coordinators have read the draft and agree with the rule, the order and both picks. Their remarks are in: head 27e2435f9.
  - New: how one tells a copy of the locked screen from the real one (section 3), and what the sound of a desktop behind would cost (question 1).
  - Next: the two outside readers, started by the desktop's coordinator.
- 2026-12-27T04:38Z Two outside readers have read the page. The main results, agreed with the base system's coordinator:
  - one service alone changes who is in front, one change at a time.
  - A session starts locked, and the service says when it may open.
  - Memory for the sign-in screen and one password check is kept free from the second person on.
  - The page is being changed; then the two questions go to the owner.
- 2026-12-27T04:45Z The page is repaired after the two outside readings: branch `kit/t1939-several`, head d46e231c7, 396 lines (398 before).
  - All eleven points are in. Two are changed after a check against the source:
  - only the screen of the person who was picked takes keys at once, any other waits for a press;
  - the 10 s for a slow screen start again with each word, and a session that has gone silent is sent back.
  - The two questions for the owner stay, each with its added line.
  - Checked: the quoted sentences of the lock page word for word, links, tables, line lengths. No figure is newly measured.
- 2026-12-27T05:43Z asked: Several people can be signed in at once on one computer (your decision of the 26th). Two things in the design are yours to choose. (1) Somebody else comes to the front. Does the sound of the desktop behind stop? - It stops (my pick). Music pauses where it was, other sounds are silent. Whoever sits there has the speakers to themselves. The price: your alarm does not ring and a call goes silent while somebody else is in front. - It goes on. Good for music in a room, but the person in front cannot stop it, and it needs a sound service for the whole computer that we do not have. - Each person chooses for their own desktop. The same price as going on. (2) Who may sign out somebody else, whose desktop is behind? - An administrator, with their password (my pick). They can already end it by a restart. What the other person had not saved is lost. - Nobody. Then only a restart helps, and that ends the desktop of everybody. - Anybody with an account here. A child could end the work of a parent. The design itself is in desktop/compositor/docs/proposals/several-people.md, sections 1 to 3 for what a person sees. (1: Both as you picked: it stops, and an administrator; 2: Sound stops, but another answer on signing out; 3: Another answer on the sound; 4: Explain more)
- 2026-12-27T05:43Z The page is read by the coordinator and on main, with the base's sentence on the terminal's file. Its two questions are in the owner's inbox.
- 2026-12-27T06:34Z The base system's trial with two people on an image has ended, every check green (T1940). For the page, with the owner's two answers:
  - camera, microphone and speakers come back when the session is opened; what the login service hands over comes with the change of person
  - the whole person behind gets a smaller share of the processor, raised again as the first step of a change
  - pausing apps frees no memory by itself; that part is T1622's
  - signing out while another person stays signed in has to lead to the sign-in screen before a second sign-in is offered to anybody
  - if the sound behind is to stop, the desktop pauses the players itself and starts none again
- 2026-12-27T06:57Z The page has the results of the base system's trial with two people signed in (T1940):
  - what each device does when somebody else comes to the front, a smaller share of the processor for everything of the person behind, what a second desktop takes in memory, and that pausing apps alone frees nothing.
  - The coming of the greeter over somebody else's locked session moved from piece 3 to piece 4.
  - The two questions to the owner are unchanged.
- 2026-12-28T06:04Z priority: high
- 2026-12-28T06:11Z answered: option 1 (Both as you picked: it stops, and an administrator)
- 2026-12-28T07:01Z checked: The page is on main, agreed with the base system's coordinator, and both outside readers have read it
- 2026-12-28T07:01Z checked: What is the owner's to choose is answered and recorded
- 2026-12-28T07:01Z checked: The pieces are tasks, in order, in the plans of both areas
- 2026-12-28T07:01Z The page is agreed, the owner has answered (D265), and our pieces of its section 13 are tasks, in order: T2313 (the desktop says that it is locked; begun), T2314 (a desktop behind costs nothing), T2315 (the compositor's half of the change), T2316 (the locked screen shows the others), T2317 (memory, an administrator's sign-out, real screens). The base's are T1940, T2307 and those that its page names.
- 2026-12-28T07:04Z priority: cleared
- 2026-12-28T07:14Z done

## Result

How several people are signed in at once is written, agreed with the base and read by the owner: the sound of a desktop behind stops, and an administrator may sign that person out (D265). The building is in tasks of its own: T2313 to T2317 here, T1940 and T2307 in the base.
