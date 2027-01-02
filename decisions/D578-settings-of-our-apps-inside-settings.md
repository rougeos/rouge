---
id: D578
title: The settings of our own apps stand inside Settings, under Apps and the app's name
status: decided
date: 2027-01-01
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D092, D234]
specs:
  - specs/18-settings.md
---

# D578: The settings of our own apps stand inside Settings

An app of ours has no window of its own for its settings. They stand in the Settings app, under Apps and the app's name, beside what the app may use and how much room it takes. The app describes them as rows and Settings draws them. The command for settings in an app opens Settings at that page.

**Status:** decided on 2027-01-01 by the owner. Nothing is built. The way it is done is a proposal in [the spec](../specs/18-settings.md#settings-of-our-own-apps), which the framework's and the system's coordinators read before any code.

## Context

When the first set of apps was chosen ([D92](D092-the-starting-set-of-first-party-apps.md)), the owner leaned towards one place for their settings and left it open: "Most of these apps get configured from the centralized settings (haven't 100% decided on this)."

Meanwhile a trial showed that Settings can draw rows that a separately delivered, sandboxed package describes. It was made for online accounts.

## What the owner decided

- **Where the settings are described and drawn.** "One thing we could try is having these settings within the main settings app, with the same sort of protocol that we imagined for account adapters. And the ability for apps to directly open the right settings page in the main settings app through a deep link."
- **Where they stand.** "Just Apps -> App for now."
- **Settings that rows cannot express.** "Let's wait for the need to come first."
- **The command for settings, Command-comma,** brings the one Settings window forward at the app's page: "Yes."

## Options considered

1. **Inside Settings, as rows (chosen).**
2. **A window for settings in each app,** as on macOS. Each app would build and check its own, and a person would look in two places for what concerns one app.
3. **Inside Settings, with a way for an app to draw a page of its own.** Put off until an app needs it.

## Why

The owner gave the direction as something to try, and no further reason. The proposal notes what speaks for it: one place to look, one search, and one set of controls that work by keyboard and with a screen reader.

## What it costs, and what is accepted

- A person who changes a setting leaves the app's window for another one.
- An app can offer only the kinds of row that Settings knows. A new kind needs a new version of the system.
- The app and its page are two programs that use the same saved settings, which has to be made safe.

## Links

- [The spec](../specs/18-settings.md#settings-of-our-own-apps), task T3098.
- Decisions [D92](D092-the-starting-set-of-first-party-apps.md), [D234](D234-an-app-invites-to-a-page-of-settings.md) (links to a page of Settings), [D500](D500-account-providers-and-protocol-adapters.md) (account packages). Questions Q208 and Q209.
