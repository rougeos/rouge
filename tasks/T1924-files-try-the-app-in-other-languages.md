---
id: T1924
title: Files: try the app in other languages, first the made-up long one
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T02:45Z
---

## Goal

Files shows that the framework's localization works in a real app, and what does not work is found there.

The owner, 2026-12-27, in the chat with the framework's coordinator: "By the way, how are we doing on the kit localization framework? Can the apps coordinator exercise it on the Files app to make sure everything's working as expected?"

It goes in two steps:

- **Now, with what is on main.** `KIT_LANG=pseudo-long` starts an app with every text accented, longer and in brackets. A text without brackets was never made translatable, and a text that is cut shows where the layout has no room. Plurals, counts and sizes of files are worth a look too.
- **When T1921 is on main.** The translation files and the tool that makes them, with drafts for Files in German and Korean. Then the whole way is tried: gather the texts, fill a language, start Files in it.

Names of files, folders and kinds are not the app's own text and stay as they are (T1858 says which language a kind's name is in).

## Done when

- [ ] Files is run in the made-up long language: every text that shows without brackets was never made translatable, and each is repaired
- [ ] Every text that is cut or pushes something away in the long language is named with a picture, and is repaired or handed to the framework as a task
- [ ] With T1921 on main: Files runs in one language written in Latin letters and in Korean or Chinese, and what does not work is reported to the framework

## Log

- 2026-12-27T02:45Z started: Compare the running Files browser in English and the long test language on main. Check file names separately from translated labels.
