---
id: D502
title: Terminal and the boundary between development and product images
status: decided
date: 2026-12-22
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D483]
refines: [D92, D152]
specs:
  - specs/00-vision.md
  - specs/17-first-party-apps.md
---

# Terminal and the boundary between development and product images

Terminal joins the first-party apps. Only development images may provide a terminal into the host system. In the product, Terminal belongs to the future developer experience and opens into development sandboxes.

**Status.** Decided on 2026-12-22 by the owner (T458). The terminal engine and support for multiplexing remain open.

## Context

[D152](D152-built-in-multiplexing-terminal.md) described a built-in multiplexing terminal as a future goal. The owner clarified where a system shell belongs and which parts of the developer experience remain possibilities.

> Let's add to the list of apps: A terminal. Probably using libghostty or something like that. Will only be in dev images for the system terminal, and will be part of the dev experience when we figure that out. Dev experience might support a multiplexer like Rex out of the box, since I believe the protocol is open.

## Options and rationale

The owner set the image boundary and timing. They fit the [sixth pillar](../specs/00-vision.md), which places development environments in containers. No engine or multiplexer comparison has been made.

Two separate choices came up in the source review (T459).

- **Emulation.** [libghostty-vt](https://lib.ghostty.org/vt/index.html) is a candidate for interpreting terminal output and maintaining the terminal screen. The app still needs to [draw that screen](https://lib.ghostty.org/vt/first-terminal.html), handle input and connect to a session.
- **Session management.** [Rex](https://www.superlogical.com/rex/docs/what-is-rex) illustrates sessions that persist after a client disconnects. Superlogical documents its [control API](https://www.superlogical.com/rex/docs/automate/server-api) and protocols for [program status](https://www.superlogical.com/rex/docs/build/program-status) and [resuming programs](https://www.superlogical.com/rex/docs/build/program-resume). We could not verify a published specification for the entire interactive client connection. Direct Rex compatibility remains an open question.

## Consequences

The product needs a way to open a session inside a selected development environment. If that environment is unavailable, the app must never fall back to a host shell. A future multiplexer would also need a policy for how long sessions run after the window closes. Restoring a Terminal window alone cannot restore a running process.

## Relationship to earlier decisions

This adds Terminal to [D92](D092-the-starting-set-of-first-party-apps.md) and refines D152. Whether to include multiplexing by default is open. See the [first-party app list](../specs/17-first-party-apps.md), [Apps plan](../specs/apps-plan.md) and [Q150](../specs/open-questions.md).
