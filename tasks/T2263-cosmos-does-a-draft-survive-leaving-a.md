---
id: T2263
title: Cosmos — Does a draft survive leaving a tab and coming back?
status: done
owner: apps-cosmos-return
area: apps
created: 2026-12-28
updated: 2026-12-28T01:09Z
parent: T503
---

## Goal

A person follows a link, starts a draft on the page, switches tabs and comes back. Find out what the public WebView can retain when the window removes and recreates that view.

Use generated articles and a disposable form. Keep a second view open as a control. The browser design reviews are separate.

## Done when

- [x] Distinguish an unchanged live document from a new visit using a draft, Back history and document loads. Check the same address in the other view.
- [x] Read a real Linux engine trial or isolate the first missing capability. Record what this means for tab switching and what still needs Kit.

## Log

- 2026-12-28T00:56Z started
- 2026-12-28T00:57Z The paired fixture can display the same article with different histories. The next trial will give each article document its own marker and report the current draft separately from the server request number, so a cached response cannot count as proof of a live page.
- 2026-12-28T00:59Z Prepared six stages with disposable notes east and west. The left view must fully disappear before its replacement opens the same article. The comparison checks that the right view has the same draft and document, then reports what survived on the left.
  - The local syntax guard deferred at warning memory pressure. No app or job has been started by the fixture author.
- 2026-12-28T00:59Z Reviewed the fixture and started Linux arm64 trial 52198857677 at f3d466dcd. The measurements distinguish a new visit from an existing page with the same address, including the actual text in the field.
- 2026-12-28T00:59Z blocked: Waiting for the hosted Linux engine trial 52198857677. Check both drafts, Back, document identity and the request log.
- 2026-12-28T01:03Z The Linux trial is still running after three minutes. The earlier WebView trials took about five to six minutes to build and run. Files checks proceeded alongside it.
- 2026-12-28T01:08Z unblocked
- 2026-12-28T01:08Z Linux arm64 trial 52198857677 took 41 seconds to prepare and 425 seconds to run with the separate engine. The left article held the draft west and could go Back. The other view of the same address held east with no Back.
  - After removal and return, the first view fetched the article again. Its document changed, the field was empty and Back was unavailable. The other document kept its draft and history. The job succeeded in measuring the loss.
  - The test session printed permission warnings during cleanup after the result. No actual user sites or profiles were used.
- 2026-12-28T01:08Z checked: Distinguish an unchanged live document from a new visit using a draft, Back history and document loads. Check the same address in the other view.
- 2026-12-28T01:09Z checked: Read a real Linux engine trial or isolate the first missing capability. Record what this means for tab switching and what still needs Kit.
- 2026-12-28T01:09Z done

## Result

Returning to the same address fetched a fresh document with no draft and no Back history. The other live view kept its draft. Kit has the case for switching tabs without losing the current document.
