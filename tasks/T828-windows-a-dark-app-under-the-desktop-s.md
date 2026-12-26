---
id: T828
title: Windows: a dark app under the desktop's own title bar gets a dark bar
status: in-progress
owner: t622-window-edge
area: kit
created: 2026-12-23
updated: 2026-12-25T07:59Z
blocked: waiting for the owner's answer
waiting: the owner
preview: canvas kit/t828-dark-bar: Title bar: a dark app under the desktop's own bar (compare)
---

## Goal

A window that uses the desktop's own title bar gets a light bar, also when the app is dark. With dark windows (T812) the compositor can draw that bar dark; what is missing is that our framework says so for its own windows with such a bar.

It changes a look the owner has not seen, so it starts with a picture for the owner, light and dark side by side.

## Choice

An app that does not draw its own header gets the desktop's title bar. That bar is light today even when the app is dark. What should it be?

Open Preview shows it as it is today and two ways to change it.

In A the bar is dark, with the shadow and the edge a dark window has.

B is the same, and the light line inside the edge goes all round the window. In A that line stops under the bar, so where one dark window lies over another there is nothing between them.

I would take B. It means that the desktop also draws that line on windows of other makers' apps that use our bar.

Some of those apps, such as KDE's calculator, go dark but cannot tell the desktop so: on the test PC their bar stayed light over a dark window. With A or B, I would make their bar match the app too. How that is done is a piece of work of its own (T1534).

1. B: dark bar, and the light line all round
2. A: dark bar only
3. Leave it light, as today

Lean: 1

## Done when

- [ ] A preview entry shows a dark app under the desktop's title bar, as today and with a dark bar, and the owner has chosen
- [ ] The framework says a window is dark or light for windows with the desktop's title bar too

## Log

- 2026-12-23T15:00Z started
- 2026-12-23T15:00Z The picture for the owner is drawn, on branch kit/t828-dark-bar: "Title bar: a dark app under the desktop's own bar (compare)", not shown to the owner yet
  - four scenes: a dark app as today (light bar, light's shadow); A, a dark bar with dark's shadow and lines; B, the same with the light line inside the edge going on around the app's content; a light app, which does not change
  - why B: the light line is part of the bar, so under the bar two dark windows one over the other have nothing between them, black against black; seen in the enlarged pictures at scale 2
  - the bar, its controls and the title are the painter's own pieces at the compositor's sizes
  - looked at in light and dark, at scale 1 and 2
- 2026-12-23T16:18Z The entry is on today's main (1c91abdc1 on kit/t828-dark-bar): the four scenes drawn again, light and dark, and looked at. Nothing in them changed.
  - Waiting for the coordinator to look and set the preview; then A and B go to the owner in the thread.
- 2026-12-23T16:22Z preview: canvas kit/t828-dark-bar: Title bar: a dark app under the desktop's own bar (compare)
- 2026-12-23T16:22Z asked: An app that does not draw its own header gets the desktop's title bar. That bar is light today even when the app is dark. What should it be? Open Preview shows it as it is today and two ways to change it. In A the bar is dark, with the shadow and the edge a dark window has. B is the same, and the light line inside the edge goes all round the window. In A that line stops under the bar, so where one dark window lies over another there is nothing between them. I would take B. It means that the desktop also draws that line on windows of other makers' apps that use our bar. (1: B: dark bar, and the light line all round; 2: A: dark bar only; 3: Leave it light, as today)
- 2026-12-25T07:59Z reworded: An app that does not draw its own header gets the desktop's title bar. That bar is light today even when the app is dark. What should it be? Open Preview shows it as it is today and two ways to change it. In A the bar is dark, with the shadow and the edge a dark window has. B is the same, and the light line inside the edge goes all round the window. In A that line stops under the bar, so where one dark window lies over another there is nothing between them. I would take B. It means that the desktop also draws that line on windows of other makers' apps that use our bar. Some of those apps, such as KDE's calculator, cannot tell the desktop that they are dark: their bar stayed light over a dark window on the test PC. With A or B, the bar of such an app follows your light or dark setting, as on the Mac. (1: B: dark bar, and the light line all round; 2: A: dark bar only; 3: Leave it light, as today)
- 2026-12-25T07:59Z reworded: An app that does not draw its own header gets the desktop's title bar. That bar is light today even when the app is dark. What should it be? Open Preview shows it as it is today and two ways to change it. In A the bar is dark, with the shadow and the edge a dark window has. B is the same, and the light line inside the edge goes all round the window. In A that line stops under the bar, so where one dark window lies over another there is nothing between them. I would take B. It means that the desktop also draws that line on windows of other makers' apps that use our bar. Some of those apps, such as KDE's calculator, go dark but cannot tell the desktop so: on the test PC their bar stayed light over a dark window. With A or B, I would make their bar match the app too. How that is done is a piece of work of its own (T1534). (1: B: dark bar, and the light line all round; 2: A: dark bar only; 3: Leave it light, as today)
