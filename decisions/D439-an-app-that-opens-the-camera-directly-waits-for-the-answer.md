---
id: D439
title: An app that opens the camera directly is held until the person answers, and closed when the yes is taken back
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D184, D190]
specs:
  - specs/03-app-model.md
  - specs/os-plan.md
---

# D439: The camera for apps that cannot ask for it

Most apps can ask the system for the camera, and the person answers. A few only know how to open it themselves. Such an app is held at that moment until the person has answered. A yes opens the camera, a no gives the app an error. When the person takes the yes back, the app is closed, after a word to the person.

**Status:** decided on 2026-12-27 by the owner, answering task T1545. Not built. It comes after the system's own camera question.

## The question

The rules for apps start from "block everything" ([D184](D184-app-permissions-start-from-block-everything.md)), so today an app that opens the camera itself finds none. On Flathub 811 of 4,224 apps ask for every device of the computer, and among the 60 most used of them about twenty are after a camera. Most of those can ask the modern way once a setting of ours switches it on. Among the most used, Telegram, Zoom and Kdenlive cannot.

The first proposal was a stand-in camera that shows black until the yes. The owner asked: "do we need a proxy camera? Couldn't we block on the camera file until the user gives permission, and return an error if the permission is false?"

## Options considered

1. **Hold the app until the answer** (recommended, chosen). Tried small: the app waits while the question is open, and gets an error on a no.
2. Nothing for these apps for now.
3. The stand-in camera. A yes could be taken back without closing the app. It needs a driver from outside the kernel, which we would have to build and keep working, besides what option 1 needs.

## Why this one

It does what the owner described, without a driver of others. The owner chose the recommended option and gave no further reason.

## What it costs

- **Taking the yes back closes the app.** Once an app has the camera open, the system cannot take it away while the app runs.
- A small service of ours, and a change to Flatpak that we carry.

## What is open

- How the menu bar's sign shows such an app. The intention is that it is shown until it closes the camera or ends. That part is not tried.
- Whether an app that lists the cameras before it opens one waits as well as one that opens it at once. No real app was tried.
- Other kinds of device, such as serial ports or security keys. Each is the owner's ruling (D184).

## Links

- [03-app-model.md](../specs/03-app-model.md), task T1545; the camera's sign: [D87](../specs/open-questions.md).
