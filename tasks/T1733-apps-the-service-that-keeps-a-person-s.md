---
id: T1733
title: Apps: the service that keeps a person's answers to an app's permissions
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T17:31Z
parent: T277
---

## Goal

A person decides once what an app may do, and the system keeps to it.

The owner decided the form in D143 and D196: one dialog at an app's first start, with where the app comes from, whether there is a potential risk, and a switch for every permission it asks for. An update that asks for more shows it again.

The base's half exists as far as Flatpak: every app is held to a list, and what an app gets beyond it stands in a file of its own that only root writes (os/docs/flatpak-ceiling.md). Nothing writes that file yet, so on a released image no app would get anything it asks for.

This is the service that writes it: it is asked when an app starts for the first time or asks for more, keeps the answers for each person, puts them where Flatpak and the portals read them, and lets Settings change them. The dialog itself is drawn by the desktop (Kit).

It is what the notifications, the camera and the microphone of apps wait for.

## Done when

- [ ] A design that answers Q141, (a) to (f), and says how the answers of two people on one computer stay apart; the owner's questions in it are few and plain
- [ ] The interface is agreed with Kit (the dialog) and Apps (Settings) before it is built
- [ ] The service writes the answers; Flatpak and the portals keep to them; tried in a VM with three real apps
- [ ] Read by both outside readers before it merges

## Log

- 2026-12-26T17:27Z started
- 2026-12-26T17:28Z Read the decisions, the ceiling's page and the notifications proposal. Kit asked, through the coordinator, for a section on what the dialog is given and gives back (T1734): it goes in the design.
- 2026-12-26T17:31Z Finding, to be settled in the design: an app's package names no portal it uses, so the first dialog can only list what the package says; and Flatpak decides which portals an app may call when it starts, so an app that was refused there can never ask 'once more'.
