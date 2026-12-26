---
id: D506
title: Choose default apps in Settings and Files
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D234]
refines: []
specs:
  - specs/16-files-app.md
  - specs/18-settings.md
---

# Choose default apps in Settings and Files

Settings offers common defaults and a searchable list of file types. Files can change a default explicitly, and another app can link to the relevant choice in Settings.

**Decided on 2026-12-23 by the owner in T572**, resolving Q504.

## Context

Someone with a photo in front of them can choose an editor from Files. Someone setting up their computer may want to choose a PDF reader without first finding a PDF. An app may want to show a person where to make that choice.

## Options and rationale

The owner chose “Settings has common choices and a searchable list. Files can also change defaults.”

The alternatives were to keep just the common shortcuts in Settings, or to leave local file choices entirely to Files. The recommendation in T572 was to make every type discoverable without a sample file, while keeping a direct action on a file the person is already browsing.

The owner also requested direct links.

> We will need to make sure that settings can be deeplinked by apps that want to invite the user to change a default app.

## Consequences

The two surfaces need to show the same saved choice. Opening one file in an editor leaves the default alone unless the person explicitly asks to change it. Following an invitation opens Settings. The invitation itself changes nothing.

The launch interface for the links was open when this decision was made. Later that day, [D234](D234-an-app-invites-to-a-page-of-settings.md) settled how an app can invite someone to a page in Settings (T646). Kit covers the chooser in T625, Files the actions in T644 and Settings the page in T645.

## Relationship to earlier decisions

This supersedes no previous decision. See [Files](../specs/16-files-app.md) and [Settings](../specs/18-settings.md).
