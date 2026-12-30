---
id: T2329
title: A small server that answers "am I online?"
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-30T02:59Z
parent: T751
priority: high
---

## Goal

A computer that joins a network can ask a small server of ours "am I online?" (D453, the owner, 2026-12-28 on T751: "Both as recommended").

The question has two halves: a plain web request, which a hotel's network can catch, and the same over HTTPS, which it cannot fake. Only a right HTTPS answer means online.

The program that asks comes first and is tried against a server that the test makes itself (T751). This task is the real server: where it runs, under which name, what it costs, and that it keeps nothing about a single request. Place, name and cost go to the owner with a recommendation before anything is set up.

## Choice

Two small services of ours need a computer on the internet to run on. Where, and under which name?

You decided on both on 28 December:
- "Am I online?" When a computer joins a network, it asks us one question. If no answer comes, the network menu in the menu bar says "No internet" instead of "Connected".
- "Where am I?" When an app that you allowed asks for your place, our service works out roughly where you are.
Both keep only how many questions came in each hour, and nothing about any single one.

a) Where they run.
- Recommended: two small rented computers, at two different companies, about 5 to 8 euros a month each. Two, because if a single one failed, every computer of ours would wrongly say "No internet". By our estimate they are enough for 100,000 computers and carry both services.
- The other way: two computers for each service, so four. That costs 10 to 16 euros a month more. Somebody who breaks into one service is then not on the computer of the other.
You would open the accounts at the two companies and pay for them. We set up the rest. If one of them closes or gets too expensive, we move, but we have to keep the old address for two years, because older versions of the system still ask there.
If you say yes, I come back with the names of two companies.

b) The name.
Every question carries the name of the server, and whoever runs the Wi-Fi in a hotel can read it. They cannot read what was asked or answered about your place.
- Recommended: a plain name, such as connection-check.example. It does not tell which system you use.
- The other way: a name with the project's name in it. Somebody who looks at their network recognizes it, and the hotel can tell what you run.

1. Two rented computers for both services, and a plain name
2. Two rented computers for both services, and a name with the project's name in it
3. Four computers, two for each service; I say which name
4. Later

Lean: 1

## Answer

- 2026-12-30T02:58Z wrote: We're doing none of this, we're going to use a single cloudflare worker for now.

## Done when

- [x] A short page: two or three places it could run, with the cost of each, what happens when it is away, and what its operator can see
- [ ] The owner has chosen the place and the name
- [ ] It answers from a pinned, public source in this repository, and keeps no line about a single request; both shown by a test
- [ ] A development image asks it, and the menu tells "No internet" from "Connected"

## Log

- 2026-12-28T10:58Z A page about the server is with the coordinator: what it has to do, the rule for its addresses, what happens when it is away, three kinds of place with their cost. The place and the name are the owner's to choose.
- 2026-12-28T11:11Z checked: A short page: two or three places it could run, with the cost of each, what happens when it is away, and what its operator can see
- 2026-12-28T11:11Z The page is written: two small rented machines at two companies are recommended, about 5 to 8 euros a month each. The question goes to the owner together with the one on where the location service runs (Q403, T2056).
- 2026-12-28T11:17Z asked: Two small services of ours need a computer on the internet to run on. Where, and under which name? You decided on both on 28 December: - "Am I online?" When a computer joins a network, it asks us one question. If no answer comes, the network menu in the menu bar says "No internet" instead of "Connected". - "Where am I?" When an app that you allowed asks for your place, our service works out roughly where you are. Both keep only how many questions came in each hour, and nothing about any single one. a) Where they run. - Recommended: two small rented computers, at two different companies, about 5 to 8 euros a month each. Two, because if a single one failed, every computer of ours would wrongly say "No internet". By our estimate they are enough for 100,000 computers and carry both services. - The other way: two computers for each service, so four. That costs 10 to 16 euros a month more. Somebody who breaks into one service is then not on the computer of the other. You would open the accounts at the two companies and pay for them. We set up the rest. If one of them closes or gets too expensive, we move, but we have to keep the old address for two years, because older versions of the system still ask there. If you say yes, I come back with the names of two companies. b) The name. Every question carries the name of the server, and whoever runs the Wi-Fi in a hotel can read it. They cannot read what was asked or answered about your place. - Recommended: a plain name, such as connection-check.example. It does not tell which system you use. - The other way: a name with the project's name in it. Somebody who looks at their network recognizes it, and the hotel can tell what you run. (1: Two rented computers for both services, and a plain name; 2: Two rented computers for both services, and a name with the project's name in it; 3: Four computers, two for each service; I say which name; 4: Later)
- 2026-12-30T00:54Z priority: high
- 2026-12-30T02:58Z answered: We're doing none of this, we're going to use a single cloudflare worker for now.
- 2026-12-30T02:59Z started
- 2026-12-30T02:59Z The owner's answer is recorded as D565: one Cloudflare Worker for now, for this service and for the one that finds the place.
  - Next: the Worker with its tests, run on our side only, and the change to the program that asks. It was written for servers at fixed addresses with certificates of our own; a Worker has neither.
  - Putting it on the internet needs the account and a name of ours. That is asked when the rest is ready.
- 2026-12-30T02:59Z Started: reading what Cloudflare's own documents say a Worker does, before the design.
