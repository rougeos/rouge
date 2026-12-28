---
id: T2335
title: Web view: an app with one shows no window where no Vulkan driver loads
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T08:43Z
---

## Goal

On a computer where no Vulkan driver can be loaded, an app that holds a web view shows no window at all. The same build's sample app without a web view draws on the processor.

Seen on 2026-12-28 in a virtual machine, with a test package that had no Vulkan driver (T1662). The app's log says that the window needs a graphics card to draw and that none could be made.

Smallest case: one window with one `<WebView>`, and no Vulkan driver.

The packages we ship to people bring a driver that works without a graphics card, so it is expected not to happen there. That was not tried. It holds nothing up. What a person should get is a window that draws on the processor, or a window that says why the page cannot be shown.

## Done when

- [ ] With no Vulkan driver, a window with a web view opens and either draws or says why it cannot

## Log

- 2026-12-28T08:43Z Read. Where no graphics driver at all can be loaded, a window with a web view stays away while others are drawn by the processor. Our own Platform brings a driver for the processor, so it is not expected there. It waits behind what people meet; first to be tried on an image.
