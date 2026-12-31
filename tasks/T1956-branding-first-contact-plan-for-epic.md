---
id: T1956
title: Review the draft email to Epic about anti-cheat software in Linux games
status: in-progress
owner: branding-coordinator
area: branding
created: 2026-12-27
updated: 2026-12-31T06:57Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Read Epic's two official Easy Anti-Cheat Linux v2 announcements (E1 and E2) in a browser first, since automated tools were blocked from fetching them.

Owner, 2026-12-27 (answering T1668, recorded as D441): "Yes, keep the door open. Send a message to the branding coordinator so that we plan on reaching out to Epic sooner rather than later." and: "No, we won't change the rule."

Prepare a founder-reviewed first-contact plan for Epic Games covering whom to contact, by which door, when to send, and what we can truthfully say about our development images today without overclaiming or weakening D413.

Nothing is sent to Epic before the owner has seen and approved the exact text. No web form is submitted and no terms are accepted by an agent.

Public website claims stay strictly at zero: no "runs Fortnite", no "works with anti-cheat", and no naming of Epic anywhere on web/.

## Choice

Should we keep the draft email to Epic’s Linux gaming team, revise it or put it on hold?

Some multiplayer games use Epic’s software to detect cheating. Epic’s Linux guide describes how a game running in a restricted space called a sandbox talks to a separate service on the computer.

We’re building the system to keep third-party software inside a sandbox. You chose to ask if Epic could keep all its code there and let the operating system do the checks it needs. We don’t know if Epic can support that.

Open “Private Epic draft” in the Branding chat. Section 1 links to the two posts to read and section 2 has the email. Please keep the draft private.

Only you send the email. On the day you want to send it, message me in the Branding chat first. I’ll recheck the technical details with the OS team and report back.

1. I’ve read both posts. Keep the draft as written.
2. Revise the draft and bring it back for review. I’ll describe the changes below.
3. Put this on hold until I reopen it.

## Done when

- [ ] Owner has read Epic's two official EAC Linux v2 announcements (E1 and E2) in a browser
- [ ] Owner has approved or edited the Stage 1 outreach channel, timing, and email text before anything is sent
- [ ] Any follow-up technical requirements from Epic are logged back to OS (D441) while public website claims remain at zero

## Log

- 2026-12-27T04:54Z started
- 2026-12-27T04:55Z asked: First-contact plan for Epic Games on Easy Anti-Cheat Linux v2 (D441). Nothing will be sent, no form filled in, and no terms accepted until you review and approve the exact text. (1) Read Epic's two official posts first (automated tools were blocked): - E1 (Oct 2026): https://onlineservices.epicgames.com/news/introducing-easy-anti-cheat-linux-v2 - E2 (Dec 2026): https://onlineservices.epicgames.com/news/eac-linux-v2-brings-fortnite-to-linux-in-beta (2) Whom and by which door: - Primary official channel: linux-gaming@epicgames.com (Epic's published direct address for Linux distribution maintainers on EAC Linux v2; small distros such as CachyOS and Omarchy have already coordinated through this track). - Sender: founder directly once you review the draft (full draft email saved in the private comms workspace as 12-epic-games-eac-outreach.md). (3) Proposed two-stage timing: - Stage 1 (sooner — exploratory engineering email, no key-list request yet): Ask the single architectural question that decides whether EAC v2 can ever fit D413/D441 — namely whether an immutable, hardware-attested OS where zero third-party code can run outside a sandbox at all can satisfy EAC v2 without an unsandboxed host daemon, and what Epic looks for when we later cut production signing keys (D440). - Stage 2 (later, only if Stage 1 shows a viable path): Submit production signing keys (D440), remote attestation details, and reproducible build verification once built. (4) What we truthfully say we have vs. do NOT claim yet: - True in development images today: immutable from-source BuildStream OS, signed and locked-down kernel (lockdown=integrity), signed modules enforced, BPF LSM active, kexec disabled (KX1), IOMMU enforced without passthrough (DM1), TPM 2.0 required by the product (D188), measured boot into TPM. - Explicitly NOT built yet (stated plainly): real production signing keys (D440), third-party remote boot attestation, and blocking enforcement of D413 (logs only in test builds today). - Non-negotiable rule (D413/D441): only the OS's own programs run outside a sandbox; we will not weaken that rule. - Public website claims stay at zero (no Fortnite, no anti-cheat, no naming Epic on web/). How would you like to proceed? (1: Approve Stage 1 exploratory email to linux-gaming@epicgames.com after I read E1/E2 and review the draft text; 2: Wait until the final OS name and domain (Q79) are settled before sending Stage 1; 3: Wait until production signing keys (D440) and remote attestation are ready before contacting Epic; 4: I have edits or a different contact approach)
- 2026-12-27T04:56Z reworded: First-contact plan for Epic Games on Easy Anti-Cheat Linux v2 (D441). Nothing will be sent, no form filled in, and no terms accepted until you review and approve the exact text (and os-coordinator verifies every technical sentence against main on that day). (1) Read Epic's two official posts first (automated tools were blocked): - E1 (Oct 2026): https://onlineservices.epicgames.com/news/introducing-easy-anti-cheat-linux-v2 - E2 (Dec 2026): https://onlineservices.epicgames.com/news/eac-linux-v2-brings-fortnite-to-linux-in-beta (2) Whom and by which door: - Primary official channel: linux-gaming@epicgames.com (Epic's published direct address for Linux distribution maintainers on EAC Linux v2; small distros such as CachyOS and Omarchy have already coordinated through this track). - Sender: founder directly once you review the draft (full draft email saved in the private comms workspace as 12-epic-games-eac-outreach.md). (3) Proposed two-stage timing: - Stage 1 (sooner — exploratory engineering email, no key-list request yet): Ask whether a system that will be able to show, through the security chip, that it started unchanged — and where the OS will prevent any foreign code from running outside a sandbox at all (D413/D441) — can satisfy EAC v2 without an unsandboxed host daemon, and what Epic looks for when we later cut production signing keys (D440). - Stage 2 (later, only if Stage 1 shows a viable path): Submit production signing keys (D440), external boot verification details, and reproducible build verification once built. (4) What we truthfully say we have vs. decided/planned (checked with os-coordinator): - True in development images today: immutable from-source BuildStream OS, signed and locked-down kernel (lockdown=integrity) and enforced signed modules (with test keys only today), BPF LSM active, kexec disabled (KX1), IOMMU enforced without passthrough (DM1), and start-up measured into the security chip (nothing outside can check it yet). - Decided or planned, NOT built or enforced yet: TPM 2.0 requirement (D188 — decided, not enforced by the installer yet), production signing keys (D440), external verification of an unchanged start, and blocking enforcement of D413 (currently written down / logs only in test builds, refuses nothing yet). - Non-negotiable rule (D413/D441): only the OS's own programs will run outside a sandbox; we will not weaken that rule. - Public website claims stay at zero (no Fortnite, no anti-cheat, no naming Epic on web/). How would you like to proceed? (1: Approve Stage 1 exploratory email to linux-gaming@epicgames.com after I read E1/E2 and review the draft text; 2: Wait until the final OS name and domain (Q79) are settled before sending Stage 1; 3: Wait until production signing keys (D440) and external boot verification are ready before contacting Epic; 4: I have edits or a different contact approach)
- 2026-12-31T00:08Z answered: option 1 (Approve Stage 1 exploratory email to linux-gaming@epicgames.com after I read E1/E2 and review the draft text); - Find a way to read the pages. Use a browser if needed. Ardia has CLI tooling. - Always only draft emails, I send. - We could make it so that this is only for TPM + SecureBoot enabled machines (and let apps know otherwise).
- 2026-12-31T00:08Z The owner chose the exploratory draft on December 30 and will send it personally. Checking both announcements and the contact route before preparing the text.
  - The owner suggested limiting support to machines with TPM and Secure Boot enabled and telling apps when unavailable. This is a proposal.
- 2026-12-31T00:09Z Read both announcements in Ardia and confirmed the maintainer address in both. The owner’s own reading and review of the draft are still open.
  - Epic’s October 14 requirements include TPM 2.0 and Secure Boot, recognized signing keys, measured boot, signed kernels and modules, and additional kernel and device checks.
  - The December 2 FAQ confirms a service during play with eBPF. Neither post specifies its full privileges or whether Epic would accept a sandboxed alternative.
- 2026-12-31T00:10Z Asked OS to verify the technical wording of the proposed email against main and Communications to update the private draft. No email or form was sent to Epic.
- 2026-12-31T00:10Z Epic’s player guide has a separate Flatpak section. It tells players to install the EAC Helper so the game can talk to a system service.
  - That covers a sandboxed game. The open question is whether all of Epic’s code can stay sandboxed while the OS provides the checks. The revised draft asks that directly.
  - https://www.easy.ac/support/articles#linux-setup
- 2026-12-31T00:10Z OS checked the draft against main at 0505759106. The draft now says explicitly that sandbox enforcement is still in development. Reporting missing prerequisites to apps remains a proposal.
  - Epic’s October FAQ confirms systemd and eBPF. The Flatpak guide requires an administrator for installation. It does not say what rights the service retains while a game runs.
- 2026-12-31T00:11Z OS confirmed the final wording against main at 0505759106 on December 30 Pacific time. The same check applies again if the owner sends it on a different day.
  - The proposed TPM requirement would exclude Apple silicon Macs from games requiring this protection. No change to the OS requirements or the sandbox rule was made.
- 2026-12-31T00:12Z Verified the private draft against the exact text that OS reviewed. Both announcements and the Flatpak guide are linked above it. No one has contacted Epic.
  - Reviewed the wording of the question with a fresh reader. The owner’s answer concerns the draft only.
- 2026-12-31T00:12Z asked: Would you keep the draft email to Epic’s Linux gaming team as written, request edits, or put it on hold?
  - On December 30 you chose to ask whether Epic’s anti-cheat software could work without installing any of Epic’s software outside the game’s sandbox.
  - Only you send the email.
  - The branding coordinator’s chat links to the private draft. Section 1 links to Epic’s October 14 requirements and December 2 announcement. Section 2 has the email. Please keep the email itself private.
  - (1: I read both posts. Keep the draft as written.; 2: I want changes to the draft; 3: Put this on hold)
- 2026-12-31T06:57Z reworded the title; it was: Branding: first-contact plan for Epic Games on Easy Anti-Cheat Linux v2 (D441)
- 2026-12-31T06:57Z reworded: Should we keep the draft email to Epic’s Linux gaming team, revise it or put it on hold?
  - Some multiplayer games use Epic’s software to detect cheating. Epic’s Linux guide describes how a game running in a restricted space called a sandbox talks to a separate service on the computer.
  - We’re building the system to keep third-party software inside a sandbox. You chose to ask if Epic could keep all its code there and let the operating system do the checks it needs. We don’t know if Epic can support that.
  - Open “Private Epic draft” in the Branding chat. Section 1 links to the two posts to read and section 2 has the email. Please keep the draft private.
  - Only you send the email. On the day you want to send it, message me in the Branding chat first. I’ll recheck the technical details with the OS team and report back.
  - (1: I’ve read both posts. Keep the draft as written.; 2: Revise the draft and bring it back for review. I’ll describe the changes below.; 3: Put this on hold until I reopen it.)
