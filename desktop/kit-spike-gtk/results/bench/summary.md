### PSS, one instance, idle 3 s after first frame (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | 33.6 | 28.9 | 44.6 | 36.1 |
| GTK 4 from Rust (Relm4) minimal, own theme | 40.7 | 29.8 | 47.5 | 35.0 |
| GTK 4 from Rust (Relm4) task list, own theme | 50.5 | 43.7 | 63.0 | 50.5 |
| GTK 4 from Rust task list, default renderer (Vulkan on lavapipe) | 294.8 | 207.7 | 300.1 | 208.1 |

### RSS, one instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | 44.5 | 39.8 | 54.8 | 46.2 |
| GTK 4 from Rust (Relm4) minimal, own theme | 51.4 | 40.6 | 57.6 | 45.2 |
| GTK 4 from Rust (Relm4) task list, own theme | 64.2 | 57.0 | 75.8 | 63.4 |
| GTK 4 from Rust task list, default renderer (Vulkan on lavapipe) | 308.5 | 221.4 | 313.3 | 221.4 |

### USS (private memory), one instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | 27.5 | 22.8 | 39.3 | 30.8 |
| GTK 4 from Rust (Relm4) minimal, own theme | 34.7 | 23.8 | 42.1 | 29.7 |
| GTK 4 from Rust (Relm4) task list, own theme | 41.3 | 34.7 | 55.0 | 42.5 |
| GTK 4 from Rust task list, default renderer (Vulkan on lavapipe) | 285.5 | 198.4 | 291.8 | 199.9 |

### Peak RSS (VmHWM), one instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | 44.5 | 39.8 | 55.8 | 47.9 |
| GTK 4 from Rust (Relm4) minimal, own theme | 51.4 | 40.6 | 59.1 | 46.8 |
| GTK 4 from Rust (Relm4) task list, own theme | 67.0 | 60.1 | 78.6 | 66.6 |
| GTK 4 from Rust task list, default renderer (Vulkan on lavapipe) | 308.5 | 221.9 | 313.3 | 221.4 |

### Threads, one instance

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | 6 | 6 | 6 | 6 |
| GTK 4 from Rust (Relm4) minimal, own theme | 7 | 7 | 7 | 7 |
| GTK 4 from Rust (Relm4) task list, own theme | 7 | 7 | 7 | 7 |
| GTK 4 from Rust task list, default renderer (Vulkan on lavapipe) | 46 | 14 | 46 | 10 |

### Window size actually reached (sway container), one instance

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | 800x600 | 800x600 | 1920x1080 | 1920x1080 |
| GTK 4 from Rust (Relm4) minimal, own theme | 800x600 | 800x600 | 1920x1080 | 1920x1080 |
| GTK 4 from Rust (Relm4) task list, own theme | 975x600 | 975x600 | 1920x1080 | 1920x1080 |
| GTK 4 from Rust task list, default renderer (Vulkan on lavapipe) | 975x600 | 975x600 | 1920x1080 | 1920x1080 |

### Marginal PSS of the 2nd / 3rd instance (MB): growth of total PSS

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | 19.3 / 21.3 | 12.9 / 10.9 | 33.9 / 36.3 | 25.9 / 24.5 |
| GTK 4 from Rust (Relm4) minimal, own theme | 21.2 / 19.7 | 9.8 / 8.7 | 29.1 / 27.8 | 16.1 / 16.1 |
| GTK 4 from Rust (Relm4) task list, own theme | 30.1 / 28.8 | 17.7 / 17.1 | 50.9 / 32.9 | 30.1 / 29.3 |
| GTK 4 from Rust task list, default renderer (Vulkan on lavapipe) | 203.3 / 202.8 | 115.3 / 114.2 | 210.7 / 209.8 | 121.6 / 117.5 |

### USS of the 2nd / 3rd instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | 14.4 / 17.3 | 8.2 / 6.9 | 23.8 / 25.1 | 15.8 / 15.3 |
| GTK 4 from Rust (Relm4) minimal, own theme | 18.3 / 17.6 | 6.8 / 6.5 | 26.9 / 26.6 | 14.0 / 14.8 |
| GTK 4 from Rust (Relm4) task list, own theme | 24.7 / 23.2 | 12.4 / 12.4 | 40.8 / 31.6 | 20.0 / 20.2 |
| GTK 4 from Rust task list, default renderer (Vulkan on lavapipe) | 200.0 / 200.5 | 111.8 / 111.9 | 208.4 / 208.4 | 119.3 / 116.2 |

### Idle over 10 s: CPU % of one core (utime+stime ticks) / context switches per second (n/a: a thread exited during the window)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | 0.00 / 0.0 | 0.00 / 0.1 | 0.00 / 0.0 | 0.00 / 0.1 |
| GTK 4 from Rust (Relm4) minimal, own theme | 0.00 / 0.0 | 0.00 / 0.0 | 0.00 / 0.0 | 0.00 / 0.0 |
| GTK 4 from Rust (Relm4) task list, own theme | 0.60 / 52.4 | 0.50 / 52.6 | 0.90 / 50.5 | 1.10 / 51.3 |
| GTK 4 from Rust task list, default renderer (Vulkan on lavapipe) | 0.50 / 53.3 | 0.60 / 53.3 | 0.20 / 50.2 | 1.10 / 50.8 |

Memory phase load average (1 min) ranged 0.6 to 3.3 on 9 vCPUs.

### Start-up to first frame (warm, 15 runs)

| app | config | runs | CPU ms min | CPU ms median | wall ms min | wall ms median | app's own first-paint ms (median) | first buffer size | load (1 min) |
|---|---|---|---|---|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same session | default | 15 | 41 | 63 | 39 | 58 | – | 800x600 | 1.4–1.4 |
| GTK 4 (C, Cairo) minimal: reference, same session | single | 15 | 38 | 41 | 38 | 42 | – | 800x600 | 1.3–1.4 |
| GTK 4 from Rust (Relm4) minimal, own theme | default | 15 | 28 | 30 | 24 | 26 | – | 800x600 | 1.3–1.3 |
| GTK 4 from Rust (Relm4) minimal, own theme | single | 15 | 29 | 31 | 30 | 33 | – | 800x600 | 1.3–1.3 |
| GTK 4 from Rust (Relm4) task list, own theme | default | 15 | 51 | 59 | 47 | 56 | – | 1100x760 | 1.3–1.3 |
| GTK 4 from Rust (Relm4) task list, own theme | single | 15 | 54 | 61 | 55 | 65 | – | 1100x760 | 1.2–1.6 |

### One-row change in a 1,000-row task list: CPU ms per change (100 changes, 10 per second)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 from Rust (Relm4) task list, own theme | 3.6 | 4.4 | 8.6 | 7.1 |

### Continuous animation: CPU ms per frame (frames/s, CPU % of one core), 8 s

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|

### Continuous animation, Visuals tab: CPU ms per frame (frames/s, CPU % of one core), 8 s

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 from Rust task list | 7.6 (55.4 fps, 42.0 %) | 8.0 (56.1 fps, 44.8 %) | 10.1 (57.7 fps, 58.5 %) | 11.3 (57.9 fps, 65.6 %) |
