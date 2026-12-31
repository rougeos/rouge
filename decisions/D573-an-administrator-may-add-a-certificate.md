---
id: D573
title: An administrator may add a company's or school's certificate to a computer, with their password each time
status: decided
date: 2026-12-31
decided_by: owner on the OS coordinator's proposal
supersedes: []
superseded_by: []
refined_by: []
refines: [D35]
specs:
  - specs/04-state-model.md
  - specs/40-organizations.md
---

# D573: Who may add a certificate to a computer

An administrator of the computer may add the certificate of a company or a school in Settings, and types their password each time. Later an organization that manages many computers can do it too, through its own signed rules.

**Status:** decided on 2026-12-31 by the owner, answering task T2401. Nothing is built yet, and nobody waits for it today.

## Context

When a website is opened, the computer checks its certificate, a proof that the site is who it says it is. It believes about 150 well-known organizations that hand out such proofs. Companies and schools often make their own proofs for their internal websites, and those sites open only on a computer that was told to believe the maker.

Whoever is believed can also make a false proof for any other site. Some companies do that on purpose, to look for viruses in what their staff load. So a certificate that is added to a computer can let its owner read the encrypted traffic of everybody who uses that computer.

A trial on our image showed that a certificate added by hand today is gone after a restart, and that only some of the programs in an app's sandbox believe it.

## The options

- **An administrator, in Settings, with their password each time; later an organization too (chosen).** A small company, or a student with their own laptop, can do it themselves. As on Windows and macOS, an administrator can add one. The risk: somebody can be talked into it by a fraud on the phone.
- **Only an organization that manages the computer.** Nobody can be talked into it. But a student with their own laptop could not open the school's internal sites, and since we have no such management yet, nobody could until it is built.

## What holds with it

- It counts for every account on the computer.
- Everyone with an account is told when one is added, and Settings names it for as long as it is there.
- One that was added in Settings can be removed there again. One that came with an organization's rules goes with those rules.

## Details that are the coordinator's

- No app and no agent can add one, and opening a file does not do it either. It is only done in Settings.
- The added certificates are kept in the computer's own encrypted area, beside the saved Wi-Fi networks, and put in place at each start. So they last over a restart, an update and a return to an older version, and a factory reset removes them.
- Apps in a sandbox believe them too. That needs a small change of ours to Flatpak, which does something only on a computer where one was added.
- One that has run out stays in the list and says so. Nothing is removed by itself, so that the reason why a site stops opening can be seen.

## What it costs

- An administrator can be deceived into adding one. The password, the plain words before it and the notice to every account make that harder, not impossible.
- One more kind of thing in the small list of what a computer shares between its accounts (D35).
- A patch to Flatpak that we carry.

## Links

- [specs/04-state-model.md](../specs/04-state-model.md), section 3.5
- [specs/40-organizations.md](../specs/40-organizations.md), section 5
- [D35](D035-share-wifi-bluetooth.md), what a computer shares between its accounts
