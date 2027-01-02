---
id: T3081
title: Desktop on Nvidia: at rest its program wakes the processor 139 times a second
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T23:29Z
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
- 2027-01-01T19:29Z Kit's probe ran on the test PC (image 42): the graphics thread wakes 138 times a second in the desktop as it is, and 4 times with one or five surfaces of a small program, shown or not. So the number of surfaces is not the reason. The two cases with plain windows were not reached. A restarted desktop is at 138 again.
- 2027-01-01T19:29Z Seven states on the test PC with image 42: with one surface of the desktop's kind, with five, with some never shown or closed again, the driver's thread wakes 4 times a second. The real desktop is at 138, also right after its start. So it is neither the number of surfaces nor their kind, but something that the desktop's own program does. Next: its real program with parts left out, by halves
- 2027-01-01T19:40Z The first test program ran on the test PC: with layer surfaces alone, one or five, shown or never shown, the driver's thread wakes 4 times a second, and the real desktop 138
  - A second program is ready: the real desktop's program with parts left out, eight states, and what the thread waits on; each state reached in a hosted job (run 53188304846)
- 2027-01-01T19:40Z The second test program is ready and read: the desktop's own program in eight states, with parts left out. All states were reached in a hosted job (53188304846). It waits for seven minutes on the test PC
- 2027-01-01T19:50Z Second probe on the test PC, image 42. The Nvidia driver's thread wakes 138 times a second with the whole desktop, 4 times with one plain surface, and 138 times again with that surface and one hidden card drawn six times. The dock alone and the launcher alone stay at 4. The whole output is with the kit coordinator.
- 2027-01-01T19:51Z The second test ran on the test PC. The driver's thread rests at 4 wakes a second whenever only one surface of the desktop's program has been drawn: the dock alone, the launcher alone, none of the parts. It is at 138 whenever two or more have been: menu bar with dock, the cards, all.
  - One plain surface with a second one that is drawn six times is enough to bring it about, so it can be looked at without the desktop. Supposed, not shown yet: it needs two surfaces that are each drawn more than once. Next: a third test for the exact condition and for what ends it
- 2027-01-01T20:11Z Third probe ready, not yet run on the test PC: a small Vulkan program, 44 cases.
  - A public forum report on NVIDIA's developer site describes the same thread stuck at 7 ms when a second swapchain is created soon after the device, or after a submit; destroying swapchains does not end it. That fits the second probe and the first; it is not yet confirmed on our PC.
  - In a hosted job every case ran to its end on the processor's driver, which has no such thread, so no rate was measured. Nothing in the renderer is changed.
- 2027-01-01T20:11Z A public report on the driver maker's forum describes the same thread in a slightly older driver (620.73.04; ours is 620.85.02): a second drawing surface that is made soon after the program's start, or right after a picture, leaves it awake for as long as the program runs. Our two tests fit that, and not the reading of this log's last entry. The third test, for the exact condition and for what ends it, waits for five minutes on the test PC
- 2027-01-01T20:17Z The third test on the test PC settles the cause: it is the graphics driver. What counts is the time between the first and the second drawing surface of a program. Up to 300 ms, the driver's thread wakes 138 times a second for as long as the program runs; from 600 ms on, it rests at 4. Nothing needs to be drawn, and later surfaces do not bring it on.
  - Nothing ends it afterwards but ending the program's whole connection to the driver. The way pictures are shown, their number and the driver's own switches change nothing.
  - So it is to be avoided at the start. Next: a hidden first surface as early as can be, so that the real ones come late enough with no wait that a person sees; tried on the PC before anything is built
- 2027-01-01T20:17Z Third measurement on the PC, by the system's coordinator: the driver stays awake when a program makes its second window surface within 0.3 seconds of its first; from 0.6 seconds on it rests. Pictures, menus and later windows do not matter, and only the program's end stops it. The desktop's coordinator has a way around it to try, with one more short measurement.
- 2027-01-01T20:26Z Third probe ran on the test PC: the thread stays at 7 ms when a second swapchain follows the first by 300 ms or less; by 600 ms it does not. Nothing tried ends it but the end of the device.
  - Fourth probe ready (a hidden first swapchain, the border, the cost, the desktop's own times from outside); every case ran to its end in a hosted job on the processor's driver. Nothing in the renderer is changed.
  - In that job the desktop made its second swapchain about 160 ms after its first, which came 2 ms after the device.
- 2027-01-01T20:27Z The fourth test is ready and read, and goes to the test PC. It decides between two remedies: a hidden first surface, or later surfaces that wait about a second on this driver.
  - The doubt about the first: the dock's surface comes 1 to 2 ms after the connection to the driver, so after a hidden one it would itself be the second, and too early.
  - The price of the other: the menu bar would come 0.4 to 0.9 s later at sign-in, on this driver only. Measured on a hosted machine; the PC's figures come with the test
- 2027-01-01T20:32Z Fourth measurement on the PC: the time counts from when the program opens the graphics card. One window may come at once; each further one must come half a second or more later (0.45 s: awake in 3 of 3 tries; 0.5 s: at rest in 3 of 3). A hidden first window does not help. The desktop opens its surfaces within a tenth of a second, so it always meets the fault.
- 2027-01-01T20:32Z The fourth test, on the test PC, gives the rule: the clock runs from the program's connection to the driver, not from its first drawing surface. Two surfaces alive within about half a second of it (450 ms: bad, 500 ms: good, three times each) leave the driver's thread at 138 a second for good. Two at once after 1.5 s with none are quiet.
  - A hidden first surface does not help, and is dropped.
  - The desktop's program makes the connection about 0.23 s after its start and all its surfaces within the next 0.1 s, so it always meets this.
  - Next: a way in which nothing appears later, for example the first picture of the second surface painted without the graphics card, and its surface half a second later. Only on this driver. For desktop 95
  - Not measured: a program that opens three windows; it did not run in the test
- 2027-01-01T20:34Z Fourth probe ran on the test PC: a hidden first swapchain does not help. What counts is the device's age: two swapchains alive within about half a second of the device leave the thread at 7 ms; 500 ms and later do not.
  - The desktop has its device about 230 ms after its start and all its swapchains within 80 ms more.
  - A remedy is proposed to the coordinator; nothing is built.
- 2027-01-01T20:35Z Direction chosen by the coordinator, nothing built yet: on this driver the second surface that is seen at once (bar or dock) gets a connection of its own and comes at once; everything that is not seen waits until the first connection is 0.7 s old. At most two connections, whatever the number of displays.
  - Before it is built, a short test on the test PC measures the cost. It is given up if the bar or the dock comes more than 50 ms later than today, or if it takes more than 40 MB
  - Expected at rest: 8 wakes a second in place of 138
- 2027-01-01T20:41Z Probe 5 ready for the test PC: the second surface's first picture from a device of its own beside a second swapchain on the first, ten times each, its memory and both threads' rate. It gives the remedy up at more than 50 ms later or more than 40 MB.
  - It ran whole in a hosted job; the figures there are the processor driver's and decide nothing. Not yet run on the test PC.
- 2027-01-01T20:41Z The test of the cost is ready and read, and goes to the test PC. Settled for the first version: the bar takes the extra connection, as the dock shares its app icons with the launcher; the bar's menus stay on the bar's connection. Windows of apps are left out of the first version
- 2027-01-01T20:43Z Fifth measurement on the PC: giving the menu bar a connection of its own to the graphics card keeps the driver at rest, but its first picture comes 67 ms later and it takes about 17 MB more. With nothing cached yet it is 380 ms. That is over the limit of 50 ms that the desktop's coordinator had set.
- 2027-01-01T20:44Z The cost is measured on the test PC: with a connection of its own the bar would come 67 ms later, at a limit of 50 named before, so that form is given up. Memory (17 MB) and rest (4 and 4 wakes a second) would be fine.
  - 59 of the 67 ms are the making of the connection. Left to try: making it ahead, at the same moment as the first. Measured before anything is built, with the same limit, and the dock no more than 10 ms later
- 2027-01-01T20:52Z Probe 5 ran on the test PC: a second device made when the bar asks shows it 67 ms later than a second swapchain, over the 50 ms named before; 59 ms of it is making the device. Its memory (3 MB and 14 MiB on the card) and rest (4 wakes a second each) are within.
  - Probe 6 ready for the test PC: the second device made ahead, beside the first; it ran whole in a hosted job, whose figures decide nothing. Nothing is built.
- 2027-01-01T20:52Z Before the larger repair (two connections made at once: about 230 lines in the renderer, and round a lock that is there because of crashes), the simplest is looked at: the bar's first picture comes about half a second later on this driver, if the sign-in's own movement hides it. Its space is reserved at once in any case, so windows are placed right. The times come from the test PC's journal
- 2027-01-01T20:56Z Decided by the coordinator: the simple way. On this driver, every drawing surface after a program's first waits until the connection is 0.6 s old. Nothing else is built.
  - Four sign-ins read from the test PC's journal: the desktop is first seen 0.7 to 1.15 s after its program starts, so the wait is hidden in three of four and level in the fourth
  - It can be seen only after a fault of the desktop's program, which is rare
  - The space of bar and dock is reserved at once, so windows are placed right and the sign-in gets no longer. Expected at rest: 4 wakes a second in place of 138
  - For desktop 95, with a check that is red before, and a last count on the test PC
- 2027-01-01T21:01Z Remedy built: renderer commit 2103cfac (branch kit/t3081-nvidia-wait): on NVIDIA, a further layer surface waits until the device is 600 ms old. Red and green hosted runs started, both processors.
- 2027-01-01T21:36Z Check (hosted, llvmpipe, rule forced on): red on the old renderer (second swapchain at device+100 to 200 ms, arm64 and x86_64); first green run on arm64 (second at device+604 ms after a restart, zone told at once, bar drawn, at rest 0 pictures). Reruns with picture times and a sharper closed-while-waiting case are running.
- 2027-01-01T21:54Z Rule on, hosted, both processors: after a restart of the desktop the bar picture is at device+610 ms (about +110 to +165 ms without); on a first, cold start it is level with no rule. Idle after: 0 pictures in 5 s, 0.0% of a processor.
  - A native module of the branch for x86_64 was built in a hosted job (run 53203694228, without the terminal engine). It needs glibc 2.43.
  - Last green runs with a corrected test of a surface closed while it waits are running.
- 2027-01-01T22:06Z Check green on both processors with the rule forced on (hosted runs 53205427985 and 53205439595, 36 ok, 0 failures). Branches pushed, waiting for the coordinator: the rate on the PC is still to be measured.
- 2027-01-01T22:06Z The remedy is read and in kit/joint-95 (renderer pin-2027-01-01d). What it does on the test PC is counted by OS on image 44
- 2027-01-01T22:32Z The owner has paused the test PC (2027-01-01, 14:30). The count of wakeups there waits until they say to go on
- 2027-01-01T23:22Z On main with desktop 95 (238692235e); its whole run was green on both processors (53209731947). Open until it is seen on an image
- 2027-01-01T23:29Z The test PC is in use again (owner, 2027-01-01 15:29). The count waits for its turn there, on an image with desktop 94 or later
