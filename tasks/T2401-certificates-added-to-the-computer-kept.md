---
id: T2401
title: Certificates added to the computer: kept after a restart, and seen by every app
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-31T07:09Z
---

## Goal

A company or a school often has a certificate of its own, which a computer has to trust so that its internal sites open. This task finds out what happens with one on Rouge today, and settles where it is kept.

Two findings from T2355 on 2026-12-28:

- On the image, an added certificate is written to a folder that is made new at every start. So it is probably lost at a restart. That was read, not tried.
- Inside an app, some programs see an added certificate and others do not: those that check with GnuTLS or NSS do, `curl`, `openssl` and `wget` do not.

It matters first for organizations (specs/40-organizations.md). Nobody waits for it today.

## Choice

Who may add a company's or school's certificate to a computer?

What this is. When you open a bank's website, the computer checks its certificate, a proof that this really is the bank. It believes about 150 well-known organizations that hand out such proofs. A company or a school often makes its own proofs for its internal websites. Its computers have to be told to believe it, or those sites show a warning and do not open.

Why it is a delicate thing. Whoever is believed can also make a false proof for any other site, your bank's too. Some companies do that on purpose, to look for viruses in what their staff load. So one such certificate, added to a computer, can let its owner read the encrypted traffic of everybody who uses that computer.

When it matters. For people who use Rouge at work or at a school; at home hardly ever. No one can do it today, and nobody waits for it yet, so this has no hurry.

What others do. On Windows and on a Mac an administrator can add one.

What stays the same with each choice. It counts for every account on the computer. Everyone with an account is told when one is added, and Settings names it for as long as it is there. One that was added in Settings can be removed there again.

1. An administrator of the computer, in Settings, with their password each time. Later also an organization that manages many computers. This way a small company or a student with their own laptop can do it themselves. Its risk: somebody can be talked into it by a fraud on the phone. (Recommended)
2. Only an organization that manages the computer, never a person in Settings. Nobody can be talked into it. But a student with their own laptop cannot open the school's internal sites, and since we have no such management yet, nobody can until it is built.

Lean: 1

## Answer

- 2026-12-31T06:58Z option 1: An administrator of the computer, in Settings, with their password each time. Later also an organization that manages many computers. This way a small company or a student with their own laptop can do it themselves. Its risk: somebody can be talked into it by a fraud on the phone. (Recommended)

## Done when

- [x] It is checked on an image whether a certificate that was added is still there after a restart
- [x] Where added certificates are kept is decided and written in the state model's spec, with who may add one
- [x] What programs inside an app's sandbox see of it is written down, for each of the common ways to check a certificate

## Log

- 2026-12-29T16:14Z started
- 2026-12-29T16:16Z Trial in a virtual machine on an existing arm64 test image, with a certificate authority made for it.
- 2026-12-29T16:24Z Tried: a certificate that was added is gone after a restart. Inside apps GnuTLS and NSS see it; curl, openssl, wget and Python do not.
  - A proposal (where it is kept, who may add one, how apps get it) is with the coordinator.
- 2026-12-29T16:24Z checked: It is checked on an image whether a certificate that was added is still there after a restart
- 2026-12-29T16:24Z checked: What programs inside an app's sandbox see of it is written down, for each of the common ways to check a certificate
- 2026-12-29T16:24Z The coordinator's part of the proposal is settled, if the owner agrees that certificates may be added by hand:
  - Added certificates are kept in the computer's own encrypted area and applied at each start, so they outlast a restart, an update and a return to an older image.
  - An app sees them too, by a small patch of ours to Flatpak, and only on a computer where one was added.
  - One that has run out stays in the list and says so; nothing is removed by itself.
- 2026-12-29T16:24Z asked: A company or a school often needs its own certificate on a computer, so that its internal sites open. Whoever holds the key of such a certificate can read the encrypted traffic of every account on that computer. Who may add one? In both cases every account is told, and the network page names it for as long as it is there. Nobody waits for this today. (1: An administrator, in Settings, with their password each time; later an organization too (recommended); 2: Only an organization, through its own rules)
- 2026-12-31T06:19Z reworded: Who may add a company's or school's certificate to a computer? What this is. When you open a bank's website, the computer checks its certificate, a proof that this really is the bank. It believes about 150 well-known organizations that hand out such proofs. A company or a school often makes its own proofs for its internal websites. Its computers have to be told to believe it, or those sites show a warning and do not open. Why it is a delicate thing. Whoever is believed can also make a false proof for any other site, your bank's too. Some companies do that on purpose, to look for viruses in what their staff load. So one such certificate, added to a computer, can let its owner read the encrypted traffic of everybody who uses that computer. When it matters. For people who use Rouge at work or at a school; at home hardly ever. No one can do it today, and nobody waits for it yet, so this has no hurry. What others do. On Windows and on a Mac an administrator can add one. What stays the same with each choice. It counts for every account on the computer. Everyone with an account is told when one is added, and Settings names it for as long as it is there. An administrator can remove it. (1: An administrator of the computer, in Settings, with their password each time. Later also an organization that manages many computers. This way a small company or a student with their own laptop can do it themselves. Its risk: somebody can be talked into it by a fraud on the phone. (Recommended); 2: Only an organization that manages the computer, never a person in Settings. Nobody can be talked into it. But a student with their own laptop cannot open the school's internal sites, and since we have no such management yet, nobody can until it is built.)
- 2026-12-31T06:20Z reworded: Who may add a company's or school's certificate to a computer? What this is. When you open a bank's website, the computer checks its certificate, a proof that this really is the bank. It believes about 150 well-known organizations that hand out such proofs. A company or a school often makes its own proofs for its internal websites. Its computers have to be told to believe it, or those sites show a warning and do not open. Why it is a delicate thing. Whoever is believed can also make a false proof for any other site, your bank's too. Some companies do that on purpose, to look for viruses in what their staff load. So one such certificate, added to a computer, can let its owner read the encrypted traffic of everybody who uses that computer. When it matters. For people who use Rouge at work or at a school; at home hardly ever. No one can do it today, and nobody waits for it yet, so this has no hurry. What others do. On Windows and on a Mac an administrator can add one. What stays the same with each choice. It counts for every account on the computer. Everyone with an account is told when one is added, and Settings names it for as long as it is there. One that was added in Settings can be removed there again. (1: An administrator of the computer, in Settings, with their password each time. Later also an organization that manages many computers. This way a small company or a student with their own laptop can do it themselves. Its risk: somebody can be talked into it by a fraud on the phone. (Recommended); 2: Only an organization that manages the computer, never a person in Settings. Nobody can be talked into it. But a student with their own laptop cannot open the school's internal sites, and since we have no such management yet, nobody can until it is built.)
- 2026-12-31T06:58Z answered: option 1 (An administrator of the computer, in Settings, with their password each time. Later also an organization that manages many computers. This way a small company or a student with their own laptop can do it themselves. Its risk: somebody can be talked into it by a fraud on the phone. (Recommended))
- 2026-12-31T07:09Z checked: Where added certificates are kept is decided and written in the state model's spec, with who may add one
- 2026-12-31T07:09Z The owner's decision is recorded (D573): an administrator, in Settings, with their password each time; later an organization too. The state model's spec says where they are kept. Building it waits: nobody needs it yet.
