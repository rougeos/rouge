---
id: T3167
title: Desktop: voice dictation hotkey, mic capture, indicator pill, and text insertion (D146)
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T03:17Z
parent: T332
---

## Goal

Build the desktop voice dictation experience (D146) on top of com.rougeos.Dictation and the compositor's text-input insertion path (T332), so the user can press a dictation shortcut (or menu item), speak into the mic, see a clean listening/transcribing indicator pill, and have Cohere's transcript inserted straight into the focused text field in any app.

Coordinate with OS (T3166 / rouge-dictation) and Apps (Settings toggle & model download state). Visual design of the listening/transcribing indicator pill goes through Open Preview with the owner before landing.

## Done when

- [ ] Dictation trigger/shortcut and menu item start/stop live 16 kHz mono PCM16 mic capture and stream/pass audio cleanly to com.rougeos.Dictation
- [ ] Listening / transcribing indicator pill design approved by the owner in Open Preview (respecting reduced-motion)
- [ ] Returned transcript inserts cleanly into the focused app via compositor text-input (T332), verified end-to-end on both architectures and live on M1 Air with Cohere on ANE

## Log

- 2027-01-02T00:43Z Read for the plan. What it stands on is there: the service takes a recording and gives back its text, and the compositor already puts text into the focused field of any app (accents, emoji). Missing: the key, the recording, the pill and what it says when there is no model. First step, tomorrow, needs no model: the pill in Open Preview for the owner (listening with the voice's level, working, nothing heard, no model yet), with the key as the one question. Behind Desktop 97
- 2027-01-02T00:43Z For the design, from OS (the form of the first version):
  - One finished recording goes in, its whole text comes back: 'working, then all at once'. Words while one speaks are not planned
  - A model takes about 35 seconds at most. Longer speech is cut at a pause, and each piece is inserted as it comes, so the pill must be able to show 'listening' and 'working' together
  - One job at a time: the desktop keeps its own queue
  - With no model the pill has room for a sentence with a button; the states (not turned on, downloading, failed, no room, not possible on this computer) get their names with T3166
- 2027-01-02T00:45Z The longest recording is a value the service says, not a constant of ours: 15 seconds for the first live test, 35 with the larger bundle
- 2027-01-02T00:52Z With no model, or one being fetched, the indicator says one sentence with a button that opens Dictation in Settings. The page itself, with the download and its progress, is proposed for Apps. OS's draft for models has been read; asked that the dictation service itself says which model is in use and how long a recording may be
- 2027-01-02T03:17Z The service's answer about its models, as it comes with image 47: a list of what can be called now, the best first, each with its id, its languages (the values that a call takes) and the longest recording in samples. An empty list is the state 'no model' of the pill, with the button that opens Settings. Models outlive a restart
