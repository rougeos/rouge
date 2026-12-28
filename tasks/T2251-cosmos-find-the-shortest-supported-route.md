---
id: T2251
title: Cosmos — Find the shortest supported route to the first live page
status: done
owner: apps-cosmos-page
area: apps
created: 2026-12-27
updated: 2026-12-28T00:02Z
parent: T503
---

## Goal

Kit 9603da638 is on main. Identify whether T2058 can now exercise one local article and Back through the actual Kit WebView with a prebuilt engine. Leave both design rounds unchanged.

Start from the landed public interface, its packaging and its own host example. Distinguish a live in-process page, a recording host and the separate Linux engine. Use only disposable public sample data.

## Done when

- [x] Identify the exact host requirements on Linux, macOS and Windows. Check existing local prebuilt availability without downloads, building an engine or opening a window. Identify any Kit or packaging dependency for a single page separately from profile support.
- [x] Prepare the smallest two linked local pages and a repeatable procedure for the supported host. Try only an existing isolated offscreen Linux route if it can run as shipped. Otherwise name the blocker and the next supported check. Leave the visible prototype and the review unchanged.

## Log

- 2026-12-27T23:57Z started: Tracing the landed Kit single-page example, platform requirements and available prebuilt outputs. Preparing a pair of linked offline samples.
- 2026-12-27T23:58Z The public WebView has the navigation state and Back command for a single mounted page. The demo opens two views, so both starting addresses must be local.
  - The Linux image currently enables only hunspell. Kit’s behavior check uses a stand-in engine. The separate CEF program explicitly disables its sandbox, so I ruled out a live run under the conditions of this trial.
- 2026-12-28T00:00Z checked: Identify the exact host requirements on Linux, macOS and Windows. Check existing local prebuilt availability without downloads, building an engine or opening a window. Identify any Kit or packaging dependency for a single page separately from profile support.
- 2026-12-28T00:00Z Found no engine in the pinned distribution folder or Kit target, no web-demo bundle, and only default features in the five macOS prebuilt records. The earlier reading folders hold reports.
  - The Mac prototype needs a compatible host plus the CEF framework and helper. Windows has no pinned distribution or backend yet. T1662 covers installed engine delivery.
  - T2058 still shows its generated Journal. The T2234 recording example prefixes its addresses with https, so it cannot take a local file address unchanged.
- 2026-12-28T00:01Z Prepared two linked local articles and a short procedure that verifies the panel, actual article text, address and Back then Forward availability. Both online defaults are overridden.
  - Kit confirmed there is no retained host. Its proposed hosted preparation downloads the pinned CEF release and builds an adapter. The article check would need a sandboxed engine, an offline stage and a demo host with Back. The stand-in suite expects a different title and page. No job or browser was started.
- 2026-12-28T00:01Z checked: Prepare the smallest two linked local pages and a repeatable procedure for the supported host. Try only an existing isolated offscreen Linux route if it can run as shipped. Otherwise name the blocker and the next supported check. Leave the visible prototype and the review unchanged.
- 2026-12-28T00:01Z Confirmed the two articles link to each other locally and the current WebViewHandle exposes Back. The shipped image and local prebuilt outputs do not provide the required host. T2253 will try a separate hosted experiment with the pinned distribution and generated pages.
  - This is a component check. It does not require a design selection or exercise the review windows.
- 2026-12-28T00:02Z done

## Result

The public WebView supports a single page and Back. No compatible prebuilt host was available locally. Prepared linked fixtures and recorded the platform limits. T2253 takes the hosted route separately.
