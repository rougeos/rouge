---
id: T2197
title: Files — Keep Open and Save destinations distinct after translation
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T21:18Z
parent: T659
---

## Goal

A translated account folder can have the same visible name as a folder someone created. A person must know which folder they are opening or saving into.

Compare the Open and Save designs with the folder labels from T2194 in a private copy. Follow the selected folder through each dialog to its actual destination. Keep the current previews unchanged.

## Done when

- [x] Compare rows, sidebar and destination labels at narrow and regular widths in English, German and Korean. Include a literal name matching a translated account folder and a nested folder with the same name.
- [x] Show which key each action would use, flag any mismatch and leave repeatable drawings and a recommendation. Leave interaction and installed checks for design approval.

## Log

- 2026-12-27T21:11Z started
- 2026-12-27T21:11Z Comparing iteration 6 of the Open and Save dialogs with the T2194 generated folders. I will trace names and exact action keys from source and prepare separate offscreen stills.
- 2026-12-27T21:12Z The iteration 6 preview uses a Kit revision with English and pseudo-language only. I will keep its dialog sources and use the T2194 canvas and matching module for the three-language drawings.
  - The preview returns only a filename when attaching. Save combines the exact path and typed name. The separate Files request code combines the path and name for both.
- 2026-12-27T21:15Z In the narrow German drawings, iteration 6 shows two identical Dokumente rows and two identical Where choices. T2194 separates the rows, but an unlisted destination added to Where after comparison can still collide with a nested shortcut.
  - A second static preset compares the current destination and shortcuts together before building the options. It preserves the exact folder keys.
- 2026-12-27T21:15Z All six offscreen draws and the scoped type check passed. In the three languages Where can show Documents twice for an unlisted Documents and the favorite Projects/Documents. Including the current folder before comparing option labels separates them.
  - Both chooser widths keep a 164 pt sidebar. English and German nested names fade there. The German and Korean titles and Replace warnings say Projects while the sidebar translates the parent. The trial Korean Save As wording clips in compact mode.
- 2026-12-27T21:15Z checked: Compare rows, sidebar and destination labels at narrow and regular widths in English, German and Korean. Include a literal name matching a translated account folder and a nested folder with the same name.
- 2026-12-27T21:16Z Source trace complete. The Save sample sends Cover.svg under Home if Documents is only highlighted. The request controller treats a selected directory as navigation and rejects a direct save there. The sample Open callback drops the folder while the request controller retains it.
  - Recommend deriving titles from the account map independently of Favorites and comparing Where options together with the current folder before shortening labels. No interaction or installed checks.
- 2026-12-27T21:16Z checked: Show which key each action would use, flag any mismatch and leave repeatable drawings and a recommendation. Leave interaction and installed checks for design approval.
- 2026-12-27T21:18Z I compared the menu drawings in English, German and Korean. Including the current folder before shortening the menu labels distinguished Documents from Projects/Documents. The draft Korean Save As label clips.
  - I traced the mock callbacks and the Files controller separately. The sample drops the parent on Attach and would save in Home with a folder selected there. The main controller preserves the path and enters the folder.
- 2026-12-27T21:18Z done

## Result

Reviewed the generated dialogs and source paths. A parent hint distinguishes the nested destination in all three languages. The drawings used a newer Kit for draft translations.
Interaction and installed checks remain with the design round.
