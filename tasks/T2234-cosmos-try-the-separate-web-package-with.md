---
id: T2234
title: Cosmos — Try the separate web package with both browser layouts
status: done
owner: apps-cosmos-web
area: apps
created: 2026-12-27
updated: 2026-12-27T22:42Z
parent: T503
---

## Goal

Kit moved the web view and its types to a separate package in T2054. Try the two private Cosmos manifests from T2216 with that change and the navigation example from T2147.

Keep the public previews on sample pages. Separate what the current component can do from the proposed history and profile interface in T2184.

## Done when

- [x] Show which dependencies and imports the two Cosmos examples need in Kit’s forty-sixth tree. Check a missing dependency and the working draft without changing the previews.
- [x] Replay address entry and a layout change against the exported component with a generated host. Count visits and closes, and identify what still needs Kit or a real engine.

## Log

- 2026-12-27T22:37Z started: I will check both Cosmos samples against the WebView export in joint 46, then count host calls with generated pages.
- 2026-12-27T22:38Z Kit joint 46 exports WebView, WebViewHandle, WebViewProps and WebViewState from @rouge-kit/web. Neither the previous @rouge-kit/react export nor the six-dependency sample draft covers that import. The fast check reads workspace links. I will separately compare actual imports against both the manifest and its lock entry.
- 2026-12-27T22:40Z Both nine-source samples needed @rouge-kit/web at * in Cosmos and its workspace lock entry once the real component and types were imported. The joint 46 root already lists that package.
  - Both patched fixtures passed with 37 workspaces. Omitting the dependency still linked and produced byte-identical bundles. Our import audit caught the omission and a separate comparison caught the stale lock entry. Deleting the root web link failed Kit’s fast check.
- 2026-12-27T22:40Z checked: Show which dependencies and imports the two Cosmos examples need in Kit’s forty-sixth tree. Check a missing dependency and the working draft without changing the previews.
- 2026-12-27T22:41Z Two guarded replays matched. Each revision used all four combinations of tab position and address control. Per revision the exported component sent four opens, four navigations, four Back, four Forward and four closes. Moving controls caused no extra commands. Feeding reported addresses into src raised navigations to twenty.
  - A separate tab and profile sequence recorded five opens and five closes on each revision. Returning reopened the article without a saved history. T2184 still needs page ownership, profile checks on restore and question retirement. T503 needs installed real-engine checks.
  - Replay with python3 -I -B -S build/t2234/replay.py. The private README records the fixtures and limits. No live page, design check, installed app or preview change.
- 2026-12-27T22:41Z checked: Replay address entry and a layout change against the exported component with a generated host. Count visits and closes, and identify what still needs Kit or a real engine.
- 2026-12-27T22:41Z I read the changes to the two private samples and repeated the rehearsal against 477489d84. The trace matched byte for byte. A layout or address control change kept the page. A different tab closed it in this example.
  - The workspace check covers the package links. Check the app’s imports and its own lock entry separately. Neither preview changed.
- 2026-12-27T22:42Z done

## Result

Both private browser samples worked with the separate web package. In eight cases, changing layout kept the page and submitting an address caused one visit. Switching tabs in the trial closed the current page. History restoration and profile separation need the real engine.
