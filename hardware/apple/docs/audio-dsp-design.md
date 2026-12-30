# Rouge Stage 1 Signal-Path Speaker Protection Engine (`T600`)

Design for the slimmed Stage 1 signal-path speaker protection engine in `os/services/audio-dsp` (`rouge-audio-dsp`, UID/GID `853`), incorporating the four-reading ruling (`S1`–`S3`, `P1`–`P5`, `F1`–`F10`, `G1`–`G3`) and the G2 ruling (`R1`–`R11`, `T1`–`T6`, `C1`–`C4`).

## 1. Raw Speaker Ownership, Bypass Prevention & Control Audit

Under the `macaudio` v2 `"Speaker Protection"` lease (`rouge-apple-7.4.0-rev2`, `066e2f26`), granting the lease opens the amplifiers' volume and holds their gain at the driver's own limit. All attenuation lives in `rouge-audio-dsp` in the audio signal path; the legacy timer-only `alsa_volume_lock` path has been removed (`S2`).

### 1.1 Hardware Front-End Separation (All `snd-soc-macaudio` Cards)

- `pcmC<H>D0p` / `pcmC<H>D0c` (**Primary**): 3.5 mm headphone jack and headset mic (`OWNER:="root", GROUP:="audio", MODE:="0660", TAG+="uaccess"`).
- `pcmC<H>D1p` (**Secondary**): dedicated raw speaker playback PCM (`OWNER:="root", GROUP:="rouge-audio-dsp", MODE:="0660", TAG-="uaccess"`).
- `pcmC<H>D2c` (**Speaker Sense**): dedicated amplifier IV-sense capture PCM (`OWNER:="root", GROUP:="rouge-audio-dsp", MODE:="0660", TAG-="uaccess"`).
- `controlC<H>`: `OWNER:="root", GROUP:="rouge-audio-dsp", MODE:="0660", TAG+="uaccess"`.

### 1.2 Three-Layer PCM & Route Isolation (`F9c`, `F10`)

1. **Driver-wide DAC + `uaccess` stripping (`72-audio-rouge-apple.rules`, `F9c`)**:
   - Ordered strictly between `70-uaccess.rules` and `73-seat-late.rules`, matching **all** `macaudio` cards via `SUBSYSTEMS=="platform", DRIVERS=="snd-soc-macaudio"` (never model-specific `ATTRS{id}`) so no Apple Silicon model grants raw speaker (`D1p`) or sense (`D2c`) access to the signed-in user.
   - `F10`: Verified with `getfacl` on a real machine across sign-in and session switch.
   - **J313-only speaker activation**: `72-audio-rouge-apple.rules` loads `snd-aloop` (`RUN{builtin}+="kmod load snd-aloop"`) ONLY on `KERNEL=="card*", ATTR{id}=="AppleJ313", SUBSYSTEMS=="platform", DRIVERS=="snd-soc-macaudio"`, and starts `rouge-audio-dsp.service` when `RougeSpkLoop` `controlC*` appears. Every other Apple Silicon model has no shipped profile, never loads `RougeSpkLoop`, never starts `rouge-audio-dsp.service`, and keeps raw speakers strictly isolated and muted.
2. **Route locking & control verification (`F9`, `F9b`, `R5`–`R7`)**:
   - Before any grant, `rouge-audio-dsp` verifies card/PCM identity (`CARD_INFO`, `SNDRV_PCM_IOCTL_INFO` including `subdevice == 0`, distinct `(st_dev, st_ino)`, and non-aliasing `numid`s), negotiates `SNDRV_PCM_IOCTL_HW_PARAMS` in a single pass verifying exact singleton `ACCESS`, `FORMAT`, and `SUBFORMAT` masks (`R5`, `T4`), selects `"Speaker Protection"` on `"Speaker Protection Interface"` first so that the driver starts from its lowest volume, matches every control by exact `(iface, device, subdevice, index, name)` (`R6`), verifies the volume and gain controls against the exact scales, ranges and startup values compiled in as `KnownModelBounds` (`src/profiles.rs`, `R7`), reads `"Speaker Protection Sleeps"`, sets `"Speaker Playback Mux"` to `"Secondary"`, locks all mandatory speaker controls (`ELEM_LOCK`), and verifies readback. On the first lease grant, `rouge-audio-dsp` also verifies that every speaker volume control moved to its operating value, and revokes and exits if one did not. Silent pre-flight verification is available via `rouge-audio-dsp --check`, which runs every startup check, reports all differences without stopping at the first, never grants a lease or plays audio, and unlocks all controls on exit.
3. **Kernel UID gate & driver lease teardown (`066e2f26`, `D405` / `T595`, `T1`)**:
   - `options snd_soc_macaudio speaker_protection_uid=853` restricts `"Speaker Protection"` and entering lease mode to `CAP_SYS_ADMIN` and UID `853`, and makes volume and amp-gain writes from userspace fail with `-EPERM`.
   - Per `macaudio.c` at rev2: writing `0`, unlocking the lease control, or closing `controlC<H>` ends the lease immediately via `__macaudio_spk_floor` / `macaudio_spk_unlock` — closing the start gate (`macaudio_spk_admitted`, checked at every PCM trigger), ramping amplifiers down, and stopping playback. A lease that runs out does the same from a hard kernel timer, and any late owner write is refused with `-ETIMEDOUT`. Because closing the file is itself the revoke, `rouge-audio-dsp` does not hold locks in a post-failed-revoke userspace sleep (`T1`).

### 1.3 Virtual Speaker Sink Boundary (`snd-aloop`, `P1`–`P5`, `C4`)

- `options snd-aloop enable=1 id=RougeSpkLoop pcm_substreams=1 timer_source=hrtimer` in `50-rouge-apple.conf` (with `CONFIG_SND_ALOOP=m` provided by freedesktop-sdk's `fdsdk-config.sh` and retained by `pruned-configs`).
- Loopback node permissions (`C4`): `RougeSpkLoop` keeps `controlC*` at `OWNER:="root", GROUP:="rouge-audio-dsp", MODE:="0660", TAG+="uaccess"` (matching `macaudio` `controlC*`) so `alsa-lib` can resolve `hw:RougeSpkLoop,0` and issue `SNDRV_CTL_IOCTL_PCM_PREFER_SUBDEVICE`, while `pcmC*D1c`, `pcmC*D0c`, and `pcmC*D1p` remain strictly `TAG-="uaccess"` (`EACCES` for seat users). At startup, `rouge-audio-dsp` takes `SNDRV_CTL_IOCTL_ELEM_LOCK` on both `"PCM Notify"` and `"PCM Rate Shift 100000"` **before** resetting them (`0` and `100000`), preventing seat users from tampering with loopback rate shift.
- PipeWire & WirePlumber audio routing (`C4`, `C5` Option 1, `T2766`): PipeWire's `alsa-udev` skips an entire ALSA card when any of its `pcmC<N>D*` nodes returns `EACCES`. To keep raw speaker (`AppleJ313` `D1p`/`D2c`) and loopback capture (`RougeSpkLoop` `D1c`/`D0c`/`D1p`) nodes strictly inaccessible to seat users without patching PipeWire:
  - `/usr/share/wireplumber/wireplumber.conf.d/50-rouge-apple.conf` loads two independent optional `wants` components under a virtual loader (so a fault in either script never breaks the other or affects USB, Bluetooth, and HDMI audio):
    - `/usr/share/rouge/variants/apple/wireplumber/macaudio-acp.lua` skips any card already managed by `monitor.alsa`, probes unmanaged ALSA indices with `api.alsa.use-ucm = false`, and attaches a single UCM-backed `api.alsa.acp.device` (`alsa_card.rouge_apple_<card_id>`) for `snd_soc_macaudio` with a 3 s rescan timer for late arrival or resume.
    - `/usr/share/rouge/variants/apple/wireplumber/speakers-loopback.lua` tracks `support.logind` seat activation, `/dev/snd` `file-monitor-api` ACL/device updates, and a bounded retry timer to dynamically attach `rouge_apple_speakers` (`"Built-in Speakers"`, `api.alsa.pcm.sink`, `hw:<idx>,0` on the card whose ALSA ID is `"RougeSpkLoop"`, `S32LE`, `48000 Hz`, stereo `[ FL FR ]`, `latency.internal.rate = 1536`, `priority.session = 1009`, `priority.driver = 1009`) once `seat0` grants `uaccess`, detaching cleanly when the seat goes inactive so the single `snd-aloop` substream is released for seat switches and re-attaching when the seat returns to active.
  - `/usr/share/alsa/ucm2/Apple/AppleJ313/` (plus `conf.d/macaudio/` symlinks) ships a jack-only UCM2 profile (`Headphones` + `Headset` on Primary `D0p`/`D0c`, bound to `"Headphone Jack"` and `"Headset Mic Jack"`, with no `Speakers` route on `D1p`): while unplugged, `Headphones`/`Headset` report unavailable and `"Built-in Speakers"` stays default; plugging headphones or a headset switches automatically and saves volume/route across restarts.
- At startup (`P4`, `T5`), `rouge-audio-dsp` opens `pcmC<L>D1c`, negotiates `48000 Hz, S32_LE, 2ch, period=256`, and executes `SNDRV_PCM_IOCTL_PREPARE` so `aloop.c` sets `cable->valid` and hard-constrains PipeWire's `pcmC<L>D0p` before PipeWire ever opens it; the main loop issues `PREPARE` + `START` when the source becomes active (`P1`).
- Clock drift trim (`P2`, `P3`): reads queued hardware delay right before steady-state writes (aiming at the `1024`-frame = `21.33 ms` midpoint of the `2048`-frame ring with a `±128`-frame deadband) and writes `"PCM Rate Shift 100000"` using `aloop.c`'s true `10 ppm/unit` inverse-pitch scale (`99980` = `+200 ppm` faster, `100020` = `-200 ppm` slower). The cached shift updates only when the write succeeds (`R8`).
- Control-event wakeups on `controlC<L>` (`P5`, `R4`, `R11`): `read_loopback_period` waits with a `20 ms` bounded deadline (shorter than the `21–27 ms` hardware reserve); benign control events drain and resume waiting for the remaining deadline; `"PCM Slave Active" == 0` returns `Inactive`; `POLLERR | POLLHUP | POLLNVAL` or out-of-range transfer frame counts return an I/O error.

## 2. Stage 1 Protection Model (`S1`, `S3`, `R7`)

Stage 1 is intentionally minimal and easy to audit:

- **One limit (`S1`)**: 2nd-order Butterworth `20 Hz` DC-blocking high-pass filter (with non-finite scrub) followed by fixed per-sample scaling to `ceiling_cdb`, truncation toward zero, hard `[-max_sample, +max_sample]` clamp, and explicit post-block verification of every sample before issuing an unforgeable single-use `ProcessedBlock` (`T3`).
- **Deferred to Stage 2**: sliding-window burst energy tracking, coil/magnet thermal models, unequal peak vs continuous ceilings, EQ chains, and IV-sense closed-loop attenuation are removed from Stage 1 and will return only in Stage 2 with their own review.
- **Compiled-in per-model bounds (`S3`, `R7`)**: the binary embeds `KnownModelBounds` (`src/profiles.rs`). For `j313`, the compiled-in bounds require exact `compatible = "apple,j313"`, `ceiling_cdb <= -3000` (`-30.00 dB` for the first staged soak), exact PCM geometry (`48000 Hz, 2ch, 256 period, 2048 buffer`), exact lease timings (`100 ms` / `30 ms`), the exact scale, range and values of every volume and gain control, and the complete non-optional control list. Any profile deviating from compiled bounds is refused at load.

## 3. Lease Ordering, Freshness & Failure Handling (`F1`–`F9`, `R1`–`R11`)

One single non-blocking audio loop (`TasksMax=2`, all `/dev/snd/*` opened `O_NONBLOCK | O_NOFOLLOW | O_CLOEXEC`, `F8`) owns capture, limiting, hardware playback, and lease renewal:

1. **Single capture timestamp (`R1`)**: `t_capture = now_boottime_ns()` is sampled immediately when `read_loopback_period` returns `Ok(())`. Every freshness check for that block uses `t_capture` (rejecting both `now - t_capture > 25 ms` and backward clock anomalies fail-closed):
   - before acquiring a new grant (and again right before the grant ioctl),
   - before each zero prefill write,
   - before writing the processed block to `pcmC<H>D1p`,
   - before renewing a lease, with `now` read **after** both `"Speaker Protection Sleeps"` and `SNDRV_PCM_IOCTL_STATUS` (`RUNNING`, `delay > 0`).
   - If any check fails, the engine releases immediately if held, drops and restarts loopback capture, and plays nothing of the stale block.
   - **What stays open by nature (`R1`)**: a process stop (`SIGSTOP`) landing between the final userspace freshness check and the kernel lease ioctl cannot be eliminated from userspace alone; it costs at most one `100 ms` lease with the hardware ring already empty and silent (`silence_threshold = 0, silence_size = boundary`).
2. **Grant order & midpoint reserve (`F3`, `P2`)**: verify route & sleep count -> `SNDRV_PCM_IOCTL_PREPARE` on `pcmC<H>D1p` **before** writing `100` to `"Speaker Protection"` -> write `4` periods (`1024` frames) of digital zeros -> write block #1 (`256` frames). Because `sw_params.start_threshold = 1280` (`5` periods), hardware DMA starts atomically with `1280` frames queued on the `2048`-frame ring (`stop_threshold = 2048`, `silence_threshold = 0`, `silence_size = boundary`), leaving an exact `1024`-frame (`21.33 ms`) midpoint reserve before block #2.
3. **Safe-first, zero-replay teardown & capture flush (`F1`, `F2`, `F4`, `F6`, `F7`, `R2`, `R3`, `R8`, `R10`)**:
   - Never re-write stale `out_buf` on release (`macaudio` ramps hardware gain down smoothly on `write 0`).
   - Never call `SNDRV_PCM_IOCTL_RESUME` on `-ESTRPIPE`.
   - Always revoke (`write 0`) and `SNDRV_PCM_IOCTL_DROP` **before** any `eprintln!` or recovery.
   - Every non-silence release also drops loopback capture (`R2`) so buffered pre-stall frames are discarded before the next read.
   - Any read timeout (`20 ms`, `R11`) releases immediately (`F4`) and counts toward the `5`-stall limit while the source stays active (`R3`); stall counts clear on inactive source, sustained healthy writes, or sustained healthy silent reads, and system sleep does not count (`R3`).
   - Repeated `-EBUSY` route refusals log once and sleep `1 s` stop-responsively (`R8`).
   - Clean `SIGTERM`/`SIGINT` interrupting any ioctl exits `0` once teardown succeeds (`R10`).

## 4. Gates Before Bare Metal (`G1`–`G3`)

1. **`G1` — Dual-`snd-aloop` VM gate (`os/services/audio-dsp/tests/g1_dual_loopback.py`)**: real binary + real kernel with a second `snd-aloop` card (`AppleJ313`) and `SNDRV_CTL_IOCTL_ELEM_ADD` mock controls matching exact `tas2770`/`macaudio` TLV and ranges, feeding uniquely numbered 0 dBFS stereo blocks and recording every sample emitted to `D0c`:
   - Sound arrives in `< 1.0 s`,
   - 10 minutes continuous playback with `0` underruns,
   - Every recorded sample `<= -30.00 dB`,
   - 200 random-moment `SIGSTOP` pauses of `26–120 ms` verifying zero blocks captured before a stall are played after it (`C2`),
   - Zero stale audio after `SIGSTOP` (100 ms & 5 s), `SIGKILL`, `SIGTERM` mid-loud-block, changed route, and stopped source.
2. **`G2` — Both outside security readings** repeated on the slimmed Stage 1 service.
3. **`G3` — Bare-metal J313 soak (`-30.00 dB`, passed 2026-12-24)**:
   - Verified on bare-metal M1 (`j313`, `20e1ac25e9d1`, ceiling `-30.00 dB`): silent `--check` (`0` differences), soft 440 Hz tone, 20 s stereo pink-noise soak (`0` underruns/stalls/errors, clean release), `SIGTERM` mid-playback (`released by the owner`, exit `0`), and `SIGKILL` mid-playback (`owner gone`, immediate kernel mute).
   - **Ceiling stays at `-30.00 dB`**: raising the ceiling requires a new owner question with the measured Stage 1 figures.
   - **3.5 mm headphones / headset jack status (not tried by owner's choice)**:
     - The headphones and headset jack were **not** tested on the laptop with this routing, by the owner's choice (`T600` option 2, 2026-12-24). Do not test headphones on the laptop before the owner says so.
     - From the shipped configuration files, the 3.5 mm jack path remains the standard hardware Primary PCM and jack controls used in today's image:
       - `os/files/variants/apple/udev/72-audio-rouge-apple.rules` preserves `GROUP:="audio", MODE:="0660", TAG+="uaccess"` on `pcmC*D0[pc]` (Primary) and `TAG+="uaccess"` on `controlC*` for the seat user.
       - `os/files/variants/apple/ucm2/Apple/AppleJ313/HiFi.conf` binds `Headphones` directly to `PlaybackPCM "hw:${CardId},0"`, `PlaybackMixerElem "Jack Mixer"`, `JackControl "Headphone Jack"`, and `Headphone Playback Mux = Primary`, and `Headset` to `CapturePCM "hw:${CardId},0"`, `CaptureMixerElem "Jack ADC"`, and `JackControl "Headset Mic Jack"`, completely separate from the `RougeSpkLoop` speaker sink.
       - `os/files/variants/apple/wireplumber-scripts/macaudio-acp.lua` attaches the `api.alsa.acp.device` for `snd_soc_macaudio` so WirePlumber exposes that UCM2 `Headphones`/`Headset` jack device when `monitor.alsa` skips the card due to the protected `D1p`/`D2c` speaker nodes.
