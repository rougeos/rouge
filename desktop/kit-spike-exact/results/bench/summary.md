#### PSS, one instance, 3 s after first frame (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Exact minimal, CPU painter | 62.9 | 42.2 | 66.7 | 47.0 |
| Exact task list, CPU painter | 89.8 | 52.2 | 99.2 | 56.6 |
| Exact task list, Vello (lavapipe) | 409.1 | 394.0 | 419.6 | 354.9 |

#### RSS, one instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Exact minimal, CPU painter | 66.0 | 45.2 | 68.9 | 49.2 |
| Exact task list, CPU painter | 92.9 | 55.3 | 101.4 | 58.7 |
| Exact task list, Vello (lavapipe) | 413.0 | 398.0 | 422.7 | 358.1 |

#### USS (private memory), one instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Exact minimal, CPU painter | 61.8 | 41.1 | 66.6 | 46.9 |
| Exact task list, CPU painter | 88.7 | 51.1 | 99.0 | 56.4 |
| Exact task list, Vello (lavapipe) | 407.4 | 392.3 | 418.8 | 354.2 |

#### Threads, one instance

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Exact minimal, CPU painter | 11 | 11 | 11 | 11 |
| Exact task list, CPU painter | 21 | 15 | 23 | 15 |
| Exact task list, Vello (lavapipe) | 40 | 19 | 38 | 17 |

#### Marginal PSS of the 2nd / 3rd instance (MB)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Exact minimal, CPU painter | 33.6 / 31.5 | 11.9 / 10.4 | 45.8 / 48.7 | 26.7 / 30.5 |
| Exact task list, CPU painter | 53.4 / 52.7 | 16.9 / 14.6 | 63.5 / 67.0 | 29.5 / 33.2 |
| Exact task list, Vello (lavapipe) | 331.0 / 331.3 | 259.2 / 263.0 | 363.6 / 359.8 | 291.5 / 294.0 |

#### CPU to first frame, first instance of the memory run (ms, sum of thread run time)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Exact minimal, CPU painter | 18 | 26 | 21 | 10 |
| Exact task list, CPU painter | 16 | 16 | 13 | 9 |
| Exact task list, Vello (lavapipe) | 514 | 1957 | 87 | 72 |

#### Idle over 10 s: CPU % of one core / context switches per second

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Exact minimal, CPU painter | 0.01 / 2 | 0.01 / 2 | 0.00 / 2 | 0.00 / 2 |
| Exact task list, CPU painter | 0.75 / 123 | 0.38 / 187 | 0.33 / 229 | 0.33 / 202 |
| Exact task list, Vello (lavapipe) | 0.95 / 173 | 0.65 / 198 | 0.44 / 173 | 0.39 / 205 |

#### One-row change in a 1,000-row task list: CPU ms per change (100 changes, 10 per second)

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Exact task list, CPU painter | 1.8 | 2.8 | 1.9 | 2.4 |
| Exact task list, Vello (lavapipe) | 8.6 | 7.0 | 10.0 | 8.0 |

#### Continuous animation: CPU ms per frame (frames/s, CPU % of one core), 8 s

| app | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Exact demo Visual tab, CPU painter | 17.081 (54.1 fps, 92.4 %) | 17.166 (56.1 fps, 96.3 %) | 13.149 (57.9 fps, 76.1 %) | 14.51 (56.2 fps, 81.6 %) |
| Exact demo Visual tab, Vello (lavapipe) | 116.508 (23.7 fps, 276.6 %) | 73.242 (13.6 fps, 99.8 %) | 175.148 (21.7 fps, 380.9 %) | 163.152 (6.1 fps, 99.9 %) |

#### Start-up to first frame (warm, 15 runs, 800x600): wall ms median / min; CPU ms median / min

| app | config | runs | wall median | wall min | CPU median | CPU min |
|---|---|---|---|---|---|---|
| Exact minimal, CPU painter | default | 15 | 23 | 13 | 22 | 14 |
| Exact minimal, CPU painter | single | 15 | 17 | 15 | 15 | 14 |
| Exact minimal, Vello (lavapipe) | default | 15 | 184 | 169 | 125 | 114 |
| Exact minimal, Vello (lavapipe) | single | 15 | 261 | 218 | 128 | 102 |
| Exact task list, CPU painter | default | 15 | 18 | 14 | 19 | 14 |
| Exact task list, CPU painter | single | 15 | 21 | 14 | 17 | 13 |
| Exact task list, Vello (lavapipe) | default | 15 | 147 | 105 | 98 | 67 |
| Exact task list, Vello (lavapipe) | single | 15 | 258 | 158 | 107 | 76 |

#### Shared libraries mapped (any app, first instance)

- `/usr/lib/ld-linux-aarch64.so.1`
- `/usr/lib64/libLLVM.so.22.1`
- `/usr/lib64/libSPIRV-Tools.so`
- `/usr/lib64/libVkLayer_MESA_device_select.so`
- `/usr/lib64/libX11-xcb.so.1.0.0`
- `/usr/lib64/libX11.so.6.4.0`
- `/usr/lib64/libXau.so.6.0.0`
- `/usr/lib64/libc.so.6`
- `/usr/lib64/libdisplay-info.so.0.3.0`
- `/usr/lib64/libdrm.so.2.134.0`
- `/usr/lib64/libedit.so.0.0.78`
- `/usr/lib64/libexpat.so.1.13.0`
- `/usr/lib64/libffi.so.8.2.0`
- `/usr/lib64/libgcc_s-16-20261029.so.1`
- `/usr/lib64/liblzma.so.5.8.2`
- `/usr/lib64/libm.so.6`
- `/usr/lib64/libstdc++.so.6.0.36`
- `/usr/lib64/libtinfo.so.6.6`
- `/usr/lib64/libudev.so.1.7.12`
- `/usr/lib64/libvulkan.so.1.4.341`
- `/usr/lib64/libvulkan_lvp.so`
- `/usr/lib64/libwayland-client.so.0.26.0`
- `/usr/lib64/libxcb-dri3.so.0.1.0`
- `/usr/lib64/libxcb-present.so.0.0.0`
- `/usr/lib64/libxcb-randr.so.0.1.0`
- `/usr/lib64/libxcb-shm.so.0.0.0`
- `/usr/lib64/libxcb-sync.so.1.0.0`
- `/usr/lib64/libxcb-xfixes.so.0.0.0`
- `/usr/lib64/libxcb.so.1.1.0`
- `/usr/lib64/libxml2.so.2.12.10`
- `/usr/lib64/libxshmfence.so.1.0.0`
- `/usr/lib64/libz.so.1.3.1.zlib-ng`
- `/usr/lib64/libzstd.so.1.6.0`
