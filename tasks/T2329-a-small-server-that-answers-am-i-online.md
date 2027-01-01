---
id: T2329
title: A small server that answers "am I online?"
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-31T22:31Z
waiting: the owner
parent: T751
---

## Goal

A computer that joins a network can ask a small server of ours "am I online?" (D453, the owner, 2026-12-28 on T751: "Both as recommended").

The question has two halves: a plain web request, which a hotel's network can catch, and the same over HTTPS, which it cannot fake. Only a right HTTPS answer means online.

The program that asks comes first and is tried against a server that the test makes itself (T751). This task is the real server: where it runs, under which name, what it costs, and that it keeps nothing about a single request. Place, name and cost go to the owner with a recommendation before anything is set up.

## Choice

Under which name do computers reach our Cloudflare Worker?

The Worker is written and tested on our side. To put it on the internet I need a Cloudflare account that belongs to you, and a name.

The network a computer is on, a hotel's for example, can read this name. A name of its own does not tell it which system the computer runs. Buy it outside Cloudflare, so that we can move later without a new version of the system.

Cost: free up to about 3,000 computers. After that from 5 dollars a month, and about 30 at 100,000 computers. The name is a few dollars a year.

With a single Worker the menu cannot say 'No internet' when the line is dead; it goes on saying 'Connected'. A second small server elsewhere would bring that back, whenever you want it.

1. A plain name of its own, that does not say which system it is. You buy it, or ask me for three proposals first
2. A name under the project's own domain, like the website's
3. Later: computers go on without it, as today

Lean: 1

## Answer

- 2026-12-30T03:12Z wrote: We'll probably use a rougeos subdomain for now. No idea what you mean with the single worker vs two worker thing. You really need to explain all that better. Also, why the 3000 computers limit? Where does that even come from?

## Thread

- 2026-12-30T03:13Z agent: A subdomain it is. I will use online.rougeos.com unless you prefer another word. And one Worker is enough: forget the part about two.
  - What this is for. When your computer joins a network, it asks our Worker one tiny question. There are three outcomes:
  - The Worker answers: you are online.
  - Something else answers in its place: that is a hotel's sign-in page, and we offer to open it.
  - Nobody answers: the menu says 'No internet'.
  - Why I talked about two. The third outcome has a catch: if our own server were broken, every computer would wrongly say 'No internet'. With small rented computers that happens, so the old plan had two of them. A Worker runs in all of Cloudflare's data centers at once, so that reason is mostly gone. I had kept the old rule by mistake. I am changing it, so that 'No internet' works with the one Worker. It would be wrong only while Cloudflare itself is down, or on a network that blocks Cloudflare.
  - Where 3,000 comes from. It is not a limit of ours. Cloudflare's free plan answers 100,000 questions a day. I guessed that a computer asks about 30 times a day, each time it joins a network or wakes up. 100,000 divided by 30 is about 3,000 computers. The 30 is a guess, not a measurement. Past that, the plan at 5 dollars a month is enough for about 11,000 computers, and it grows slowly from there. Today the free plan is plenty.
  - The one thing I need from you: is rougeos.com already in a Cloudflare account of yours? If yes, I will write down the few clicks to put the Worker there. If not, that is the first step, and the website will need it too.
- 2026-12-30T03:16Z owner: Yes we already have the domain, but start by preparing the worker, we'll deploy later. Let's start a new private rouge-services monorepo in the model of Studio (using yarn and the way we organize things in Studio). Let me know when the worker is ready to deploy.
- 2026-12-30T03:17Z agent: Understood. I am setting up rouge-services, private, organized like Studio, with the Worker in it. Nothing gets deployed. I will write here when it is ready, with the steps.
- 2026-12-30T03:24Z agent: The Worker is ready to deploy. It is in the new private repository, rougeos/rouge-services, organized like Studio: yarn workspaces under packages/, Vite+, the shared settings package, the same checks. Its tests pass on GitHub.
  - When you want to deploy: the README has the eight steps under 'Deploying'. Two commands put it online at online.rougeos.com, the rest are switches on Cloudflare's site, and a last command says pass or fail.
  - One of those switches is for the whole domain, so you should know why. Computers ask once in plain http, on purpose: that is how a hotel's sign-in page is noticed. Cloudflare can send all plain http on to https ('Always Use HTTPS'), and it cannot make an exception for one name. So that switch stays off, and a rule of our own does the same for the website. Step 5 has it.
  - There is no hurry. No computer asks the Worker yet. Once it is online, I add its name to the system, and it comes with an image after that.
- 2026-12-31T12:13Z owner: Do you prefer to ship by github action, or should I just connect the repo in CF?
- 2026-12-31T12:14Z agent, state: Checking both ways against our repository, a few minutes
- 2026-12-31T12:15Z agent: Connect the repository in Cloudflare. Then no Cloudflare key has to be kept in GitHub, and every push to main goes online by itself once our checks pass.
  - In Cloudflare: Workers & Pages > Create > import a repository. When GitHub asks, allow only rouge-services, not all repositories.
  - Name of the Worker: rouge-services. It has to be exactly this, as in our settings file.
  - Production branch: main. Root directory: leave it empty.
  - Build command: yarn vp run -r check && yarn vp run -r test
  - Deploy command: yarn vp run @rouge/worker#deploy
  - Preview builds for other branches: off.
  - Before the first deploy, check that rougeos.com has no DNS record called online. The deploy makes it.
  - After it, five switches for the domain are left. They are steps 3 to 7 under 'Deploying' in the README. Step 4 turns off 'Always Use HTTPS', and step 5 puts the rule in its place that keeps the website on HTTPS, so do these two together.
  - What I tried: the checks, the tests and a deploy without sending it, from a clean copy on this Mac; all pass. Not tried: Cloudflare's own build machine, and whether the key it makes for itself may create the name online.rougeos.com. If the first deploy fails on that, tell me what it says.
  - Write here when it is online. I then test it from outside and put its name into the system.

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
- 2026-12-30T03:07Z Built on branch base/online-worker, not deployed: the Worker and a way for the asking program to use a server by its name. Tried on this computer alone; 35 program tests and 6 Worker tests pass.
  - With one Worker the computer cannot honestly say "No internet"; account and name go to the owner through the coordinator.
- 2026-12-30T03:07Z The Worker and the change to the program that asks are written (base/online-worker) and tested on our side: tried together without the internet, the answer was 'online'. Nothing is on the internet, and nothing changes in an image until a file there names the server.
  - One thing is lost with a single Worker: the menu cannot say 'No internet'. One silent server may be away itself, so the menu goes on saying 'Connected'. A hotel's sign-in page is still found.
  - Next: two outside readings of the change.
- 2026-12-30T03:07Z asked: Under which name do computers reach our Cloudflare Worker? The Worker is written and tested on our side. To put it on the internet I need a Cloudflare account that belongs to you, and a name. The network a computer is on, a hotel's for example, can read this name. A name of its own does not tell it which system the computer runs. Buy it outside Cloudflare, so that we can move later without a new version of the system. Cost: free up to about 3,000 computers. After that from 5 dollars a month, and about 30 at 100,000 computers. The name is a few dollars a year. With a single Worker the menu cannot say 'No internet' when the line is dead; it goes on saying 'Connected'. A second small server elsewhere would bring that back, whenever you want it. (1: A plain name of its own, that does not say which system it is. You buy it, or ask me for three proposals first; 2: A name under the project's own domain, like the website's; 3: Later: computers go on without it, as today)
- 2026-12-30T03:12Z answered: We'll probably use a rougeos subdomain for now. No idea what you mean with the single worker vs two worker thing. You really need to explain all that better. Also, why the 3000 computers limit? Where does that even come from?
- 2026-12-30T03:13Z The owner (2026-12-30): "We'll probably use a rougeos subdomain for now. No idea what you mean with the single worker vs two worker thing. You really need to explain all that better. Also, why the 3000 computers limit? Where does that even come from?"
  - So the name is a subdomain of the project's domain, for now.
- 2026-12-30T03:16Z Both outside readings are in and agree on the main points; they are being repaired. The program will ask the system's own name service directly, so that a hotel's answer is not remembered after the sign-in.
- 2026-12-30T03:17Z The owner (2026-12-30): "Yes we already have the domain, but start by preparing the worker, we'll deploy later. Let's start a new private rouge-services monorepo in the model of Studio (using yarn and the way we organize things in Studio). Let me know when the worker is ready to deploy."
  - So the Worker moves out of this repository, into the private one. The program that asks stays here.
- 2026-12-30T03:22Z The Worker is rewritten in TypeScript in a new local rouge-services repository, laid out as Studio is, for online.rougeos.com. Not pushed, not deployed.
  - From a clean clone: install, check, build and tests pass; the tests go red for a redirect and for a log line.
  - For the deploy: a Configuration Rule cannot turn off Always Use HTTPS or Bot Fight Mode for one name; both are set for the whole domain, with a Redirect Rule to keep the website on HTTPS (steps in its README).
- 2026-12-30T03:24Z The Worker is ready to deploy: private repository rouge-services, its checks green. The owner was told, as asked. The program that asks is still being repaired after the two readings.
- 2026-12-30T03:39Z Asking program on base/online-worker: it asks the system's resolver for the name itself, says "No internet" when the server is silent at every address, and the review points are repaired.
  - 40 tests pass; tried with the real resolver and no internet. Not yet run on a built image. The Worker moved to a repository of its own.
- 2026-12-30T03:39Z Coordinator: the review points of the asking program are repaired (base/online-worker, 7dfdf33391), 40 tests pass, and each repair was seen to matter. One thing is added now: a router that works while its line is down should read as no internet, not as not known. For that the network's own name server is asked one general question that names nothing of ours.
- 2026-12-30T04:10Z A router that is up with its line down now reads "No internet": when our name goes unanswered, the network's name server is also asked for the DNS root.
  - 46 tests pass; tried with the resolver of the system's own image.
- 2026-12-30T04:10Z The asking program is finished for image 32 (base/online-worker, 34c9fec125): a router that works while its line is down reads as no internet now. Tried with the name service that our image has. Not tried yet: in an image, and against the real Worker.
- 2026-12-31T12:15Z The owner, 2026-12-31: "Do you prefer to ship by github action, or should I just connect the repo in CF?"
  - Answered: connect it in Cloudflare, for that one repository, with our checks as the build step. No key is then kept in GitHub.
- 2026-12-31T22:31Z priority: cleared
