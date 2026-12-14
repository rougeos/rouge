### PSS, one instance, idle 3 s after first frame (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same run | 36.6 | 28.0 | 43.4 | 34.7 |
| Day minimal (GTK 4 + libadwaita, Cairo) | 54.6 | 38.9 | 51.3 | 40.6 |
| Day task list (GTK 4 + libadwaita, Cairo) | 58.7 | 42.6 | 60.8 | 42.9 |

### RSS, one instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same run | 48.4 | 39.8 | 55.7 | 47.0 |
| Day minimal (GTK 4 + libadwaita, Cairo) | 67.9 | 52.2 | 69.6 | 58.9 |
| Day task list (GTK 4 + libadwaita, Cairo) | 73.3 | 56.1 | 83.5 | 61.4 |

### USS (private memory), one instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same run | 30.5 | 21.9 | 38.6 | 29.8 |
| Day minimal (GTK 4 + libadwaita, Cairo) | 47.2 | 31.5 | 41.3 | 30.6 |
| Day task list (GTK 4 + libadwaita, Cairo) | 50.1 | 35.0 | 46.4 | 32.6 |

### Peak RSS (VmHWM), one instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same run | 48.4 | 39.8 | 56.6 | 48.6 |
| Day minimal (GTK 4 + libadwaita, Cairo) | 67.9 | 52.2 | 70.9 | 60.9 |
| Day task list (GTK 4 + libadwaita, Cairo) | 73.3 | 56.1 | 83.5 | 63.3 |

### Threads, one instance

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same run | 6 | 6 | 6 | 6 |
| Day minimal (GTK 4 + libadwaita, Cairo) | 9 | 12 | 7 | 7 |
| Day task list (GTK 4 + libadwaita, Cairo) | 10 | 8 | 8 | 8 |

### Window size actually reached (sway container), one instance

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same run | 800x600 | 800x600 | 1920x1080 | 1920x1080 |
| Day minimal (GTK 4 + libadwaita, Cairo) | 800x600 | 800x600 | 1920x1080 | 1920x1080 |
| Day task list (GTK 4 + libadwaita, Cairo) | 800x600 | 800x600 | 1920x1080 | 1920x1080 |

### Marginal PSS of the 2nd / 3rd instance (MB): growth of total PSS

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same run | 21.9 / 20.3 | 11.4 / 11.5 | 34.6 / 34.2 | 25.9 / 23.8 |
| Day minimal (GTK 4 + libadwaita, Cairo) | 31.0 / 30.9 | 15.5 / 15.0 | 33.6 / 32.8 | 22.2 / 21.2 |
| Day task list (GTK 4 + libadwaita, Cairo) | 34.0 / 30.9 | 15.5 / 14.3 | 36.1 / 35.4 | 23.1 / 21.0 |

### USS of the 2nd / 3rd instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same run | 17.0 / 16.3 | 6.6 / 7.5 | 24.5 / 24.9 | 15.8 / 14.5 |
| Day minimal (GTK 4 + libadwaita, Cairo) | 26.4 / 27.3 | 10.9 / 11.5 | 22.5 / 22.7 | 11.1 / 11.1 |
| Day task list (GTK 4 + libadwaita, Cairo) | 30.5 / 28.4 | 13.1 / 12.8 | 25.2 / 25.6 | 11.9 / 10.9 |

### Idle over 10 s: CPU % of one core (utime+stime ticks) / context switches per second (n/a: a thread exited during the window)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same run | 0.00 / 0.0 | 0.00 / 0.1 | 0.00 / 0.0 | 0.00 / 0.1 |
| Day minimal (GTK 4 + libadwaita, Cairo) | 0.00 / 0.0 | 0.00 / 0.0 | 0.00 / 0.0 | 0.00 / 0.0 |
| Day task list (GTK 4 + libadwaita, Cairo) | 0.00 / 0.1 | 0.00 / 0.0 | 0.00 / 0.2 | 0.00 / 0.0 |

Memory phase load average (1 min) ranged 0.3 to 0.7 on 9 vCPUs.

### Start-up to first frame (warm, 15 runs)

| app | config | runs | CPU ms min | CPU ms median | wall ms min | wall ms median | app's own first-paint ms (median) | first buffer size | load (1 min) |
|---|---|---|---|---|---|---|---|---|---|
| GTK 4 (C, Cairo) minimal: reference, same run | default | 15 | 36 | 50 | 34 | 49 | – | 800x600 | 0.6–0.8 |
| GTK 4 (C, Cairo) minimal: reference, same run | single | 15 | 26 | 54 | 27 | 55 | – | 800x600 | 0.7–0.8 |
| Day minimal (GTK 4 + libadwaita, Cairo) | default | 15 | 72 | 96 | 71 | 93 | – | 800x600 | 0.6–0.7 |
| Day minimal (GTK 4 + libadwaita, Cairo) | single | 15 | 62 | 94 | 63 | 96 | – | 800x600 | 0.5–0.6 |
| Day task list (GTK 4 + libadwaita, Cairo) | default | 15 | 56 | 98 | 55 | 95 | – | 800x600 | 0.5–0.6 |
| Day task list (GTK 4 + libadwaita, Cairo) | single | 15 | 56 | 92 | 57 | 100 | – | 800x600 | 0.5–0.5 |

### One-row change in a 1,000-row task list: CPU ms per change (100 changes, 10 per second)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Day task list (GTK 4 + libadwaita, Cairo) | 4.2 | 4.1 | 16.0 | 15.1 |

### Continuous animation: CPU ms per frame (frames/s, CPU % of one core), 8 s

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
