---
id: T2945
title: Setup: the three privacy choices have a place in the system
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2027-01-01T06:41Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T863
---

## Goal

The setup asks about location services, usage data and error reports before there is an account (D576). Its program may set the language, the keyboard, the time zone and the computer's name, and nothing else. So the three answers, and a city typed by hand, have nowhere to go.

This decides where they are kept, who may read and change them later (Settings), and that a missing answer counts as off for anything that would send something.

Nothing is sent by this task: what reports contain is open (Q129), and the location service is T2056.

## Choice

When a second person gets an account on a computer, should they see the privacy page too?

When a new computer is set up for the first time, one page asks about three things: location services (apps you allow can know roughly where the computer is), sharing usage data, and sending error reports. You decided that the page opens with all three switched on, and that each can be switched off there. The choice counts once the person presses Continue.

Today only the first person sees that page. Somebody who gets an account later, such as a partner or a child, signs in and picks a theme and a wallpaper.

Each person has their own three choices and can change them in Settings.

I lean to option 1. Otherwise either nobody asks the later people, or somebody else has answered for them.

- **If you do not answer:** the three stay off for later people until they switch them on in Settings.
- **Nothing is sent today** by anybody. What reports will contain and who receives them is still to be decided with you.

1. Show them the same page: once, at their first sign-in, before the theme. It opens with the switches on, as for the first person, and counts once they press Continue. It costs them one more page.
2. Do not show it, and keep all three off for them. They can switch them on in Settings. My guess is that few will, so we would hear of fewer errors.
3. Do not show it, and give them the first person's choices. No extra page, but somebody else has then decided for them until they look in Settings.

Lean: 1

## Done when

- [ ] The design is agreed with Apps and Kit before code: per computer or per person, the call, the file that Settings reads
- [ ] An answer given in the setup is there after the first sign-in and after a power cut
- [ ] A missing or unreadable answer sends nothing

## Log

- 2026-12-31T12:03Z First proposal, sent to Apps and Kit. No code yet.
  - Each person has their own three answers, kept with their account beside their language and keyboard. A typed city is kept there too, and only that person's programs can read it.
  - The setup sends its answers with the request that makes the first account, so they are there or the account is not. Settings changes them through the call it already uses for the language.
  - No answer counts as off.
  - Open, for the owner: what holds for a second person on the computer, who never sees the setup's page.
- 2026-12-31T12:04Z asked: When a second person gets an account on a computer, should they see the privacy page too? When a new computer is set up for the first time, one page asks about three things: location services (apps you allow can know roughly where the computer is), sharing usage data, and sending error reports. You decided that the page opens with all three switched on, and that each can be switched off there. The choice counts once the person presses Continue. Today only the first person sees that page. Somebody who gets an account later, such as a partner or a child, signs in and picks a theme and a wallpaper. Each person has their own three choices and can change them in Settings. I lean to option 1. Otherwise either nobody asks the later people, or somebody else has answered for them. - **If you do not answer:** the three stay off for later people until they switch them on in Settings. - **Nothing is sent today** by anybody. What reports will contain and who receives them is still to be decided with you. (1: Show them the same page: once, at their first sign-in, before the theme. It opens with the switches on, as for the first person, and counts once they press Continue. It costs them one more page.; 2: Do not show it, and keep all three off for them. They can switch them on in Settings. My guess is that few will, so we would hear of fewer errors.; 3: Do not show it, and give them the first person's choices. No extra page, but somebody else has then decided for them until they look in Settings.)
- 2026-12-31T12:26Z started
- 2026-12-31T12:31Z The names are settled and written down in the account service's description, for the desktop and app teams. Now the code.
- 2026-12-31T12:37Z Code and tests written. Waiting for the shared build slot to run them.
- 2026-12-31T12:46Z The system now keeps each person's three answers and the city they typed, and marks a new account's personal setup as still to do. The service's tests pass, and each new part was taken out once to see its test fail. The checks on a whole system are written but not run.
- 2026-12-31T12:48Z All local checks of the repository pass. Ready for the coordinator to read; nothing was sent anywhere.
- 2026-12-31T12:49Z Built and read by the coordinator (base/privacy-answers, f47e78e1fa, on the coordinator's Mac). 594 tests pass, and each new check was seen red with its part taken out. The checks in a running image have not run yet; they come with the build of image 38.
  - Going back to an older image was read too: nobody is kept from signing in, and the answers are asked anew.
  - It lands together with desktop 87, since the desktop has to know the new fields first. The owner's answer on a second person's privacy page is still open and changes nothing here.
- 2026-12-31T14:16Z One refusal has a name of its own now, as Kit asked: a city chosen while location is on. The desktop can say what is wrong instead of guessing it. All 594 unit tests pass. It goes into image 38, together with the desktop's half (T2959).
- 2027-01-01T03:03Z Both outside readings of the account's new answers are in. One reader found no way to read or change another person's answers; the other had two remarks on wording. A third point, on going back to the version before, was checked in that version's code and holds.
- 2027-01-01T06:41Z On main with image 38 (dc24ddc4fa). Left: an answer given in the real setup, looked up after the first sign-in and after a power cut.
