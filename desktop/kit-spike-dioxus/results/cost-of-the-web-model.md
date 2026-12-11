# Cost of the HTML/CSS model: raw output of dev/cost.py and dev/size-by-crate.py
# Taken 2026-12-10 about 22:40 to 23:10 local, release builds, CPU renderer (vello_cpu, multithreaded), sway headless 1920x1080 scale 1.
# Load average is printed at the start of each part: the machine was busy with unrelated work, so start-up and frame timings are indicative only.
# Memory: single instances are a fullscreen 1920x1080 window; with 2 or 3 instances sway tiles them, so each window is smaller.

load average at start: ['17.75', '16.22', '12.95']

## Start to first frame (median of 7, warm page cache; first run listed separately)

| app | first run | median | min | max | RSS after 2 s idle | PSS after 2 s idle |
|---|---|---|---|---|---|---|
| minimal (one div, Dioxus + Blitz) | 1808 ms | 253 ms | 122 ms | 1083 ms | 83 MB | 81 MB |
| demo, Tasks screen | 1373 ms | 136 ms | 103 ms | 600 ms | 96 MB | 94 MB |

load average at start: ['17.49', '16.47', '13.23']

## Memory, idle after first frame (all instances alive at once)

| app | instances | RSS each (MB) | PSS each (MB) | total PSS (MB) | marginal PSS vs one fewer (MB) |
|---|---|---|---|---|---|
| minimal (one div, Dioxus + Blitz) | 1 | 83 | 81 | 81 | – |
| minimal (one div, Dioxus + Blitz) | 2 | 83/72 | 66/55 | 121 | 41 |
| minimal (one div, Dioxus + Blitz) | 3 | 85/71/68 | 64/50/49 | 163 | 42 |
| demo, Tasks screen | 1 | 96 | 93 | 93 | – |
| demo, Tasks screen | 2 | 95/83 | 75/63 | 138 | 45 |
| demo, Tasks screen | 3 | 96/84/84 | 71/59/61 | 191 | 53 |

load average at start: ['14.38', '15.84', '13.19']

## Memory breakdown, one idle instance, 1920x1080 window (PSS, MB)

| app | heap and anonymous | binary (code and data) | shared libraries | fonts (mapped files) | window buffers (shm/memfd) | other | total |
|---|---|---|---|---|---|---|---|
| minimal (one div, Dioxus + Blitz) | 43.2 | 19.6 | 2.5 | 0.2 | 15.8 | 0.8 | 82.1 |
| demo, Tasks screen | 47.5 | 22.2 | 2.8 | 3.0 | 15.8 | 0.8 | 92.1 |

load average at start: ['16.65', '16.35', '13.28']

## One-row change: the frame after a database write (bump a visible row)

| screen | runs | style+layout ms (median) | a11y ms | paint+present ms | whole frame ms |
|---|---|---|---|---|---|
| 10,000-row list (36 rows mounted) | 9 | 0.33 | 0.65 | 13.2 | 14.2 |

load average at start: ['9.32', '13.98', '12.76']

## Per-frame cost at 1920x1080, scale 1, renderer cpu

| scenario | frames/s | avg frame ms | p95 ms | style+layout ms | a11y ms | paint+present ms | CPU (of one core) |
|---|---|---|---|---|---|---|---|
| Visual screen, animation running | 30.8 | 30.4 | 68.4 | 1.00 | 0.00 | 29.4 | 170 % |
| Visual screen, idle | 0 | – | – | – | – | – | 0 % |
| 10,000-row list, continuous wheel scrolling | 17.6 | 10.2 | 18.6 | 0.40 | 1.21 | 8.6 | 22 % |

load average at start: ['8.26', '13.43', '12.60']

## Per-frame cost at 1920x1080, scale 1, renderer cpu, pinned to one core

| scenario | frames/s | avg frame ms | p95 ms | style+layout ms | a11y ms | paint+present ms | CPU (of one core) |
|---|---|---|---|---|---|---|---|
| Visual screen, animation running | 20.0 | 46.4 | 98.6 | 0.38 | 0.00 | 46.0 | 93 % |
| Visual screen, idle | 0 | – | – | – | – | – | 0 % |
| 10,000-row list, continuous wheel scrolling | 0 | – | – | – | – | – | 1 % |

## Binary size attribution (dx desktop-dev binary: symbols kept, dependencies at opt-level 2, no LTO; approximate)

symbols total: 54.4 MB (file size includes more: unwind tables, relocations, strings)

| group | MB | share |
|---|---|---|
| other or unattributed | 17.4 | 32 % |
| CSS engine (Stylo and its Servo crates) | 7.4 | 14 % |
| Windowing and input (winit, wayland, xkb) | 6.2 | 11 % |
| GPU renderer (wgpu, naga, vello GPU) | 5.2 | 10 % |
| Accessibility (AccessKit, zbus) | 3.7 | 7 % |
| Text (Parley, fontique, harfrust, skrifa, swash, ICU) | 3.5 | 6 % |
| Rust std and core | 2.8 | 5 % |
| Images, SVG (image, png, usvg, resvg...) | 2.6 | 5 % |
| Dioxus (core, html, signals, hooks) | 1.7 | 3 % |
| Blitz DOM, layout glue, paint, shell | 1.3 | 2 % |
| SQLite (bundled) and livedb | 0.8 | 2 % |
| CPU renderer (vello_cpu, softbuffer) | 0.8 | 1 % |
| Layout (Taffy) | 0.5 | 1 % |
| HTML parsing (html5ever, xml5ever) | 0.3 | 1 % |
| App (demo) | 0.2 | 0 % |

top 20 crates:
  ?                              9.20 MB
  style                          6.24 MB
  syn                            1.91 MB
  x11rb_protocol                 1.89 MB
  naga                           1.82 MB
  wgpu_core                      1.61 MB
  core                           1.21 MB
  read_fonts                     1.10 MB
  zvariant                       1.01 MB
  zbus                           0.97 MB
  blitz_dom                      0.88 MB
  dioxus_vdom                    0.88 MB
  pxfm                           0.85 MB
  image                          0.77 MB
  alloc                          0.75 MB
  wayland_backend                0.72 MB
  wayland_protocols              0.68 MB
  harfrust                       0.64 MB
  wgpu_hal                       0.61 MB
  wayland_client                 0.58 MB

## glibc malloc arenas (one idle instance, fullscreen 1920x1080, load average about 10)

17 threads per process, mostly the vello_cpu worker pool. glibc gives threads their own malloc
arenas; capping them with MALLOC_ARENA_MAX=1 shows how much resident memory is arena overhead.

| app | default: RSS / PSS / anonymous / peak (MB) | MALLOC_ARENA_MAX=1: RSS / PSS / anonymous / peak (MB) |
|---|---|---|
| minimal (one div) | 86 / 84 / 45 / 86 | 53 to 56 / 50 to 54 / 12 to 15 / 56 |
| demo, Visual screen | 96 / 93 / 50 / 97 | 67 / 64 / 21 / 67 |
| demo, Tasks screen | 98 / 95 / 51 / 98 | 64 / 61 / 17 / 64 |
| minimal on the GPU renderer (lavapipe) | 317 / 315 / – / – | not measured |
