# Apple Silicon Linux User Pain Points & Product Ideas

Distilled from the 635-comment Hacker News discussion on Linux on Apple Silicon M1–M6 ([HN item 51006486](https://news.ycombinator.com/item?id=51006486), 2026-12-22), focusing strictly on technical pain points, pull factors, and concrete product ideas to evaluate as we work down the feature list.

Nothing here is committed to scope until promoted to a task or decision. Items that overlap with [T607](../../../tasks/T607-review-of-omarchy-what-people-love-and.md) (the broader distribution review) are cross-referenced below.

---

## 1. User Pain Points & Validation of Existing Architecture

| Pain Point | What Users Reported | Status in Rouge |
| --- | --- | --- |
| **Security & auditability of non-mainline kernels** | Skepticism of fast-moving, AI-assisted kernel/driver forks without a transparent audit trail. | Directly addressed by our mandatory security/backdoor audit and in-repo commit-by-commit trace ([kernel-audit/](kernel-audit/README.md)), signed modules, and kernel lockdown. |
| **Unrestricted AI access to the OS** | Strong pushback against giving agents broad host filesystem/OS keys ("an OS you can't do anything critical under is just a toy"). Users expect opt-in, permissioned, sandboxed agent boundaries. | Directly aligns with Rouge's immutable signed base, per-user encryption, and permissioned agent runtime ([specs/05-agent-runtime.md](../../../specs/05-agent-runtime.md)). |
| **Mutable OS fragility under agentic workflows** | Frustration with mutable rolling bases where agent or user edits leave `/etc`, symlinks, and package upgrades in an unknown state. | Directly aligns with our immutable `bootc` image, atomic updates, and whole-system rollback ([specs/07-from-source-base.md](../../../specs/07-from-source-base.md)). |
| **Overpromising hardware support** | Immediate pushback when projects claim "everything works" or display untested hardware features as supported; users lack bandwidth to debug half-supported machines. | Directly addressed by [hardware/apple/hil/SUPPORT.md](../hil/SUPPORT.md), which keeps `UNTESTED`, `PARTIAL`, and `FAIL` strictly separate from real-hardware `PASS` receipts ([T615](../../../tasks/T615-rouge-apple-silicon-hardware-validation.md)). |
| **256 GB SSD dual-boot tax & install clarity** | Small-SSD MacBook Air users resent losing ~40 GB to a retained macOS partition and want clear answers on full-disk encryption, verified boot, USB-less installs, and clean stock revert. | Tracked in [T474](../../../tasks/T474-apple-silicon-rouge-only-install-and.md) (Rouge-only install + firmware updates over time) and our SEP-backed encryption / verified boot work. |
| **Trackpad feel & `Cmd` vs `Ctrl` friction** | Users report cursor judder, mismatched acceleration curves, and shortcut muscle-memory breaks on Linux-on-Mac. | Active desktop/input work (`T478`, `T479`, Mac shortcut mode). See candidate idea #2 below on hardware palm rejection. |

---

## 2. Pull Factors (Why Users Switch to Linux on Apple Silicon)

Keep these front of mind when prioritizing benchmarks and polish:

1. **Native Linux containers without VM/bind-mount tax**: Docker/Podman/Colima file-mount slowness on macOS is a recurring reason developers want native Linux on Mac hardware.
2. **Local LLM inference on unified memory**: High memory bandwidth + 64–128 GB unified RAM is a major draw *if* Vulkan/ANE inference matches Metal speeds with predictable OS memory headroom ([T599](../../../tasks/T599-package-aurora-silicon-mesa-for-the.md), [T605](../../../tasks/T605-apple-neural-engine-vane-aurora-lily-and.md)).
3. **Non-Retina 4K external monitor scaling**: Users strongly dislike macOS's non-Retina 4K font rendering and forced 2x scaling; crisp fractional scaling + subpixel/sharp text on external 4K displays is a genuine competitive advantage for Rouge.
4. **Hardware longevity & quiet home/build servers**: Extending M1/M2 machines past Apple's support window and running Thunderbolt-attached storage/services natively.
5. **Gaming via FEX + Proton**: Strong interest in 4K-page x86 translation on Apple Silicon ([T604](../../../tasks/T604-apple-silicon-user4k-feat-lrcpc-fex.md)).

---

## 3. Candidate Ideas to Consider

### 1. Standby → Auto-Hibernate (`suspend-then-hibernate`)
- **Problem**: Users expect MacBook-grade multi-week standby ("leave it unplugged for weeks and still have 60% battery"). Deep sleep (`S2R`) handles hours/days, but multi-week standby needs automatic transition to hibernate after a configurable idle window.
- **Idea**: Pair Apple Silicon `deep` sleep (`T597`) with encrypted swap/hibernation and `systemd`'s `suspend-then-hibernate`, plus honest sleep-drain reporting in Settings.
- **Areas**: `mac`, `os`, `kit` (cross-references [T607](../../../tasks/T607-review-of-omarchy-what-people-love-and.md) item 4, [specs/22-sleep-and-power.md](../../../specs/22-sleep-and-power.md)).

### 2. Pass Through Hardware Trackpad Palm-vs-Finger Classification
- **Problem**: Software-only palm rejection on Linux laptops often feels worse than macOS.
- **Idea**: Verify our Apple Silicon touchpad input path preserves the trackpad controller's built-in hardware palm-vs-finger classification verbatim into `libinput`/compositor rather than discarding it or re-guessing in software.
- **Areas**: `mac`, `kit` (`T478`, `T479`).

### 3. Click-a-Crash → Open Your Agent With Crash Context
- **Problem**: When an app or service crashes, normal crash dialogs are dead ends for most users.
- **Idea**: On a crash notification, offer an opt-in action to open the user's configured agent with the sanitized crash summary/backtrace preloaded to explain or diagnose it — strictly gated by Rouge's permission model so no private files are exposed without consent.
- **Areas**: `kit`, `os`, `apps` (cross-references [T607](../../../tasks/T607-review-of-omarchy-what-people-love-and.md) item 7).

### 4. AirDrop & Apple Continuity Integration (`AWDL` + `Anchor`)
- **Problem**: Multiple Apple Silicon users specifically ask whether AirDrop works natively (where VMs fail), alongside Handoff / Universal Clipboard.
- **Idea**: Keep `AWDL` kernel support tracked across M1–M6 (`T597`) and evaluate open Continuity/AirDrop userspace protocols (such as `Anchor` for reference, keeping MIT/license and permission boundaries clean) for the host-owned nearby sharing controls sketched in [specs/18-settings.md](../../../specs/18-settings.md).
- **Areas**: `mac`, `os`, `kit`, `apps`.

### 5. Published Per-Mac Energy & Battery Benchmarks
- **Problem**: Battery life is the #1 concern blocking MacBook users from trying Linux; vague claims ("battery is great") are met with skepticism.
- **Idea**: Extend `hardware/apple/hil/` (`T615`) to record reproducible idle, display-on, video-playback, and overnight deep-sleep watt/drain receipts per Mac board and publish them alongside [SUPPORT.md](../hil/SUPPORT.md).
- **Areas**: `mac`.

### 6. Unified-Memory GPU / Local-LLM VRAM Headroom Control
- **Problem**: Users running large local LLMs on 32–128 GB Apple Silicon Macs want maximum model capacity without starving the desktop or triggering OOM kills.
- **Idea**: Investigate how `drm/aurora` / Mesa reserve system RAM on unified-memory Macs (`T599`, `T605`) and consider exposing a clear, safe memory headroom setting (with safe floor for the compositor and desktop) for local inference workloads.
- **Areas**: `mac`, `os`, `apps`.

### 7. Low-Friction "Try Rouge" VM Preview & Clear Install FAQ
- **Problem**: Users hesitate to repartition their primary Mac without first feeling the desktop and knowing exact answers on disk encryption, dual-boot vs wipe, USB requirements, and clean revert to macOS.
- **Idea**: Offer a one-step VM preview image (for macOS virtualization / QEMU) alongside a crisp, honest Apple Silicon install FAQ covering encryption, disk footprint, and stock revert.
- **Areas**: `os`, `mac` (cross-references [T607](../../../tasks/T607-review-of-omarchy-what-people-love-and.md) item 11, [T474](../../../tasks/T474-apple-silicon-rouge-only-install-and.md)).

### 8. Keyboard-Driven Multi-Monitor & Virtual-Desktop Window Management
- **Problem**: A top reason power users leave macOS is its weak keyboard-driven window management across multiple monitors and virtual desktops (moving a window directly to another monitor or workspace without third-party tools like Rectangle/yabai).
- **Idea**: Ensure Rouge's compositor and keyboard shortcuts handle multi-monitor and workspace window movement cleanly out of the box (without forcing tiling by default).
- **Areas**: `kit` (cross-references [T607](../../../tasks/T607-review-of-omarchy-what-people-love-and.md) item 10).
