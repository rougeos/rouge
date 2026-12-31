---
id: T2056
title: Apps: where the computer is, for an app the person allows
status: in-progress
owner: t2056-location
area: os
created: 2026-12-27
updated: 2026-12-30T02:59Z
blocked: Waits for the owner's answer on where our two small servers run (T2329). The design and both pages are ready.
parent: T1733
---

## Goal

An app in a sandbox can learn where the computer is, once the person allows it. Our browser needs this at its first release (D255, the owner on 2026-12-27).

Example: a map in the browser asks where you are.

Nothing in the image answers such a request today.

- First a page: what tells a place on a computer without GPS, what is sent to whom for it, and what works without sending anything.
- The question to the person and the sign of use follow the camera's and the microphone's (D87, T1733). It starts off.
- What is sent outside is the owner's to decide.

## Choice

How may the computer find out where it is, for an app you allowed to know (first our browser: "show my position" on a map)?

A PC has no GPS. It can hear the Wi-Fi boxes around it, and each has a fixed number. An outside service that holds a map of those numbers can say where that is. So the good way sends something out: the numbers of your box and your neighbors' boxes, which is enough to know your home.

What I recommend:

- Nothing is sent unless you want it. You type your town once in Settings, and allowed apps get that.
- A switch in Settings, "Find where I am by itself", off at first. On, it asks beaconDB, a free and open service run by one volunteer, and only while an allowed app is asking. The switch says what is sent and to whom.
- Apps get "about here", a square of about 5 km, never your front door. The cost: a map cannot start directions at your door, you type the street.
- Never Google's service. Its terms forbid showing the answer on anyone else's map.

Example: on a trip with the switch off, a map shows your home town until you change it. With it on, it finds the town you are in, if beaconDB knows the place. How often it does, nobody has measured; we would.

This is not urgent: what we build first is the same with every answer.

1. As recommended: a typed town, the look-up as a switch that starts off, and "about here" only
2. Only the typed town: nothing is ever sent, no switch
3. The look-up is on from the start for an app that was allowed
4. I answer point by point

Lean: 1

## Answer

- 2026-12-28T10:58Z option 4: I answer point by point; During onboarding we will offer to enable location services. If disabled, a location can manually be provided. If enabled, it goes through our cloud services that can rely on beacondb + geoIP and other signals to provide an approximate location (possibly google's services too, but that's a decision for another day).

## Done when

- [ ] A page says how the place is found, what leaves the computer for it, and what the owner has to decide
- [ ] A sandboxed app gets the place only after the person's yes, shown on an image

## Log

- 2026-12-27T14:57Z assigned: t2056-location
- 2026-12-27T14:57Z started
- 2026-12-27T14:57Z Started the first page: what tells a place without GPS, what is sent to whom, the design and the owner's questions. Reading the permission decisions and prior pages.
- 2026-12-27T14:58Z Read the decisions and the portal's Location interface and source (1.22.2): the portal asks GeoClue for the place and asks the person through the Access portal. Only GeoClue's library is in the image, not its service. Now the outside sources and their terms.
- 2026-12-27T15:00Z Read the sources' terms: Mozilla's service stopped taking third-party keys on 2024-06-12; beaconDB is the open successor (no key, run by one person, coverage per region unknown); Google's terms forbid showing its answer with a map that is not Google's. Chromium on Linux asks Google's network service by default. Writing the page.
- 2026-12-27T15:00Z First page written (build/t2056/page.md, not tracked). Recommendation: our own small service behind the Location portal, a typed town first, else Wi-Fi look-up at beaconDB only while an allowed app asks, about-here only. Two questions for the owner. Nothing built or tried.
- 2026-12-27T15:08Z asked: How may the computer find out where it is, for an app you allowed to know (first our browser: "show my position" on a map)? A PC has no GPS. It can hear the Wi-Fi boxes around it, and each has a fixed number. An outside service that holds a map of those numbers can say where that is. So the good way sends something out: the numbers of your box and your neighbors' boxes, which is enough to know your home. What I recommend: - Nothing is sent unless you want it. You type your town once in Settings, and allowed apps get that. - A switch in Settings, "Find where I am by itself", off at first. On, it asks beaconDB, a free and open service run by one volunteer, and only while an allowed app is asking. The switch says what is sent and to whom. - Apps get "about here", a square of about 5 km, never your front door. The cost: a map cannot start directions at your door, you type the street. - Never Google's service. Its terms forbid showing the answer on anyone else's map. Example: on a trip with the switch off, a map shows your home town until you change it. With it on, it finds the town you are in, if beaconDB knows the place. How often it does, nobody has measured; we would. This is not urgent: what we build first is the same with every answer. (1: As recommended: a typed town, the look-up as a switch that starts off, and "about here" only; 2: Only the typed town: nothing is ever sent, no switch; 3: The look-up is on from the start for an app that was allowed; 4: I answer point by point)
- 2026-12-28T10:58Z answered: option 4 (I answer point by point); During onboarding we will offer to enable location services. If disabled, a location can manually be provided. If enabled, it goes through our cloud services that can rely on beacondb + geoIP and other signals to provide an approximate location (possibly google's services too, but that's a decision for another day).
- 2026-12-28T11:11Z The owner decided the way (D467): offered at the first start; on, it goes through our own service; off, a typed place. Now a short page on that service, to be decided with T2329 (Q403).
- 2026-12-28T11:12Z Page on the location service written for Q403 (build/t2056/service-page.md, not tracked): same two machines as the online server, hourly counts only, DB-IP's free town table, no terms found at beaconDB. Three questions: place, writing to beaconDB's maintainer, name. Nothing built; no request to any location service.
- 2026-12-28T12:54Z The two pages are written. The next step is the coordinator's: the service's stages are placed in the plan once the owner has said where our small servers run (T2329).
- 2026-12-28T12:54Z blocked: Waits for the owner's answer on where our two small servers run (T2329). The design and both pages are ready.
- 2026-12-30T02:59Z The owner chose one Cloudflare Worker for our small services (D565, answered at T2329). The service that finds the place goes there too, after the one that says whether a computer is online.
