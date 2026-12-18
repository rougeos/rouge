---
id: T149
title: Canvas: a scroll fade for a window sidebar, to try
status: in-progress
owner: scroll fade agent
area: kit
created: 2026-12-18
updated: 2026-12-18T06:00Z
---

## Goal

The owner, 2026-12-18: "New thing to try in a new canvas: a scroll-fade effect like we have in [the reference app] for a window sidebar." In the reference app the sidebar's scrolling content fades out toward the top and bottom edges instead of being cut by a line: the content itself is masked (it fades to transparent, so it works over a translucent sidebar), the fade is small while the list rests at that end and grows as the list is scrolled away from it.

## Done when

- [ ] A new canvas page shows a window sidebar with the scroll fade beside the same sidebar as it is today, with enough rows to scroll, on the opaque and on a translucent sidebar material, light and dark
- [ ] The fade matches the reference's behaviour, stated as numbers in the page's notes: an alpha fade of the content (not a color laid over it), at each end as tall as 12% of the scroller up to 40 pt; at rest at an end it is 4 pt; it grows to full over the first 96 pt scrolled away from that end and shrinks again over the last 96 pt before the other end; a keyboard move keeps the focused row clear of the fade
- [ ] It is something a developer can ask for on any scroll view (a prop or a class, vertical and horizontal, with the sizes adjustable), with nothing specific to the renderer in what they write; it is not made the default of the Sidebar: the owner chooses after trying it
- [ ] It costs nothing while the list is still and is measured while scrolling (frame cost with and without, scale 1 and 2); scrolling and the scroll bar behave exactly as before
- [ ] Checks: pictures at the top, the middle and the bottom of the list, and a check of the fade's height against the scroll position; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T05:37Z started
- 2026-12-18T05:38Z Brief given: the effect described from the coordinator's reading of the reference (an alpha fade of the content, 12% of the scroller up to 40 pt at each end, 4 pt at rest at an end, growing over the first 96 pt of scrolling), as an opt-in on any scroll view and on the Sidebar, with a compare page; the agent first reports whether the renderer can mask a subtree.
- 2026-12-18T05:41Z Found: the renderer at the pin fades a scroll viewport's content per frame from its scroll offset (ScrollFade, runtime/scroll/edge.rs), as a per-pixel alpha clip in both painters; its two modes do not follow our rule, so a small opt-in renderer patch (a reveal mode) is needed. Plan: classes scroll-fade-* on scroll and lists, Sidebar scrollFade prop.
- 2026-12-18T05:46Z Renderer patch written and handed over for review: kit/patches/rune/proposed/scroll-fade-reveal.patch (ScrollFade::reveal, a third mode; type-checked with the framework against it). Branch kit/t149 pushed with [skip ci]: it builds only against the patched renderer, so every workflow check waits for the pin to move; meanwhile checks run in the build machine with a local override.
- 2026-12-18T05:46Z Core rule kit_core::scroll_fade (tokens --scroll-fade-*), classes scroll-fade-* in both resolvers, backend hook; unit tests of the rule pass.
- 2026-12-18T06:00Z Drawn-frame checks (fade.py, new behaviour part 'fade', shard 1) against the local renderer override, scale 1: the fade's length at 0, 48, 96, middle, end-48, end matches the rule exactly on three scrollers (40 cap, 12% of 250 = 30, a custom end), fits shows 4+4, zero minimum is a hard edge, horizontal 4/36, no frames at rest, the scroll bar unfaded, keyboard reveal clear of the fade in 60 moves. The inset failed: the renderer packs a ramp's origin only outward; reworked the patch to move the clip edge in instead.
