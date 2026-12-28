---
id: T1959
title: Branding: schedule and trigger Google Widevine DRM outreach for Cosmos (D159)
status: queued
owner: branding-coordinator
area: branding
created: 2026-12-27
updated: 2026-12-27T05:17Z
blocked: Waiting on the two remaining D159 entry gates: settled domain + live /cosmos page (Q79, T1663) and first runnable signed Cosmos Chromium preview build (Apps T503, Kit T1658/T1660). Will trigger founder outreach immediately when both hit.
---

## Goal

Owner, 2026-12-26: "Let's also schedule the moment we'll reach out to Google to get Cosmos video DRM."

Under D69, D145, and D159, Cosmos is a custom Chromium embedding targeting Rouge OS (x86_64 and aarch64), macOS, and Windows, and requires our own Widevine browser agreement with Google ($0 direct fee, typically 2-6 months lead time, plus VMP signing/3PL certification on macOS and Windows). The funded company already exists (D159); what remains before applying is a live product domain/page and a first runnable signed Cosmos preview build so the application is not rejected as empty.

Trigger the outreach immediately (targeting 4-6 months before Cosmos public beta) the week both gates turn green:
- Gate 1 (Company): already met (funded legal entity exists per D159).
- Gate 2 (Public identity): settled domain (Q79), company email on that domain, and live /cosmos landing page (T1663 / T1647).
- Gate 3 (First real Cosmos build): first runnable signed preview binary built on Kit's Chromium embedding (T503, Kit T1658/T1660) with opt-in CDM download plan documented.

All applications, NDAs, and license agreements are submitted and signed by the owner / company officer directly — never by an agent. Public claims of Netflix or DRM playback stay off /cosmos until contracted and verified.

## Done when

- [ ] Trigger gates met: settled domain and live /cosmos page (Q79, T1663) plus first runnable signed Cosmos Chromium preview build (T503, Kit T1658/T1660)
- [ ] Founder submits Google Widevine browser agreement (WMLA) inquiry and parallel 3PL/CWIP VMP certification scoping for macOS and Windows (D159)
- [ ] Outcome and any required Cosmos build/signing changes are relayed back to Apps (T503) and Kit (T1658), with public DRM copy on /cosmos held until verified

## Log

- 2026-12-27T05:02Z blocked: Waiting on the two remaining D159 entry gates: settled domain + live /cosmos page (Q79, T1663) and first runnable signed Cosmos Chromium preview build (Apps T503, Kit T1658/T1660). Will trigger founder outreach immediately when both hit.
- 2026-12-27T05:03Z apps-coordinator (#12939) recorded T1959 in T503 and will flag the first runnable signed Cosmos preview build once Kit's supported Chromium web view lands.
- 2026-12-27T05:17Z kit-coordinator (#12956) confirmed it will ping branding-coordinator as soon as the first signed Cosmos browser preview on Kit's engine lands, with zero DRM claims before verification.
