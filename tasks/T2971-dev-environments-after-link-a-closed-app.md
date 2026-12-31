---
id: T2971
title: Dev environments: after Link, a closed app is offered to be opened
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T16:42Z
parent: T2357
---

## Goal

On the test PC (image 35), Zed's first start ends in the question to link it to an environment, because Zed sends a command outside its sandbox at once and closes when that is refused.

After Link the dialog says "Run the command again." with the button Done. The person ran no command, and Zed is gone.

Where the app is no longer running, the dialog offers to open it.

A proposal for the owner to see:
- Words: "Zed gets the folders of ENVIRONMENT when it opens."
- Buttons: Open Zed, and Done.

The dialog already knows whether the app is running. It follows T2969, which repairs where the app's window comes after Start Again.

## Done when

- [ ] The owner has seen and settled the dialog's words and buttons for an app that is no longer running
- [ ] After Link, Open starts the linked app in front, with the environment's folders
- [ ] An app that still runs is offered Start Again as today
