### Memory: one runtime per app against one shared engine

Total PSS in MB over every process of the engine (or of all Electron apps), 3 s after each app's first frame. Ranges are over rounds.

| variant | 0 apps | 1 app | 2 apps | 5 apps | 10 apps | each further app (1→2 / 2→5 / 5→10, per app) | processes at max | load |
|---|---|---|---|---|---|---|---|---|
| electron | – | 389 | 587–589 | 1174–1185 | 2123–2140 | 198 / 197 / 190 | 80 | 0.1–1.9 |
| electron-sw | – | 330–331 | 490–495 | 977–984 | 1749–1754 | 162 / 163 / 154 | 90 | 0.5–1.4 |
| chromium-same | 379 | 538–539 | 601–611 | 838–866 | 1170–1253 | 67 / 82 / 72 | 19 | 0.2–2.5 |
| chromium-diff | 380 | 532–545 | 594–610 | 833–876 | 1165–1268 | 63 / 84 / 72 | 19 | 0.1–4.0 |
| chromium-same-lean | 263–285 | 465–473 | 546–560 | 779–826 | 1087–1227 | 84 / 83 / 71 | 20 | 1.0–3.8 |
| chromium-diff-lean | 285–286 | 463–477 | 542–567 | 750–832 | 1091–1216 | 84 / 79 / 73 | 20 | 0.7–5.8 |
| ehost-same-sw | 194 | 346–353 | 424–439 | 656–703 | 1036–1079 | 82 / 83 / 76 | 17 | 1.5–5.5 |
| ehost-diff-sw | 193 | 343–353 | 423–440 | 660–703 | 1004–1110 | 83 / 83 / 75 | 17 | 1.2–5.6 |
| webkit-diff | 42–44 | 384–388 | 468–471 | 712–716 | 1110–1118 | 84 / 82 / 80 | 12 | 1.2–5.2 |

PSS by process type, one app (MB, first round):

| variant | breakdown |
|---|---|
| electron | renderer 126 (1), browser 106 (1), gpu-process 88 (1), utility:network 34 (1), zygote 34 (3), crashpad 2 (1) |
| electron-sw | renderer 126 (1), browser 85 (1), gpu-process 51 (1), zygote 32 (3), utility:network 29 (1), broker 5 (1), crashpad 1 (1) |
| chromium-same | renderer 200 (4), browser 160 (1), gpu-process 98 (1), utility:network 40 (1), zygote 31 (3), utility:storage 9 (1), crashpad 1 (1) |
| chromium-diff | renderer 205 (4), browser 160 (1), gpu-process 98 (1), utility:network 40 (1), zygote 31 (3), utility:storage 9 (1), crashpad 1 (1) |
| chromium-same-lean | renderer 169 (2), browser 161 (1), gpu-process 50 (1), utility:network 42 (1), zygote 31 (3), utility:storage 11 (1), broker 8 (1), crashpad 1 (1) |
| chromium-diff-lean | renderer 173 (2), browser 161 (1), gpu-process 50 (1), utility:network 42 (1), zygote 31 (3), utility:storage 11 (1), broker 8 (1), crashpad 1 (1) |
| ehost-same-sw | renderer 125 (1), browser 105 (1), gpu-process 51 (1), utility:network 35 (1), zygote 32 (3), broker 5 (1) |
| ehost-diff-sw | renderer 125 (1), browser 104 (1), gpu-process 51 (1), utility:network 35 (1), zygote 31 (3), broker 5 (1) |
| webkit-diff | browser 384 (3) |

Idle over 10 s, summed over all processes: CPU % of one core / context switches per second.

| variant | apps | CPU % | switches/s |
|---|---|---|---|
| electron | 1 | 0.1 | 8–10 |
| electron | 10 | 4.6–5.6 | 69–87 |
| electron-sw | 1 | 0.1 | 6–9 |
| electron-sw | 10 | 3.1–5.3 | 91–109 |
| chromium-same | 0 | 0.1–0.2 | 7 |
| chromium-same | 1 | 0.2 | 11–12 |
| chromium-same | 10 | 3.0–4.5 | 72–87 |
| chromium-diff | 0 | 0.1–0.2 | 7–12 |
| chromium-diff | 1 | 0.2–0.3 | 12–13 |
| chromium-diff | 10 | 2.4–7.8 | 61–84 |
| chromium-same-lean | 0 | 0.1–4.1 | 8–24 |
| chromium-same-lean | 1 | 0.1–0.2 | 11–13 |
| chromium-same-lean | 10 | 1.9–28.9 | 46–72 |
| chromium-diff-lean | 0 | 0.1–1.3 | 6–7 |
| chromium-diff-lean | 1 | 0.2–1.8 | 14–130 |
| chromium-diff-lean | 10 | 1.3–3.8 | 58–80 |
| ehost-same-sw | 0 | 0.0 | 0 |
| ehost-same-sw | 1 | 0.1 | 8–10 |
| ehost-same-sw | 10 | 4.7–4.9 | 67–83 |
| ehost-diff-sw | 0 | 0.0 | 0 |
| ehost-diff-sw | 1 | 0.1 | 7–10 |
| ehost-diff-sw | 10 | 1.7–5.2 | 68–86 |
| webkit-diff | 0 | 0.0 | 0 |
| webkit-diff | 1 | 1.1–1.3 | 178–213 |
| webkit-diff | 10 | -1.5–-0.7 | -81–-39 |


### Memory: process-model settings of the shared engine

Total PSS in MB over every process of the engine (or of all Electron apps), 3 s after each app's first frame. Ranges are over rounds.

| variant | 0 apps | 1 app | 2 apps | 5 apps | 10 apps | each further app (1→2 / 2→5 / 5→10, per app) | processes at max | load |
|---|---|---|---|---|---|---|---|---|
| chromium-diff-lean-pps | 285 | 462 | 542 | 773 | 1092 | 80 / 77 / 64 | 20 | 4.2–5.1 |
| chromium-same-lean-pps | 285 | 463 | 522 | 659 | 840 | 58 / 46 / 36 | 11 | 3.6–4.8 |
| chromium-diff-lean-limit1 | 286 | 459 | 538 | 781 | 1138 | 79 / 81 / 71 | 19 | 4.6–4.8 |
| chromium-diff-lean-nospare | 286 | 460 | 541 | 788 | 1151 | 81 / 82 / 73 | 19 | 3.9–4.5 |
| ehost-diff | 228 | 382 | 471 | 733 | 1148 | 88 / 87 / 83 | 16 | 2.3–3.6 |

PSS by process type, one app (MB, first round):

| variant | breakdown |
|---|---|
| chromium-diff-lean-pps | browser 160 (1), renderer 158 (2), gpu-process 50 (1), utility:network 42 (1), zygote 31 (3), utility:storage 11 (1), broker 8 (1), crashpad 1 (1) |
| chromium-same-lean-pps | browser 161 (1), renderer 159 (2), gpu-process 50 (1), utility:network 42 (1), zygote 31 (3), utility:storage 11 (1), broker 8 (1), crashpad 1 (1) |
| chromium-diff-lean-limit1 | browser 163 (1), renderer 147 (1), gpu-process 51 (1), utility:network 43 (1), zygote 34 (3), utility:storage 13 (1), broker 8 (1), crashpad 1 (1) |
| chromium-diff-lean-nospare | browser 163 (1), renderer 148 (1), gpu-process 51 (1), utility:network 43 (1), zygote 34 (3), utility:storage 13 (1), broker 8 (1), crashpad 1 (1) |
| ehost-diff | renderer 121 (1), browser 105 (1), gpu-process 88 (1), utility:network 35 (1), zygote 34 (3) |


### Memory with apps on the basics screen (no 1,000-row list)

Total PSS in MB over every process of the engine (or of all Electron apps), 3 s after each app's first frame. Ranges are over rounds.

| variant | 0 apps | 1 app | 2 apps | 5 apps | each further app (1→2 / 2→5 / 5→10, per app) | processes at max | load |
|---|---|---|---|---|---|---|---|
| electron-sw | – | 289 | 409 | 763 | 120 / 118 / – | 45 | 9.7–11.3 |
| chromium-diff-lean | 283 | 407 | 432 | 504 | 25 / 24 / – | 15 | 9.7–10.0 |
| ehost-diff-sw | 193 | 286 | 313 | 393 | 28 / 27 / – | 12 | 10.9–11.9 |
| webkit-diff | 40 | 343 | 400 | 557 | 58 / 52 / – | 7 | 9.7–10.8 |

PSS by process type, one app (MB, first round):

| variant | breakdown |
|---|---|
| electron-sw | browser 104 (1), renderer 61 (1), gpu-process 51 (1), utility:network 34 (1), zygote 31 (3), broker 5 (1), crashpad 1 (1) |
| chromium-diff-lean | browser 159 (1), renderer 106 (2), gpu-process 50 (1), utility:network 42 (1), zygote 31 (3), utility:storage 11 (1), broker 8 (1), crashpad 1 (1) |
| ehost-diff-sw | browser 103 (1), renderer 59 (1), gpu-process 51 (1), utility:network 35 (1), zygote 31 (3), broker 5 (1) |
| webkit-diff | browser 343 (3) |


### Start-up to first frame

Wall time from launch to the window's map (compositor) and to the page's first contentful paint (the engine's own presentation time), ms: median (min–max). CPU: summed over the engine's processes at that point (own runtime, engine not running) or the engine's added CPU plus the launcher's (engine running).

| variant | mode | temp | n | to map | to first contentful paint | CPU ms | load |
|---|---|---|---|---|---|---|---|
| electron-sw | own-runtime | warm | 3 | 1593 (290–2514) | 1802 (422–2701) | 2950 (890–4640) | 2.0–13.1 |
| electron-sw | own-runtime | cold | 3 | 580 (407–1521) | 724 (462–1669) | 1610 (1100–2330) | 2.0–13.1 |
| chromium-diff-lean | engine-not-running | warm | 3 | 1308 (711–3940) | 1542 (919–4166) | 4020 (1920–7180) | 1.9–13.8 |
| chromium-diff-lean | engine-running | warm | 15 | 868 (151–1854) | 1064 (153–2008) | 1644 (339–3259) | 1.4–13.8 |
| chromium-diff-lean | engine-not-running | cold | 3 | 2681 (603–4124) | 2964 (641–4400) | 4510 (1320–6920) | 1.8–14.2 |
| chromium-diff-lean | engine-running | cold | 3 | 684 (302–1304) | 781 (316–1654) | 1337 (595–2089) | 1.6–14.4 |
| chromium-diff | engine-not-running | warm | 3 | 1849 (557–2716) | 2537 (634–3673) | 4560 (1420–4850) | 1.6–14.3 |
| chromium-diff | engine-running | warm | 15 | 323 (163–3130) | 354 (179–3731) | 868 (370–5468) | 1.3–14.8 |
| chromium-diff | engine-not-running | cold | 3 | 956 (446–5314) | 1055 (476–5331) | 2740 (1110–7340) | 1.2–15.0 |
| chromium-diff | engine-running | cold | 3 | 832 (755–1365) | 1084 (910–1427) | 1539 (1132–2133) | 1.1–14.9 |
| ehost-diff-sw | engine-not-running | warm | 3 | 2016 (318–3170) | 2307 (399–3269) | 2630 (780–3950) | 1.3–14.7 |
| ehost-diff-sw | engine-running | warm | 15 | 28 (13–142) | 217 (58–555) | 470 (-370–970) | 1.5–15.7 |
| ehost-diff-sw | engine-not-running | cold | 3 | 634 (333–1309) | 1257 (370–1451) | 2020 (720–5360) | 2.0–15.0 |
| ehost-diff-sw | engine-running | cold | 3 | 183 (85–435) | 573 (163–624) | 860 (450–870) | 2.8–14.9 |
| webkit-diff | engine-not-running | warm | 3 | 2781 (1202–4511) | 3570 (1418–5392) | 3280 (1550–5260) | 3.2–16.1 |
| webkit-diff | engine-running | warm | 15 | 20 (7–134) | 342 (149–786) | 680 (490–1390) | 3.6–16.1 |
| webkit-diff | engine-not-running | cold | 2 | 1814 (1100–2527) | 2143 (1345–2941) | 2105 (1450–2760) | 13.1–13.7 |
| webkit-diff | engine-running | cold | 2 | 328 (219–436) | 512 (383–642) | 605 (490–720) | 12.9–13.3 |

### Interaction

| engine | click to frame, median / max (ms) | CPU per click (ms) | one-row change in 1,000, CPU ms | scroll 10,000 rows: rAF fps, CPU %, CPU ms per frame | load |
|---|---|---|---|---|---|
| electron-sw | 11.7–14.1 / 21.7–104.4 | 24.9–113.0 | 26.8–58.2 | 55–58, 24–32 %, 4.2–5.8 | 1.9–7.1 |
| chromium-diff-lean | 9.4–11.6 / 19.4–23.1 | 36.8–40.0 | 31.0–48.3 | 57–58, 26–38 %, 4.4–6.8 | 1.3–7.7 |
| ehost-diff-sw | 9.8–10.8 / 18.2–21.0 | 13.9–15.0 | 14.3–33.0 | 55–56, 29–33 %, 5.3–5.9 | 1.7–5.3 |

### Motion screen (continuous loops and backdrop blur)

| engine | CPU % of one core | main-thread frames/s | CPU ms per frame | load |
|---|---|---|---|---|
| electron-sw | 10–18 | 56 | 1.7–3.2 | 2.1–2.3 |
| chromium-diff-lean | 15–19 | 57–59 | 2.7–3.2 | 1.8–2.3 |
| ehost-diff-sw | 14–21 | 56–61 | 2.3–3.8 | 2.1–2.3 |

### Where the non-UI code runs (shared Chromium, lean, different origins)

| variant | apps | total PSS (MB) | of which Node (MB) | Node processes |
|---|---|---|---|---|
| ui-only | 1 | 465 | 0 | 0 |
| ui-only | 2 | 544 | 0 | 0 |
| ui-only | 5 | 740 | 0 | 0 |
| node-per-app | 1 | 531 | 70 | 1 |
| node-per-app | 2 | 636 | 97 | 2 |
| node-per-app | 5 | 942 | 177 | 5 |
| node-shared | 1 | 531 | 69 | 1 |
| node-shared | 2 | 611 | 72 | 1 |
| node-shared | 5 | 838 | 74 | 1 |

