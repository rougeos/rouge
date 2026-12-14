#### PSS, one instance, idle 3 s after first frame (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | 38.0 | 29.3 | 44.3 | 34.7 |
| React on GTK 4 (GTKX), Node, minimal | 135.2 | 117.0 | 143.8 | 123.4 |
| React on GTK 4 (GTKX), Node, task list | 145.2 | 130.1 | 152.8 | 138.5 |
| React on GTK 4 (GTKX), Bun, minimal | 128.4 | 113.7 | 134.5 | 119.2 |
| React on GTK 4 (GTKX), Bun, task list | 143.4 | 128.6 | 150.0 | 133.6 |

#### RSS, one instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | 49.0 | 40.3 | 54.4 | 44.8 |
| React on GTK 4 (GTKX), Node, minimal | 146.5 | 128.4 | 154.3 | 134.0 |
| React on GTK 4 (GTKX), Node, task list | 157.4 | 142.3 | 164.2 | 149.9 |
| React on GTK 4 (GTKX), Bun, minimal | 139.8 | 125.1 | 145.0 | 129.7 |
| React on GTK 4 (GTKX), Bun, task list | 155.6 | 140.8 | 161.5 | 145.0 |

#### USS (private memory), one instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | 31.8 | 23.1 | 39.1 | 29.5 |
| React on GTK 4 (GTKX), Node, minimal | 128.7 | 110.6 | 138.3 | 118.0 |
| React on GTK 4 (GTKX), Node, task list | 137.9 | 122.8 | 146.5 | 132.2 |
| React on GTK 4 (GTKX), Bun, minimal | 122.1 | 107.3 | 129.0 | 113.8 |
| React on GTK 4 (GTKX), Bun, task list | 136.1 | 121.4 | 143.8 | 127.3 |

#### PSS anonymous / file-backed, one instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | 16.6 / 20.5 | 7.9 / 20.5 | 15.9 / 20.4 | 6.4 / 20.4 |
| React on GTK 4 (GTKX), Node, minimal | 70.3 / 63.9 | 52.3 / 63.8 | 72.1 / 63.7 | 51.8 / 63.7 |
| React on GTK 4 (GTKX), Node, task list | 75.7 / 68.5 | 56.2 / 73.0 | 76.5 / 68.4 | 57.7 / 72.8 |
| React on GTK 4 (GTKX), Bun, minimal | 57.2 / 60.7 | 42.5 / 60.7 | 56.2 / 60.7 | 41.1 / 60.5 |
| React on GTK 4 (GTKX), Bun, task list | 67.3 / 65.2 | 52.6 / 65.1 | 67.3 / 64.9 | 50.8 / 64.9 |

#### Threads, one instance

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | 6 | 6 | 6 | 6 |
| React on GTK 4 (GTKX), Node, minimal | 12 | 12 | 12 | 12 |
| React on GTK 4 (GTKX), Node, task list | 12 | 12 | 12 | 12 |
| React on GTK 4 (GTKX), Bun, minimal | 20 | 12 | 20 | 12 |
| React on GTK 4 (GTKX), Bun, task list | 20 | 12 | 20 | 12 |

#### Marginal PSS of the 2nd / 3rd instance (MB): growth of total PSS

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | 20.9 / 21.0 | 11.6 / 10.3 | 24.3 / 24.4 | 24.2 / 24.3 |
| React on GTK 4 (GTKX), Node, minimal | 75.4 / 72.9 | 56.0 / 54.0 | 80.5 / 80.7 | 63.0 / 60.4 |
| React on GTK 4 (GTKX), Node, task list | 80.7 / 80.5 | 62.2 / 61.4 | 93.8 / 92.7 | 75.7 / 74.3 |
| React on GTK 4 (GTKX), Bun, minimal | 58.3 / 58.3 | 43.4 / 44.5 | 66.6 / 66.5 | 50.8 / 51.6 |
| React on GTK 4 (GTKX), Bun, task list | 71.7 / 71.3 | 54.7 / 55.6 | 84.2 / 83.4 | 68.6 / 69.4 |

#### USS of the 2nd / 3rd instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | 16.0 / 17.0 | 6.7 / 6.3 | 14.3 / 15.2 | 14.2 / 15.1 |
| React on GTK 4 (GTKX), Node, minimal | 72.3 / 70.7 | 52.9 / 51.8 | 78.4 / 79.4 | 60.8 / 59.1 |
| React on GTK 4 (GTKX), Node, task list | 75.7 / 76.5 | 57.3 / 57.3 | 83.8 / 83.5 | 65.6 / 65.1 |
| React on GTK 4 (GTKX), Bun, minimal | 56.9 / 56.2 | 42.0 / 42.3 | 65.7 / 65.3 | 49.7 / 50.3 |
| React on GTK 4 (GTKX), Bun, task list | 68.3 / 67.4 | 52.6 / 51.6 | 76.1 / 74.3 | 59.7 / 60.2 |

#### Idle over 10 s: CPU % of one core (utime+stime ticks) / context switches per second (n/a: a thread exited during the window)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | 0.00 / 0.0 | 0.00 / 0.1 | 0.00 / 0.0 | 0.00 / 0.2 |
| React on GTK 4 (GTKX), Node, minimal | 0.00 / 0.0 | 0.00 / 0.0 | 0.00 / 0.0 | 0.00 / 0.0 |
| React on GTK 4 (GTKX), Node, task list | 0.00 / 0.1 | 0.00 / 0.0 | 0.10 / 0.1 | 0.00 / 0.0 |
| React on GTK 4 (GTKX), Bun, minimal | 0.40 / 103.4 | 0.20 / n/a | 0.30 / 124.7 | 0.10 / n/a |
| React on GTK 4 (GTKX), Bun, task list | 0.20 / 88.6 | 0.30 / n/a | 0.30 / 116.1 | 0.10 / n/a |

Memory phase load average (1 min) ranged 0.2 to 3.6 on 9 vCPUs.

#### Start-up to first frame (warm, 15 runs)

| app | config | runs | CPU ms min | CPU ms median | wall ms min | wall ms median | app's own first-paint ms (median) | first buffer size | load (1 min) |
|---|---|---|---|---|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | default | 15 | 69 | 92 | 66 | 88 | – | 800x600 | 3.2–3.4 |
| GTK 4 (C, Cairo) minimal: reference, same session | single | 15 | 85 | 131 | 87 | 134 | – | 800x600 | 3.0–3.1 |
| React on GTK 4 (GTKX), Node, minimal | default | 15 | 201 | 347 | 176 | 304 | – | 320x200 | 2.7–2.8 |
| React on GTK 4 (GTKX), Node, minimal | single | 15 | 140 | 166 | 141 | 167 | – | 320x200 | 2.5–2.6 |
| React on GTK 4 (GTKX), Node, task list | default | 15 | 198 | 232 | 170 | 196 | 195 | 460x620 | 2.5–2.8 |
| React on GTK 4 (GTKX), Node, task list | single | 15 | 248 | 454 | 250 | 552 | 551 | 460x620 | 2.5–2.8 |
| React on GTK 4 (GTKX), Bun, minimal | default | 15 | 328 | 447 | 257 | 350 | – | 320x200 | 2.5–2.6 |
| React on GTK 4 (GTKX), Bun, minimal | single | 15 | 227 | 528 | 229 | 530 | – | 320x200 | 2.5–3.0 |
| React on GTK 4 (GTKX), Bun, task list | default | 15 | 331 | 540 | 238 | 400 | 399 | 460x620 | 3.0–3.1 |
| React on GTK 4 (GTKX), Bun, task list | single | 15 | 294 | 389 | 295 | 391 | 391 | 460x620 | 3.2–3.5 |

#### One-row change in a 1,000-row task list: CPU ms per change (100 changes, 10 per second)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| React on GTK 4 (GTKX), Node, task list | 14.1 | 18.2 | 6.0 | 9.5 |
| React on GTK 4 (GTKX), Node, task list, all rows in a box | 76.5 | 100.3 | 18.4 | 19.4 |
| React on GTK 4 (GTKX), Bun, task list | 32.7 | 25.3 | 9.9 | 10.1 |
| React on GTK 4 (GTKX), Bun, task list, all rows in a box | 57.7 | 62.5 | 26.1 | 23.5 |

