---
id: T3081
title: Desktop on Nvidia: at rest its program wakes the processor 139 times a second
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T17:48Z
parent: T3046
---

## Goal

On the test PC with image 40, 3.5 hours after its start and with nobody at it, a thread of Nvidia's driver (`[vkps] Update`) wakes 139 times a second in the desktop's own program. That is 8,300 a minute, far more than all that T3046 took away.

The same thread wakes 4 times a second in the lock screen, Tasks and Demo, and 20 times in Files.

Our check of the desktop at rest runs on hosted machines without such a card and cannot see it.

Measured by the OS coordinator with `build/t2279/wakes-all.py`.

## Done when

- [ ] Known what the rate follows: the number of surfaces that the desktop holds, or something that grows with time or use
- [ ] With Nvidia's driver the desktop at rest wakes the processor no more often than an app with one window, or the reason is written down
- [ ] Measured on the test PC before and after, right after the start and some hours later

## Log

- 2027-01-01T17:12Z A guess by the numbers, not proven: 4 a second for each window picture chain that the program holds. An app with one window has 4, Files 20 (five), the desktop 139 (about 35). Then the desktop holds chains for surfaces that are not on the screen, or lets go of them never
- 2027-01-01T17:16Z started
- 2027-01-01T17:16Z Measured on the test PC with image 41: 138.6 wakes a second within a minute of the sign-in, and the same after a menu was opened and closed 20 times. So nothing is kept after closing, and it does not grow with time. The driver's thread visits each of something once in 250 ms, and the desktop holds 35 of it from its start; an app with one window holds one.
  - Next, an agent counts what the desktop's program holds of the graphics driver, by kind, to find what comes to 35
- 2027-01-01T17:19Z Counting what each program holds of the graphics driver at rest, by kind, with a counting layer in a hosted job (software driver)
- 2027-01-01T17:34Z Counted at rest with the software driver (hosted runs 53172230675, 53172956364, 53173484870): nothing comes to 35
  - the desktop's program: 1 instance, 1 device, 1 queue, 5 surfaces, 5 swapchains (4 pictures asked for each), 40 semaphores, 1 timeline semaphore, 8 memory blocks, 15 images, 3 pipelines; the same after 20 menus
  - an app with one window (Demo, Files): 1 surface, 1 swapchain
  - so by this count the desktop should hold five times what one window holds, not 35 times; what Nvidia's driver does differently needs the same count on the test PC
  - the counter is ready for one run there: no root, nothing installed in the system; nothing changed on the branch
- 2027-01-01T17:35Z The count with the software driver does not explain it: 5 surfaces and 5 swapchains in the desktop, one in an app, nothing that comes to 35. The OS coordinator is asked to run the same counter once on the test PC, with Nvidia's driver
- 2027-01-01T17:41Z Counted on the test PC with Nvidia's driver: the desktop holds 5 swapchains of 3 pictures, an app 1. Nothing is 35; that arithmetic was wrong.
  - The driver's thread pauses in steps of 7, 50 and 250 ms. An app at rest is at 250, the desktop stays at 7 from the sign-in on. So something keeps it from coming to rest: the number of surfaces, their kind, or a card that was drawn and is not shown. A small program that goes through these cases is made for the test PC
- 2027-01-01T17:48Z Made one test program for the PC that holds seven states of windows and layer surfaces for 40 s each and prints the driver thread's rate
  - Each state was reached in a hosted job (run 53175095853): 1 and 5 windows, 1 and 5 layer surfaces, and the desktop's three closed cards at their own sizes
  - Waiting for one run on the test PC (about 6 minutes, as root)
- 2027-01-01T17:48Z Correction to the first count: Files never started in it (it needs its own data folder), so nothing there is known about Files; the Demo figures stand
- 2027-01-01T17:48Z A test program goes through the cases on the test PC by itself and reads the driver's rate in each: windows, surfaces of the desktop's kind, cards drawn and not shown. Tried in a hosted job (53175095853), given to the OS coordinator
