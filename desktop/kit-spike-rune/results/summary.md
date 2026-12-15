#### PSS, one instance, idle 3 s after first frame (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Rune minimal, CPU painter only | 63.5 | 34.0 | 65.2 | 37.7 |
| Rune task list, CPU painter only | 83.6 | 51.6 | 66.2 | 57.5 |
| Rune minimal, as shipped (CPU-first) | 168.1 | 112.5 | 183.4 | 125.6 |
| Rune task list, as shipped (CPU-first) | 190.7 | 130.3 | 206.5 | 143.1 |
| Rune minimal, GPU path (lavapipe) | 255.7 | 187.6 | 278.7 | 199.5 |
| Rune task list, GPU path (lavapipe) | 284.7 | 204.1 | 302.8 | 218.1 |

#### USS (private memory), one instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Rune minimal, CPU painter only | 61.4 | 31.9 | 64.2 | 36.7 |
| Rune task list, CPU painter only | 80.6 | 48.8 | 64.5 | 55.8 |
| Rune minimal, as shipped (CPU-first) | 165.2 | 109.6 | 181.6 | 123.9 |
| Rune task list, as shipped (CPU-first) | 187.2 | 126.8 | 204.2 | 140.8 |
| Rune minimal, GPU path (lavapipe) | 251.9 | 183.8 | 276.9 | 197.6 |
| Rune task list, GPU path (lavapipe) | 280.4 | 199.8 | 300.9 | 216.2 |

#### Marginal PSS of the 2nd / 3rd instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Rune minimal, CPU painter only | 37.9 / 38.8 | 8.7 / 8.7 | 50.7 / 48.8 | 21.2 / 21.4 |
| Rune task list, CPU painter only | 42.7 / 43.2 | 13.8 / 9.7 | 55.3 / 55.2 | 32.9 / 25.2 |
| Rune minimal, as shipped (CPU-first) | 100.2 / 101.8 | 44.7 / 44.1 | 49.8 / 116.9 | 57.5 / 57.6 |
| Rune task list, as shipped (CPU-first) | 108.5 / 106.3 | 47.9 / 47.2 | 120.7 / 120.1 | 61.1 / 60.6 |
| Rune minimal, GPU path (lavapipe) | 179.4 / 174.5 | 98.8 / 98.1 | 185.9 / 195.1 | 117.5 / 115.8 |
| Rune task list, GPU path (lavapipe) | 182.1 / 181.4 | 102.1 / 101.7 | 202.2 / 202.4 | 120.5 / 120.6 |

#### Threads, one instance

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Rune minimal, CPU painter only | 17.0 | 9.0 | 16.0 | 9.0 |
| Rune task list, CPU painter only | 17.0 | 10.0 | 17.0 | 10.0 |
| Rune minimal, as shipped (CPU-first) | 35.0 | 10.0 | 36.0 | 9.0 |
| Rune task list, as shipped (CPU-first) | 37.0 | 11.0 | 37.0 | 11.0 |
| Rune minimal, GPU path (lavapipe) | 48.0 | 11.0 | 47.0 | 12.0 |
| Rune task list, GPU path (lavapipe) | 48.0 | 12.0 | 49.0 | 13.0 |

#### Idle over 10 s: CPU % of one core / context switches per second

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Rune minimal, CPU painter only | 0.00 / 4.2 | 0.00 / 4.2 | 0.00 / 2.5 | 0.00 / 4.2 |
| Rune task list, CPU painter only | 0.00 / 2.2 | 0.00 / 4.2 | 0.00 / 2.2 | 0.00 / 4.6 |
| Rune minimal, as shipped (CPU-first) | 0.00 / 2.2 | 0.00 / 4.3 | 0.00 / 4.2 | 0.10 / 2.6 |
| Rune task list, as shipped (CPU-first) | 0.00 / 4.1 | 0.00 / 4.3 | 0.00 / 4.2 | 0.00 / 4.1 |
| Rune minimal, GPU path (lavapipe) | 0.00 / 4.1 | 0.00 / 2.2 | 0.00 / 2.2 | 0.00 / 4.1 |
| Rune task list, GPU path (lavapipe) | 0.00 / 2.2 | 0.00 / 2.3 | 0.00 / 4.6 | 0.00 / 4.2 |

#### Start-up to first frame (warm, 15 runs)

| app | config | size | runs | CPU ms min | CPU ms median | wall ms min | wall ms median | first buffer | load (1 min) |
|---|---|---|---|---|---|---|---|---|---|
| Rune minimal, CPU painter only | default | 800x600 | 15 | 10 | 10 | 12 | 13 | 800x600 | 4.7–4.8 |
| Rune minimal, CPU painter only | single | 800x600 | 15 | 9 | 10 | 20 | 20 | 800x600 | 4.6–4.7 |
| Rune minimal, CPU painter only | default | 1920x1080 | 15 | 7 | 9 | 9 | 11 | 800x600 | 2.7–2.9 |
| Rune minimal, CPU painter only | single | 1920x1080 | 15 | 4 | 6 | 13 | 14 | 800x600 | 2.7–2.8 |
| Rune task list, CPU painter only | default | 800x600 | 15 | 25 | 29 | 21 | 25 | 1000x760 | 4.5–4.8 |
| Rune task list, CPU painter only | single | 800x600 | 15 | 21 | 23 | 40 | 45 | 1000x760 | 4.6–4.8 |
| Rune task list, CPU painter only | default | 1920x1080 | 15 | 19 | 22 | 15 | 19 | 1000x760 | 2.6–2.7 |
| Rune task list, CPU painter only | single | 1920x1080 | 15 | 17 | 18 | 26 | 29 | 1000x760 | 2.5–2.6 |
| Rune minimal, as shipped (CPU-first) | default | 800x600 | 15 | 24 | 28 | 20 | 22 | 800x600 | 4.7–4.8 |
| Rune minimal, as shipped (CPU-first) | single | 800x600 | 15 | 20 | 26 | 35 | 48 | 800x600 | 4.7–4.8 |
| Rune minimal, as shipped (CPU-first) | default | 1920x1080 | 15 | 16 | 18 | 13 | 14 | 800x600 | 2.5–2.6 |
| Rune minimal, as shipped (CPU-first) | single | 1920x1080 | 15 | 12 | 15 | 21 | 26 | 800x600 | 2.5–2.9 |
| Rune task list, as shipped (CPU-first) | default | 800x600 | 15 | 44 | 55 | 28 | 31 | 1000x760 | 4.6–4.7 |
| Rune task list, as shipped (CPU-first) | single | 800x600 | 15 | 41 | 51 | 55 | 67 | 1000x760 | 4.6–4.8 |
| Rune task list, as shipped (CPU-first) | default | 1920x1080 | 15 | 35 | 41 | 18 | 22 | 1000x760 | 2.9–2.9 |
| Rune task list, as shipped (CPU-first) | single | 1920x1080 | 15 | 29 | 33 | 39 | 42 | 1000x760 | 2.9–3.0 |
| Rune minimal, GPU path (lavapipe) | default | 800x600 | 15 | 50 | 149 | 174 | 212 | 800x600 | 4.6–4.7 |
| Rune minimal, GPU path (lavapipe) | single | 800x600 | 15 | 115 | 124 | 185 | 208 | 800x600 | 4.5–4.6 |
| Rune minimal, GPU path (lavapipe) | default | 1920x1080 | 15 | 78 | 118 | 109 | 163 | 800x600 | 2.5–2.8 |
| Rune minimal, GPU path (lavapipe) | single | 1920x1080 | 15 | 87 | 112 | 137 | 178 | 800x600 | 2.8–3.2 |
| Rune task list, GPU path (lavapipe) | default | 800x600 | 15 | 141 | 149 | 188 | 198 | 1000x760 | 4.5–5.2 |
| Rune task list, GPU path (lavapipe) | single | 800x600 | 15 | 132 | 142 | 210 | 225 | 1000x760 | 5.2–5.3 |
| Rune task list, GPU path (lavapipe) | default | 1920x1080 | 15 | 51 | 132 | 148 | 175 | 1000x760 | 3.0–3.1 |
| Rune task list, GPU path (lavapipe) | single | 1920x1080 | 15 | 125 | 211 | 198 | 359 | 1000x760 | 3.0–3.6 |

#### One-row change in a 1,000-row task list: CPU ms per change (100 changes, 10 per second)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Rune task list, CPU painter only | 5.3 | 5.8 | 16.8 | 10.9 |
| Rune task list, as shipped (CPU-first) | 15.6 | 6.9 | 17.2 | 12.6 |
| Rune task list, GPU path (lavapipe) | 11.7 | 16.6 | 17.4 | 14.1 |

#### Continuous animation (Visual tab, loops and backdrop blur): CPU ms per frame (frames/s, CPU % of one core), 8 s

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Rune task list, CPU painter only | 20.8 (31.7 fps, 65.9 %) | 9.9 (29.1 fps, 28.8 %) | 25.5 (32.1 fps, 81.8 %) | 9.8 (28.4 fps, 27.8 %) |
| Rune task list, as shipped (CPU-first) | 22.8 (31.7 fps, 72.3 %) | 9.6 (29.7 fps, 28.5 %) | 23.3 (31.7 fps, 73.8 %) | 10.0 (28.6 fps, 28.6 %) |
| Rune task list, GPU path (lavapipe) | 11.4 (55.2 fps, 63.2 %) | 8.1 (57.1 fps, 46.2 %) | 24.6 (56.5 fps, 138.9 %) | 9.0 (54.1 fps, 48.9 %) |

Load average (1 min) during the runs: 0.7 to 5.3 on 9 vCPUs.

Shared objects mapped (800x600, default): Rune minimal, as shipped (CPU-first) 49, Rune task list, as shipped (CPU-first) 59, Rune minimal, CPU painter only 15, Rune task list, CPU painter only 28, Rune minimal, GPU path (lavapipe) 49, Rune task list, GPU path (lavapipe) 59 (list in `results/libs.txt`).
