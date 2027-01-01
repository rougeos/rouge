---
id: T2362
title: Machine area: it opens only for a system that we signed
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-31T06:19Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T246
---

## Goal

The small encrypted area that holds the computer's accounts and networks opens only for a system that we signed (D110; spec 04, section 3.6.2).

Today the security chip gives its key to any system that is started on the computer. That is written in spec 26, section 18.3.

An administrator will be able to give a new password (D464), and the key for that lies in this area. So this comes before the first release that has it.

## Choice

Should a stolen PC keep its saved Wi-Fi passwords and its list of accounts secret, if the price is one extra sign-in now and then?

You are right, the first version assumed far too much. From the start:

What this is about. A computer with Rouge keeps a small locked store for things that belong to the computer and not to one person: the list of accounts and who is an administrator, the saved Wi-Fi passwords, the paired Bluetooth devices. It has to open before anybody signs in, or there would be no Wi-Fi and no names on the sign-in screen. So the PC's security chip opens it by itself at every start, without a password.

What "another system" is. Any other operating system started on the same PC, for example a Linux on a USB stick. Anybody who holds the PC can start one in a minute: a thief, a repair shop, somebody at a shared desk. A Windows installed beside Rouge is one too.

The problem. The chip does not look who is asking. Today it opens the store for that USB stick just as it does for Rouge. Whoever does this can read the Wi-Fi passwords and make themselves an administrator. People's own files stay shut: each person's password locks those.

The repair. We can tell the chip: open only when a Rouge that we signed was started. The chip knows that from a fingerprint it takes of how the PC started. Our updates are signed too, so they never cause a question.

Why it could then fail to open for you. That fingerprint covers some of the PC's own parts too, not only Rouge. So it can change although nothing is wrong: after an update of the PC's firmware, a change in its start-up settings, or with some docks and graphics cards. The chip cannot tell this from a break-in, so it keeps the store shut.

What you would see then. Before the usual sign-in screen: "How this computer starts has changed. An administrator needs to sign in once." An administrator's password can open the store as a reserve key, when the chip does not. You type your usual name and password, the PC restarts once, and all is as before. Nothing is lost and no recovery code is needed. Until then there is no Wi-Fi, and a Bluetooth keyboard does not work, so it takes a built-in keyboard or one with a cable. A dock asks only the first time, not each time you plug it in.

If no administrator is there, the PC cannot be used until one is. An administrator who forgot the password can use their recovery key.

What others do. Windows has the same with its disk encryption, and there it asks for a long recovery code after such a change. Ours asks for the usual password.

How often. Not known yet. We would count it on real PCs for two weeks before the first release. If it happens on ordinary days, I come back to you before anybody gets it.

Why now. It is no hurry for your M1: Macs have another chip, and this is about PCs. It has to be settled before other people get Rouge on a PC.

1. Yes, and an administrator has to sign in at that moment. In a family, a child whose PC asks this has to wait for a parent. (Recommended)
2. Yes, and anybody with an account can do it. Nobody waits. But then each account, a child's too, holds a key to the whole store, and could be used to make somebody an administrator.
3. No, leave it as it is. The PC never asks, and whoever holds it can read the Wi-Fi passwords and change the list of accounts.

Lean: 1

## Done when

- [ ] A page says what the key is bound to, and how a person gets back when a check no longer fits: an update, a rollback, new firmware, new start-up keys
- [ ] On virtual firmware a system that is not signed by us does not get the key, and ours does after an update and after a rollback
- [ ] Read by both outside readers before it lands

## Log

- 2026-12-29T10:33Z started
- 2026-12-29T11:08Z Comparing what the key can be bound to (a signed policy for the measured system, the Secure Boot state, or both), with a trial on virtual firmware; no change to the image.
- 2026-12-29T11:09Z Draft page written for the coordinator, with four choices for the owner; the trial is running.
- 2026-12-29T12:35Z Trial on virtual firmware done: bound to the Secure Boot state and our signed policy, our system gets the key after an update and a rollback; an unsigned or unvouched one does not. The signed policy alone is not enough. Page and choices are with the coordinator; a way back for a person has to be built first.
- 2026-12-29T12:36Z The page is written, and tried on a virtual computer with 13 starts. The computer's own encrypted area then opens after an update, after going back to the version before and with a new release key of ours. It stays shut for another system and with Secure Boot switched off.
  - When a check no longer fits, for example after some firmware updates, a person types a recovery key at the start. That way back has to be built first.
  - Both outside readers read the design now; then the choices go to the owner.
- 2026-12-29T12:42Z Both outside readers have read the design. What the key is bound to holds. A temporary key for planned changes is dropped.
  - They warn that everyday things, such as a docking station, can already change what the chip checks. So the second version of the page first asks how a person gets in with their name and password alone, so that a refusal harms nobody.
- 2026-12-29T12:55Z Second draft of the page after both outside readings: a refusal becomes one administrator sign-in and a restart, with no recovery key; that way back is the first piece to build. More trials on virtual firmware; two questions for the owner are with the coordinator.
- 2026-12-29T12:56Z asked: Should a computer keep its saved networks and accounts from other systems that are started on it, if that costs an extra sign-in now and then? The computer has a small encrypted area of its own. It holds the accounts, the saved Wi-Fi passwords and the paired devices. Today it opens for any system that somebody starts on this computer. We can have it open for ours alone. What a person would notice: after some changes, such as a firmware update or a new docking station, the start stops once with this: "How this computer starts has changed. An administrator needs to sign in once." They type their name and password as every day, the computer restarts once, and that's it. No recovery key, and nothing is lost. Until then there is no Wi-Fi, and a Bluetooth keyboard doesn't work, so a keyboard with a cable is needed. How often this happens we don't know yet. We would measure it on real computers for two weeks before the first release. The computer remembers up to three states, so a laptop with and without its dock asks only the first time. Who may sign in at that moment is the second half of the question. In a family, with "administrators only", somebody else has to wait for one. With "anybody", nobody waits, but then everyone with an account holds a key to all saved passwords and to the accounts. (1: Yes, and an administrator signs in (Recommended); 2: Yes, and anybody with an account may sign in; 3: No, never ask: it opens for any system, as today)
- 2026-12-29T12:56Z The second version of the page is written and read, with 14 more trials on a virtual computer. When the chip says no, an administrator signs in once with their normal password, and the computer restarts: no recovery key, and no account is lost.
  - That way back is built first, and it helps in any case: today a cleared chip or a new board loses the accounts. The question to the owner is in the inbox.
- 2026-12-29T12:56Z started
- 2026-12-29T14:17Z Built the first half of the way back, on a local branch: each administrator's folder now holds a key to the computer's encrypted area, and a small tool opens the area with it. Tried on a virtual computer with a cleared security chip; not reviewed or landed yet. The start-up screen is still to be built.
- 2026-12-29T14:18Z The first half is written: an administrator's own folder holds a key to the area, so that an administrator can open it when the computer's own key does not work. It is tried in a virtual machine and with two outside readers now. The screen for it is the second half.
- 2026-12-29T15:15Z Both outside readings judged; repairs made locally on the work branch, tests being run.
- 2026-12-29T15:33Z Review repairs committed locally on the work branch; the account service's tests pass. Not pushed.
- 2026-12-29T15:34Z The points of both outside readings are judged and the review points repaired. It goes into image 30, after two more tests and another trial in a virtual machine.
- 2026-12-29T16:23Z Work committed locally on the work branch; one virtual machine check is left for the next agent. Not pushed.
- 2026-12-29T16:23Z The first half is built and proven on a virtual machine with a test image: the whole way for an administrator, and a restart. Taking an administrator's rights away and erasing an account are handled too. The second half waits for the owner's answer.
- 2026-12-29T17:02Z Started the missing virtual machine run: the machine area made by the current script, and an older area with the new programs.
- 2026-12-29T17:14Z Virtual machine run done on the current head: new and older machine areas pass the administrator flow across restarts; an older area takes 12 administrators, and says so for a 13th. No code change.
- 2026-12-29T17:15Z The last run of the first half is done: a new installation and an older one both work, with accounts made, changed, erased and signed in to before and after a restart. It goes into image 30.
- 2026-12-31T06:17Z answered: Again, you're not giving me enough context to make a decision. What are "other systems"? When does that happen? Why does that happen? Why wouldn't we be able to unlock? I have 0 idea what you're talking about.
- 2026-12-31T06:19Z asked: Should a stolen PC keep its saved Wi-Fi passwords and its list of accounts secret, if the price is one extra sign-in now and then? You are right, the first version assumed far too much. From the start: What this is about. A computer with Rouge keeps a small locked store for things that belong to the computer and not to one person: the list of accounts and who is an administrator, the saved Wi-Fi passwords, the paired Bluetooth devices. It has to open before anybody signs in, or there would be no Wi-Fi and no names on the sign-in screen. So the PC's security chip opens it by itself at every start, without a password. What "another system" is. Any other operating system started on the same PC, for example a Linux on a USB stick. Anybody who holds the PC can start one in a minute: a thief, a repair shop, somebody at a shared desk. A Windows installed beside Rouge is one too. The problem. The chip does not look who is asking. Today it opens the store for that USB stick just as it does for Rouge. Whoever does this can read the Wi-Fi passwords and make themselves an administrator. People's own files stay shut: each person's password locks those. The repair. We can tell the chip: open only when a Rouge that we signed was started. The chip knows that from a fingerprint it takes of how the PC started. Our updates are signed too, so they never cause a question. Why it could then fail to open for you. That fingerprint covers some of the PC's own parts too, not only Rouge. So it can change although nothing is wrong: after an update of the PC's firmware, a change in its start-up settings, or with some docks and graphics cards. The chip cannot tell this from a break-in, so it keeps the store shut. What you would see then. Before the usual sign-in screen: "How this computer starts has changed. An administrator needs to sign in once." An administrator's password can open the store as a reserve key, when the chip does not. You type your usual name and password, the PC restarts once, and all is as before. Nothing is lost and no recovery code is needed. Until then there is no Wi-Fi, and a Bluetooth keyboard does not work, so it takes a built-in keyboard or one with a cable. A dock asks only the first time, not each time you plug it in. If no administrator is there, the PC cannot be used until one is. An administrator who forgot the password can use their recovery key. What others do. Windows has the same with its disk encryption, and there it asks for a long recovery code after such a change. Ours asks for the usual password. How often. Not known yet. We would count it on real PCs for two weeks before the first release. If it happens on ordinary days, I come back to you before anybody gets it. Why now. It is no hurry for your M1: Macs have another chip, and this is about PCs. It has to be settled before other people get Rouge on a PC. (1: Yes, and an administrator has to sign in at that moment. In a family, a child whose PC asks this has to wait for a parent. (Recommended); 2: Yes, and anybody with an account can do it. Nobody waits. But then each account, a child's too, holds a key to the whole store, and could be used to make somebody an administrator.; 3: No, leave it as it is. The PC never asks, and whoever holds it can read the Wi-Fi passwords and change the list of accounts.)
