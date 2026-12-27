---
id: T246
title: Secure Boot: which signers we trust, and old signed boot images
status: done
owner: t246-signers
area: os
created: 2026-12-19
updated: 2026-12-27T03:22Z
---

## Goal

Say which signers a machine's Secure Boot list (db) may hold for our boot chain to mean anything, and what stops an older signed boot image from being started again.

Found by the outside review of T218:
- the boot stub accepts an add-on (extra kernel arguments) signed by any key in db, so a machine that keeps a third-party certificate authority there accepts add-ons we never signed;
- and any boot image we once signed stays startable, with whatever it lacked, until there is rollback protection.

Only TEST keys exist today, so nothing signed with a real key is affected yet: this must be settled before the first real key signs anything

## Choice

May the release key in GitHub be one that your offline key vouches for, and can withdraw?

You asked two things.

**Is the GitHub key much more likely to leak than the offline one?** Yes, I think so.
- The GitHub key is used at every release, on a machine that is not ours and that runs other people's code while it builds. Whoever can change our build, takes over an account of ours or breaks into GitHub could copy it, and we might not notice.
- The offline key is used perhaps once a year, for a minute, on a computer of yours. To leak, the stick itself must be stolen, together with its passphrase.

**How is the GitHub key withdrawn, if not by a new release?** It is by a release: you are right that nothing reaches people's computers in another way.
- You make a new release key and sign it with your offline key. You also sign a short notice, "refuse the old key".
- We publish an update signed with the new key, with the notice inside. Every computer accepts it at once, since your offline key vouches for the new one.
- When the computer has run the new version well, and the older version it keeps is a new one too, it hands the notice to its firmware. From then on the firmware refuses everything the old key ever signed, before any of our code runs. The thief cannot undo that, because only your offline key can.

**So what differs from what you decided before?** Both ways end in an update. With computers trusting the GitHub key directly, that update has to change the list of trusted keys in every computer's firmware: add the new key, then remove the old one. If this goes wrong, the computer does not start. With the offline key above it, that list never changes; there is only one more line in the list of refused keys, which firmware makers and Microsoft already use in this way.

**What neither way does:** a computer that gets no updates keeps trusting the stolen key.

What it costs you: your offline key is needed each time we replace the release key. That is once for each leak or serious hole, not once for each release. It works in virtual machines; a real computer's firmware is still to be tried. It must be settled before the first real key is made.

1. Yes: computers trust only my offline keys, and the GitHub key is issued by them (Recommended)
2. No: computers trust the GitHub key directly, as decided; replacing it means changing the trusted keys on every computer

Lean: 1

## Answer

- 2026-12-27T03:18Z option 1: Yes: computers trust only my offline keys, and the GitHub key is issued by them (Recommended); Ok. And so then we don't need to ship two github keys, we just need two offline keys so that we can still rotate?

## Done when

- [x] A proposal to the owner: which keys are enrolled on a machine we set up, and what we say about a machine that keeps the vendor's list
- [x] A proposal for rollback protection of signed boot images (what systemd-boot, the stub and the TPM offer in our version), with what it costs at each update
- [x] The limits that remain are written in spec 21 and in the decision record of T218

## Log

- 2026-12-19T07:52Z assigned: coordinator
- 2026-12-19T09:39Z From the delivery proposal (T214): nothing checks an image's signature before an update is staged (the container policy accepts anything; spec 21 section 8's second check is not built).
  - With public packages and TEST keys this is today's known state; it belongs with the signers question before any real key
- 2026-12-25T09:57Z assigned: t246-signers
- 2026-12-25T09:57Z started
- 2026-12-25T09:57Z Design begun: reading the specs, decisions, sealing code and the sources in our pinned versions
- 2026-12-25T10:03Z Sources read: systemd and bootc at our versions, TPM reference code, UEFI and Microsoft documents on card drivers and certificates
- 2026-12-25T10:03Z Design page and three questions written, with trials proposed and not run. Requirement found: the updater must refresh the boot loader by its signer, not only by version number, before any revocation
- 2026-12-25T10:04Z Coordinator accepted the direction; trials A, C, D (virtual machines only, TEST keys) approved and begun
- 2026-12-25T10:05Z The design is read and accepted as the direction. It is not a decision yet.
  - A computer trusts our two offline keys. The key that signs releases is a certificate they issue, one for each generation of releases.
  - Old releases with a serious fault are withdrawn by one small entry in the firmware's own block list, for a whole generation. A computer applies it only when both versions it keeps, and its boot loader, are newer, so going back and falling back keep working.
  - First it is tried on virtual firmware, then the owner is asked whether the online key may be issued by the offline one (it changes D121).
  - No boot loader signed by a third party for the first release.
- 2026-12-25T10:44Z Trial A, in virtual machines with test keys: with only the offline certificate trusted, images signed by either generation start; one entry appended to dbx from the running system refuses the older and leaves the newer. An update between generations leaves PCR 7 unchanged; a dbx change moves it at the next start. A refused boot loader or kernel image stops at the firmware, so the updater's conditions before withdrawing a generation are what keep a computer starting.
- 2026-12-25T10:44Z Trial C, in a virtual machine: the lockout counter was read over power cuts. Follow-up requirement, to be its own task: a power cut must not count as a failed try on the security chip before anything has a PIN. Details with the coordinator's design page.
- 2026-12-25T10:44Z Trial D, in a virtual machine: a container signature policy on the composefs path refuses an unsigned or wrongly signed image and accepts a rightly signed one, by the updater's call and by a typed bootc switch. Making it part of the system is a task of its own.
- 2026-12-25T10:47Z The design is read and accepted by the OS coordinator, with the results of the trials in virtual machines.
  - Left before the first real key: the generation certificates, the updater's half (it withdraws an old generation only when nothing the computer needs is that old), the check of an update's signature (T1546), and a try on a real computer's firmware with a person beside it.
  - The one question for the owner now is the shape of the keys. Which other signers a computer keeps is asked when the installer is designed.
- 2026-12-25T10:47Z asked: May the release key in GitHub be one that your offline key vouches for, and can withdraw? You decided that computers trust two keys: the one in GitHub that signs releases, and a second one you keep offline. The change: computers trust only offline keys of yours (two of them), and the key in GitHub works because your offline key has signed it. What it gives: if the GitHub key leaks, or old releases turn out to have a serious hole, one small signed notice from you makes every updated computer refuse everything that key signed. The list of trusted keys on people's computers never has to be changed. What it costs you: plugging in your offline key each time we replace the release key. That is rare, once for each serious hole or leak, not once for each release. It works in virtual machines. It is still to be tried on a real computer's firmware. It has to be settled before the first real key is made, because it cannot be changed cheaply afterwards. Everything else waits on nothing here. (1: Yes: computers trust only my offline keys, and the GitHub key is issued by them (Recommended); 2: No: computers trust the GitHub key directly, as decided; replacing it means changing the trusted keys on every computer)
- 2026-12-26T12:24Z answered: You think it's much more likely that the Github key leaks vs. the offline key? What would be the mechanism to invalidate the Github key if it's not a new OS release?
- 2026-12-26T12:25Z asked: May the release key in GitHub be one that your offline key vouches for, and can withdraw? You asked two things. **Is the GitHub key much more likely to leak than the offline one?** Yes, I think so. - The GitHub key is used at every release, on a machine that is not ours and that runs other people's code while it builds. Whoever can change our build, takes over an account of ours or breaks into GitHub could copy it, and we might not notice. - The offline key is used perhaps once a year, for a minute, on a computer of yours. To leak, the stick itself must be stolen, together with its passphrase. **How is the GitHub key withdrawn, if not by a new release?** It is by a release: you are right that nothing reaches people's computers in another way. - You make a new release key and sign it with your offline key. You also sign a short notice, "refuse the old key". - We publish an update signed with the new key, with the notice inside. Every computer accepts it at once, since your offline key vouches for the new one. - When the computer has run the new version well, and the older version it keeps is a new one too, it hands the notice to its firmware. From then on the firmware refuses everything the old key ever signed, before any of our code runs. The thief cannot undo that, because only your offline key can. **So what differs from what you decided before?** Both ways end in an update. With computers trusting the GitHub key directly, that update has to change the list of trusted keys in every computer's firmware: add the new key, then remove the old one. If this goes wrong, the computer does not start. With the offline key above it, that list never changes; there is only one more line in the list of refused keys, which firmware makers and Microsoft already use in this way. **What neither way does:** a computer that gets no updates keeps trusting the stolen key. What it costs you: your offline key is needed each time we replace the release key. That is once for each leak or serious hole, not once for each release. It works in virtual machines; a real computer's firmware is still to be tried. It must be settled before the first real key is made. (1: Yes: computers trust only my offline keys, and the GitHub key is issued by them (Recommended); 2: No: computers trust the GitHub key directly, as decided; replacing it means changing the trusted keys on every computer)
- 2026-12-27T03:18Z answered: option 1 (Yes: computers trust only my offline keys, and the GitHub key is issued by them (Recommended)); Ok. And so then we don't need to ship two github keys, we just need two offline keys so that we can still rotate?
- 2026-12-27T03:22Z The owner decided it (D440): computers trust two offline keys, and the key in GitHub is issued by one of them.
  - Their question with the answer, whether two keys in GitHub are then no longer needed and two offline ones are enough to rotate: yes. One key lies in GitHub at a time. When it has to be replaced, either offline key vouches for a new one and signs the notice that refuses the old one.
  - Written into spec 21 (sections 5, 6 and 7). What has to be built is T1937. Which other signers a computer keeps is written there too, in section 7.1.
- 2026-12-27T03:22Z checked: A proposal to the owner: which keys are enrolled on a machine we set up, and what we say about a machine that keeps the vendor's list
- 2026-12-27T03:22Z checked: A proposal for rollback protection of signed boot images (what systemd-boot, the stub and the TPM offer in our version), with what it costs at each update
- 2026-12-27T03:22Z checked: The limits that remain are written in spec 21 and in the decision record of T218
- 2026-12-27T03:22Z done

## Result

Decided by the owner (D440): a computer trusts two offline keys, and the one key in GitHub is issued by them. A leaked key, or old releases with a serious hole, are refused by one notice signed offline.

Spec 21 says how, and what neither this nor anything else stops. The building is T1937. Tried in virtual machines only.
