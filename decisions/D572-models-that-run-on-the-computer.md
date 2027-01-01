---
id: D572
title: Help from models that run on the computer itself is part of the vision, with one shared copy and nothing sent away by itself
status: decided
date: 2026-12-30
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D146]
specs:
  - specs/00-vision.md
  - specs/05-agent-runtime.md
---

# D572: Help from models that run on the computer itself

Help from AI models that run on the computer, without sending anything away, is part of what Rouge wants to be. The system runs such a model and apps ask the system for it. Everybody who uses the computer shares one copy. A request never goes to an online service by itself. A person can also use the models they downloaded in our Agents app.

**Status:** decided on 2026-12-30 by the owner, on task T2096. It is a goal. Nothing is built, there is no date, and it takes no time from the work before it.

## The decision, in the owner's words

The owner chose "Yes, with the three rules as recommended", and added:

> "We will also let you seamless interact with downloaded local models in Agents."

The text for the vision that the owner said yes to:

> "Help that stays on your computer. Speak instead of typing, find a file by what it is about, have a text shortened or translated: these work without sending anything away, and without a connection once set up. The computer keeps one copy of each model, and every app asks to use it, as it asks for the camera. When you need the memory or the battery for something else, the model gets out of the way. What runs depends on your computer, and we say so plainly."

## Context

One use was decided before: dictation, with a model on the computer ([D146](D146-built-in-local-dictation.md)). The owner asked on 2026-12-27 whether there is more in it for the vision.

The research found, from published figures and not from measurements of ours:

- An ordinary laptop with 8 GB of memory can write down speech, find a file by its content, and shorten or translate a short text. The quality is modest.
- An agent that does a job of many steps needs about a graphics card with 16 GB, and then takes most of the computer.
- One model for all apps, a permission to use it, and its memory given back when something else needs it are things that only the system can do.

## The three rules, and what else was possible

1. **The system runs the model, and apps ask the system.** An app may still bring its own. The other way was that every app brings its own: less work for us, but several GB on the disk and in memory for each.
2. **Everybody who uses the computer shares one copy of a model.** A model holds nothing about a person. What is made from a person's files, such as the list that finds them by content, stays in that person's encrypted folder. The other way was a copy for each person, which costs disk space.
3. **Nothing goes online by itself.** Where the computer is too weak, the person is told so. A person can add an online service, and its name is shown each time it is used. The other way was to go online without asking: it works on every computer, but the text leaves it without the person having decided so.

Answering the rules one by one, or leaving all of it out of the vision for now, were the other answers offered.

## Why

The rules were recommended with the reasons above, and the owner took them as they were. The owner gave no further reason.

## What it costs, and what is not known

- A service that runs models for apps, a permission, signed models to download, and a way to take the memory back have to be built. None of it is designed.
- What a computer can do differs widely, and the interface has to say so before a person relies on it.
- Which models, for which languages and under which licenses, is open. For dictation it is Q145.
- How the Agents app works with a downloaded model is not designed. Whether a person can bring any model or only those we offer was not said.

## Links

- [00-vision.md](../specs/00-vision.md) and [05-agent-runtime.md](../specs/05-agent-runtime.md).
- Board task T2096.
