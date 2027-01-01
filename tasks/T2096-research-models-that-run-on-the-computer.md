---
id: T2096
title: Research: models that run on the computer itself, for the vision
status: done
owner: t-local-models
area: os
created: 2026-12-27
updated: 2027-01-01T02:41Z
---

## Goal

A page for the vision: what the system could do with models that run on the computer itself, what the base would have to provide, and whether the approach of the owner's thread helps there.

The owner, 2026-12-27: "Take a look at this: https://www.reddit.com/r/rust/s/fQ5KaWprxQ the top comment appears to be explaining the approach. Maybe have an agent explore if there's anything interesting for a future vision piece around local models."

The thread is about a company's article of 2026-12-23, "Beating optimized CUDA by 18% with ordinary Rust" (https://www.vectorware.com/blog/beating-cuda-with-ordinary-rust/). It is about running ordinary Rust on a graphics card, not about models as such: a thread of the program becomes one group of 32 lanes on the card, and Rust's portable vector types fill those lanes.

The comments themselves could not be read: the site asks for proof of being a person, and that is not worked around. The article and the discussion of it elsewhere were read instead.

What is decided already: dictation runs on the machine (D146), its model is open (Q145). Nothing else about local models is.

It is research for later. Nothing is built from it, and it takes no time from the bricks.

## Choice

Some AI models can run on the computer itself, without sending anything to a company's servers. May help from such models become part of our vision?

You asked on 27 December whether there is something in this for us. Research says yes. A yes builds nothing now and promises no date. It means that we plan for it, and that our website may name it as a goal.

What a computer can do by itself today:
- An ordinary laptop with 8 GB of memory: write down what you say, find a file by what it is about, shorten or translate a short text. The quality is modest.
- A computer with a 16 GB graphics card: also an agent that does a job of many steps, such as sorting a folder of invoices. It then takes most of the computer.

The text for the vision:

"Help that stays on your computer. Speak instead of typing, find a file by what it is about, have a text shortened or translated: these work without sending anything away, and without a connection once set up. The computer keeps one copy of each model, and every app asks to use it, as it asks for the camera. When you need the memory or the battery for something else, the model gets out of the way. What runs depends on your computer, and we say so plainly."

Three rules go with it:

a) The system runs the model, and apps ask the system.
Example: a mail app and a notes app both shorten texts. They use the same model, which was downloaded once.
- Recommended: yes. An app may still bring its own.
- The other way: every app brings its own. Less work for us, but each one takes several GB on the disk and in memory.

b) Everybody who uses the computer shares that one copy.
- Recommended: yes. A model contains nothing about you. What is made from your files, such as the list that finds them by content, stays in your own encrypted folder.
- The other way: one copy for each person. It only costs disk space.

c) If the computer is too weak for something, your text does not go to an online service by itself.
- Recommended: that is right. You are told that it does not run here. You can add an online service yourself, and its name is then shown each time it is used.
- The other way: it goes online by itself. That works on every computer, but your text leaves it without your having decided so.

1. Yes, with the three rules as recommended
2. Yes, but I answer a, b and c myself
3. Not in the vision for now

Lean: 1

## Answer

- 2026-12-31T00:54Z option 1: Yes, with the three rules as recommended; We will also let you seamless interact with downloaded local models in Agents.

## Done when

- [x] The page says what runs well today on three kinds of computer (8 GB without a graphics card, a Mac with 16 GB, a PC with a 16 GB graphics card), each figure with its source and how it was measured
- [x] It says what only an operating system can do here (one model shared by all apps, memory and battery, permissions, storage), with what is missing in our base for each
- [x] The approach of the owner's thread is read and judged: what it does, on which cards it runs today, what is released, and whether it could serve us for models or for our own graphics work
- [x] It ends in a short draft for the vision and at most three questions for the owner, each with a recommendation

## Log

- 2026-12-27T14:54Z reworded the goal; it was:
  - A page for the vision: what the system could do with models that run on the computer itself, and what the base would have to provide.
  - The owner, 2026-12-27: "Take a look at this: https://www.reddit.com/r/rust/s/fQ5KaWprxQ the top comment appears to be explaining the approach. Maybe have an agent explore if there's anything interesting for a future vision piece around local models."
  - The thread cannot be read by our tools (the site refuses them, and that is not worked around). Its approach is added once the owner has pasted its text or the project's link. The rest does not wait for that.
  - What is decided already: dictation runs on the machine (D146), its model is open (Q145). Nothing else about local models is.
  - It is research for later. Nothing is built from it, and it takes no time from the bricks.
- 2026-12-27T14:54Z reworded item 3 of 'Done when'; it was: The approach of the owner's thread is read and judged: what it does, what it costs, whether it is new
- 2026-12-27T14:55Z started
- 2026-12-27T14:55Z Started: read the vision and the task. Next: the article, the specs that touch models (permissions, storage, memory), then what runs on three kinds of computer today.
- 2026-12-27T14:58Z Read the article, its SIMD and std posts and the discussion, and the specs on permissions, storage and memory. Gathered figures for dictation, text, search and agent models on the three computers, and what Apple, Google, Microsoft and Ubuntu do. Next: write the page.
- 2026-12-27T14:59Z Page written. It concludes: local models are worth a vision piece, and its substance is the system's part (one shared model service, a permission, memory given back, one signed copy), with dictation as the first user; the article's approach is not useful to us now (Nvidia only, nothing released, no model results). Three questions for the owner are drafted with recommendations.
- 2026-12-27T15:08Z asked: Models that run on the computer itself: may this go into the vision, as below? What the research found, in short: - Dictation and search by meaning run well even on an 8 GB laptop without a graphics card. Short text work runs there with modest quality. - An agent that does real work needs a 16 GB graphics card, and then takes most of the computer. - The post you sent makes hand-written programs faster on Nvidia cards. It has no results for models and nothing to download yet, so it is something to watch. A free program (llama.cpp) already runs models on Nvidia, AMD, Intel and Apple graphics. - What nobody on Linux does whole, and only a system can: one model for all apps, a permission to use it, its memory given back when an app or a game needs it, one signed copy on the disk. The draft for the vision: "Help that stays on your computer. Speak instead of typing, find a file by what it is about, have a text shortened or translated: these work without sending anything away, and without a connection once set up. The computer keeps one copy of each model and every app asks to use it, as it asks for the camera. When you need the memory or the battery for something else, the model gets out of the way. What runs depends on your computer, and we say so plainly." Three points in it are yours to decide. My recommendation for each: - a) The system runs models for apps: yes, for dictation, short text and search. An app may still bring its own. Example: a mail app and a notes app ask the same model, one download and one switch each. - b) One copy of a model for the whole computer, not one per person: yes. A model holds nothing about anybody. What is made from your files, such as the search index, stays in your own encrypted folder. - c) A request never goes to an online service by itself when the computer is too weak. If you add such a service, you see its name each time it is used. Nothing is built for this now. Dictation, already decided, would be its first user. (1: Yes, with all three points as recommended; 2: Yes, but I answer point by point; 3: Not in the vision yet)
- 2026-12-27T15:08Z checked: The page says what runs well today on three kinds of computer (8 GB without a graphics card, a Mac with 16 GB, a PC with a 16 GB graphics card), each figure with its source and how it was measured
- 2026-12-27T15:08Z checked: It says what only an operating system can do here (one model shared by all apps, memory and battery, permissions, storage), with what is missing in our base for each
- 2026-12-27T15:08Z checked: The approach of the owner's thread is read and judged: what it does, on which cards it runs today, what is released, and whether it could serve us for models or for our own graphics work
- 2026-12-27T15:08Z checked: It ends in a short draft for the vision and at most three questions for the owner, each with a recommendation
- 2026-12-27T15:11Z Two sources more, from the daily reading (T2103): open models small enough for a laptop stay about 11 months behind the best ones, on one institute's index, measured on a Mac with 48 GB (https://epoch.ai/data-insights/laptop-open-models-eci-gap); and one person's report on two of them (https://devnull.land/qwen4-glimmer-dec).
  - They fit the page: short jobs run on the computer itself, an agent that does real work is another matter.
- 2026-12-28T11:16Z reworded: Some AI models can run on the computer itself, without sending anything to a company's servers. May help from such models become part of our vision? You asked on 27 December whether there is something in this for us. Research says yes. A yes builds nothing now and promises no date. It means that we plan for it, and that our website may name it as a goal. What a computer can do by itself today: - An ordinary laptop with 8 GB of memory: write down what you say, find a file by what it is about, shorten or translate a short text. The quality is modest. - A computer with a 16 GB graphics card: also an agent that does a job of many steps, such as sorting a folder of invoices. It then takes most of the computer. The text for the vision: "Help that stays on your computer. Speak instead of typing, find a file by what it is about, have a text shortened or translated: these work without sending anything away, and without a connection once set up. The computer keeps one copy of each model, and every app asks to use it, as it asks for the camera. When you need the memory or the battery for something else, the model gets out of the way. What runs depends on your computer, and we say so plainly." Three rules go with it: a) The system runs the model, and apps ask the system. Example: a mail app and a notes app both shorten texts. They use the same model, which was downloaded once. - Recommended: yes. An app may still bring its own. - The other way: every app brings its own. Less work for us, but each one takes several GB on the disk and in memory. b) Everybody who uses the computer shares that one copy. - Recommended: yes. A model contains nothing about you. What is made from your files, such as the list that finds them by content, stays in your own encrypted folder. - The other way: one copy for each person. It only costs disk space. c) If the computer is too weak for something, your text does not go to an online service by itself. - Recommended: that is right. You are told that it does not run here. You can add an online service yourself, and its name is then shown each time it is used. - The other way: it goes online by itself. That works on every computer, but your text leaves it without your having decided so. (1: Yes, with the three rules as recommended; 2: Yes, but I answer a, b and c myself; 3: Not in the vision for now)
- 2026-12-31T00:54Z answered: option 1 (Yes, with the three rules as recommended); We will also let you seamless interact with downloaded local models in Agents.
- 2026-12-31T00:55Z done
- 2027-01-01T02:41Z A figure to compare with, from a blog of 31 December and not checked by us: a small model for coding runs at 70 to 80 tokens a second on an M4 with 24 GB, under macOS. We have none of our own on Linux yet.

## Result

The owner said yes on December 30, with the three rules as recommended, and added that downloaded models can be used in the Agents app.
  - Recorded as D572, and the text is in the vision.
  - It is a goal: nothing is built, and it takes no time from the move to the first Mac.
  - The part in the Agents app is with Apps.
