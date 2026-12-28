---
id: T2251
title: Cosmos — Find the shortest supported route to the first live page
status: in-progress
owner: apps-cosmos-page
area: apps
created: 2026-12-27
updated: 2026-12-27T23:57Z
parent: T503
---

## Goal

Kit 9603da638 is on main. Identify whether T2058 can now exercise one local article and Back through the actual Kit WebView with a prebuilt engine. Leave both design rounds unchanged.

Start from the landed public interface, its packaging and its own host example. Distinguish a live in-process page, a recording host and the separate Linux engine. Use only disposable public sample data.

## Done when

- [ ] Identify the exact host requirements on Linux, macOS and Windows. Check existing local prebuilt availability without downloads, building an engine or opening a window. Identify any Kit or packaging dependency for a single page separately from profile support.
- [ ] Prepare the smallest two linked local pages and a repeatable procedure for the supported host. Try only an existing isolated offscreen Linux route if it can run as shipped. Otherwise name the blocker and the next supported check. Leave the visible prototype and the review unchanged.

## Log

- 2026-12-27T23:57Z started: Tracing the landed Kit single-page example, platform requirements and available prebuilt outputs. Preparing a pair of linked offline samples.
