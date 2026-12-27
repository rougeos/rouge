---
id: T2096
title: Research: models that run on the computer itself, for the vision
status: in-progress
owner: t-local-models
area: os
created: 2026-12-27
updated: 2026-12-27T14:55Z
---

## Goal

A page for the vision: what the system could do with models that run on the computer itself, what the base would have to provide, and whether the approach of the owner's thread helps there.

The owner, 2026-12-27: "Take a look at this: https://www.reddit.com/r/rust/s/fQ5KaWprxQ the top comment appears to be explaining the approach. Maybe have an agent explore if there's anything interesting for a future vision piece around local models."

The thread is about a company's article of 2026-12-23, "Beating optimized CUDA by 18% with ordinary Rust" (https://www.vectorware.com/blog/beating-cuda-with-ordinary-rust/). It is about running ordinary Rust on a graphics card, not about models as such: a thread of the program becomes one group of 32 lanes on the card, and Rust's portable vector types fill those lanes.

The comments themselves could not be read: the site asks for proof of being a person, and that is not worked around. The article and the discussion of it elsewhere were read instead.

What is decided already: dictation runs on the machine (D146), its model is open (Q145). Nothing else about local models is.

It is research for later. Nothing is built from it, and it takes no time from the bricks.

## Done when

- [ ] The page says what runs well today on three kinds of computer (8 GB without a graphics card, a Mac with 16 GB, a PC with a 16 GB graphics card), each figure with its source and how it was measured
- [ ] It says what only an operating system can do here (one model shared by all apps, memory and battery, permissions, storage), with what is missing in our base for each
- [ ] The approach of the owner's thread is read and judged: what it does, on which cards it runs today, what is released, and whether it could serve us for models or for our own graphics work
- [ ] It ends in a short draft for the vision and at most three questions for the owner, each with a recommendation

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
