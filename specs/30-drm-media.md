# 30. DRM and protected media: what each service gives, and what we can reach

**Status: desk research, 2026-12-15. Nothing here was built or decided.** It answers the research part of [Q143](open-questions.md) for [D145](../decisions/D145-drm-media-playback.md), and touches Q84 (the browser's embedding of Chromium). It also answers the owner's question: "So we need our own agreement? We can't piggyback on the hardware underneath?"

Research date: 2026-12-15. Every fact carries a link and, where the source has one, a date. Each claim carries one of these marks:

- **(primary)**: read on the vendor's or service's own page, in source code, or in a file we inspected ourselves.
- **(report)**: reputable reporting or a project's own blog, not the vendor.
- **(user report)**: forums, bug trackers or user blogs.
- **(inferred)**: our own reasoning from the facts cited.
- **unverified**: we looked and could not confirm.

Where we read a file ourselves: we downloaded Google's arm64 Chrome package from Google's own Linux repository (version 159.0.8154.58, the one Flathub's Chrome package pins on 2026-12-15) and read the Widevine module's manifest and licence inside it.

## Terms used

- **DRM (digital rights management)**: here, the encryption of a video stream and the rules that decide which device may get the key.
- **EME (Encrypted Media Extensions)**: the web standard through which a page asks the browser to play encrypted video. The page talks to a **CDM**.
- **CDM (content decryption module)**: the closed component that gets licences and decrypts. Google's is **Widevine**, Microsoft's **PlayReady**, Apple's **FairPlay**.
- **Licence server**: the service's server that hands out content keys after checking what kind of client asks.
- **Widevine levels**: **L3**, everything in software; **L2**, keys in hardware but video decoded outside it; **L1**, keys, decryption and decoding inside protected hardware. In the licence policy these appear as robustness values, from `SW_SECURE_CRYPTO` (L3) to `HW_SECURE_ALL` (L1).
- **PlayReady levels**: **SL2000**, "software DRM"; **SL3000**, "hardware DRM" inside the processor's trusted environment.
- **TEE (trusted execution environment)**: a separate, protected execution area of the chip (Arm TrustZone, Intel's Converged Security Engine, AMD's Secure Processor). Code that runs there is a **trusted application (TA)**.
- **OEMCrypto**: Widevine's interface to the device's protected hardware. For L1 it is implemented by the chip or device maker inside the TEE; for L3 Google supplies a software one.
- **Keybox, Provisioning 4.0**: the per-device secret that is the root of a Widevine device's identity. The keybox is installed in the factory; Provisioning 4.0 derives a device certificate from a chain rooted in the boot ("boot certificate chain").
- **VMP (Verified Media Path)**: Widevine's check that the browser around the CDM is a signed, approved build. It exists on Windows and macOS, not on Linux.
- **HDCP**: the encryption of the link between computer and display. Services ask for version 2.2 for 4K.
- **Secure video path**: decrypted video that stays in protected memory from decryption, through the decoder, to the display, so that no software on the machine can read it.
- **3PL (Widevine Third Party Labs)**: companies Google authorises to integrate and test Widevine for device makers and submit results to Google.
- **CE CDM**: Widevine's CDM for consumer devices (set-top boxes, TVs, Chromebooks' system service), as opposed to the desktop browser CDM.

## 1. Summary

**The owner's two questions, answered.**

1. **Yes, our own browser needs our own agreement with Google.** The Widevine module states it may not be used or distributed "without a separate license agreement with Google" (primary, the module's own `LICENSE` file). Google charges no fee (primary, Widevine overview page). On Linux, a Chromium build can technically download Google's module and play, because Linux has no browser verification (VMP); the licence does not allow it. Our browser is also planned for Windows and macOS, where services check VMP and an unsigned browser is refused. Users who install Chrome or Firefox are covered by Google's and Mozilla's own agreements, and that costs us nothing.
2. **No, we cannot piggyback on the hardware for full quality.** The chips in ordinary PCs have the parts: Intel's security engine and protected graphics path, AMD's Secure Processor, Arm TrustZone; and Linux has the kernel drivers, upstream, written for ChromeOS. What retail PCs lack, for any Linux system: a Widevine trusted application in the chip's TEE, supplied by the chip maker; a per-device key installed at the factory; Google's device licence for the CE CDM; certification of each model; and then each service's acceptance. ChromeOS gets these because Google, the chip makers and the laptop makers do them together, per model, at the factory. On Windows the hardware level works on retail PCs only because Microsoft ships PlayReady in Windows and the graphics vendors implement its protected part in their Windows drivers. Chrome itself now uses that Windows component for 4K, not Widevine (section 4.3).

**What a user on Linux gets today, in Chrome or Firefox** (detail in section 2):

| Service | Linux browser today | Best desktop browser elsewhere | Why Linux is limited |
|---|---|---|---|
| Netflix | up to 1080p, no HDR (Netflix's page, 2026-12-15; earlier versions said 720p) | 4K and HDR: Edge and Chrome on Windows 11, Safari on macOS; 4K in Chrome on a Chromebook Plus | Widevine L3 only |
| Prime Video | standard definition | "up to HD" on Windows and macOS | Amazon's policy by OS: ChromeOS is SD too |
| Disney+ | not listed; 720p if it plays | 720p in every browser on every OS | Disney's policy for all browsers |
| YouTube purchases | SD | SD in every browser except Safari (HD) | Google's policy for all browsers |
| HBO Max, Peacock, Paramount+, Crunchyroll | not listed as supported | HD in browsers, numbers not published | listing and policy |

**The gap with Windows and macOS is narrower than it looks** for most services: Disney+, YouTube's paid films and Prime Video's HD are limited by the service's own policy, not by Widevine's level. **Netflix 4K and HDR** is the clear exception, and it needs the hardware level.

**Ranked paths** (section 10): (a) users run Chrome or Firefox from Flathub: works today on x86_64 and, with Chrome, on aarch64; (b) our browser with software-level Widevine under our own agreement: same ceiling, months of lead time; (c) hardware Widevine on certified models with a device maker and chip makers: the only route to Netflix 4K and HDR in a browser on Linux, years and contracts away, no precedent outside ChromeOS and TVs; (d) PlayReady SL3000 on Linux: exists only in TVs and set-top boxes; (e) nothing else found that skips the contracts.

## 2. What each service gives, per browser and OS

### 2.1 Netflix

Source: Netflix's "supported browsers and system requirements" page, read 2026-12-15, no date on the page ([help.netflix.com/en/node/23742](https://help.netflix.com/en/node/23742)) (primary).

| OS | Browser (minimum version) | Netflix's stated maximum |
|---|---|---|
| Linux | Chrome 117, Firefox 129, Edge 118, Opera 92 | Full HD (1080p) for all four. "Netflix can't guarantee it will work on Linux", and support does not troubleshoot Linux |
| Windows 10 or 11 | Edge 118, Chrome 117 | Ultra HD (2160p), with Netflix's 4K requirements met |
| Windows | Firefox 129, Opera 92 | 1080p |
| macOS 10.15.5+ | Safari 14 | 2160p (macOS 11 or later) |
| macOS | Chrome, Firefox, Opera | 1080p; Edge 720p |
| ChromeOS 76+ | Chrome 117 | 4K, with 4K requirements met |

**Sources disagree on Linux.** Reporting quoting this same page in 2025 and 2026 gave 720p for Chrome, Firefox and Edge on Linux and 1080p for Opera only (search summaries, around September 2026, unverified by fetch); XDA wrote on 2026-06-04 that Netflix delivers "SDR at 720p or lower" to Linux users ([XDA](https://www.xda-developers.com/linux-finally-working-hdr-but-still-cant-use-it-most-streaming-services/)) (report). The page as read today says 1080p. Whether a Linux browser actually receives 1080p today was not tested: **unverified**. In 2023, on Linux with Widevine L3, Netflix gave 720p by default and 1080p only when the client asked for it through an extension ([Buchanan, 2023-03-09](https://www.da.vidbuchanan.co.uk/blog/netflix-on-asahi.html)) (user report).

**4K on Windows** requires Windows 11, Chrome or Edge or the Netflix app, an Nvidia GeForce 1050 or newer, AMD Radeon RX 400 or newer, or Intel 7th-generation Core or newer, the HEVC codec, and a 4K 60 Hz display on an HDCP 2.2 connection, with every active display meeting this. **HDR** requires Windows 11, a browser that supports HDR (Edge is listed; Chrome is not) or the app, and an HDR display ([help.netflix.com/en/node/55763](https://help.netflix.com/en/node/55763)) (primary).

**4K on a Chromebook** requires a **Chromebook Plus** laptop, Chrome, a 4K 60 Hz screen or an HDCP 2.2 external display. The Netflix Android app on a Chromebook is limited to 720p ([help.netflix.com/en/node/296](https://help.netflix.com/en/node/296)) (primary). The app is limited because Android runs in a virtual machine on ChromeOS that is not seen as an L1 device ([Chrome Unboxed, 2026-08-17](https://chromeunboxed.com/why-streaming-on-chromebooks-has-always-felt-broken-and-how-googlebook-will-fix-it/)) (report).

**4K in Chrome on Windows is recent.** Reported on 2026-08-05 ([Chrome Unboxed](https://chromeunboxed.com/netflix-finally-unlocks-4k-streaming-in-chrome-on-windows-11/)) (report). It goes through Windows' PlayReady, not Widevine (section 4.3).

**DRM used.** Netflix's pages do not name the system. From the browsers' own code and Google's page: Widevine in Chrome, Firefox and Opera on Linux, macOS and ChromeOS; PlayReady SL3000 for Chrome's and Edge's hardware path on Windows (section 4.3); FairPlay in Safari, which Google's Widevine page lists as not supported ([Widevine overview](https://developers.google.com/widevine/drm/overview)) (primary for the browsers, inferred for what Netflix's servers select).

**Netflix also checks the browser.** On aarch64 Linux in 2023, Netflix refused to play until the browser announced itself as ChromeOS ([Buchanan](https://www.da.vidbuchanan.co.uk/blog/netflix-on-asahi.html)) (user report). A new browser can be refused for its name, independent of DRM (inferred).

### 2.2 The other services

Read 2026-12-15. None of these pages names the DRM system; Widevine is what Chrome, Firefox, Brave, Vivaldi and Opera carry on Linux, so on Linux it is Widevine whenever playback works (inferred).

| Service | Linux | Windows and macOS browsers | ChromeOS | Source |
|---|---|---|---|---|
| **YouTube** paid films and shows, Primetime Channels | Supported ("Ubuntu 10+", a stale list). SD | "Playback in HD is unavailable for streaming on a browser, except for Safari for HD streaming only." | SD | [support.google.com/youtube/answer/78358](https://support.google.com/youtube/answer/78358?hl=en) (primary) |
| **YouTube TV** | Latest Chrome or Firefox; may drop to 480p on external monitors "on Mac and Linux" because of how those platforms handle copy protection | Chrome, Firefox, Safari; no resolution stated | not stated | [7129767](https://support.google.com/youtubetv/answer/7129767?hl=en), [7129766](https://support.google.com/youtubetv/answer/7129766?hl=en) (primary) |
| **Prime Video** | Supported. "If you're running an operating system other than Windows or macOS, playback is restricted to standard definition." | "up to HD"; nothing on UHD or HDR | SD (same rule) | [primevideo.com help GUX9FYHU5D8LC9EJ](https://www.primevideo.com/help?nodeId=GUX9FYHU5D8LC9EJ) (primary) |
| **Disney+** | Not listed | "4K streaming is not available on computer browsers, which are limited to 720p." | Chrome, 720p | [browser requirements](https://help.disneyplus.com/en-GB/article/disneyplus-computer-browser-requirements), [video quality](https://help.disneyplus.com/article/disneyplus-en-kr-video-quality) (primary) |
| **HBO Max** | Not listed; "may be able to stream… not officially supported" (spokesperson, undated) | Chrome, Firefox, Edge, Safari; 4K, HDR10 and Dolby Vision only on TVs, boxes and consoles | Listed | [help.hbomax.com/devices](https://help.hbomax.com/devices) (primary); spokesperson quote via addictivetips (report) |
| **Apple TV** (tv.apple.com) | Not stated for Linux; Apple names Chrome and Firefox on ChromeOS and Android | Safari; Chrome and Firefox | Chrome, Firefox | [support.apple.com/guide/tvplus/apdc0cb7ad64/web](https://support.apple.com/guide/tvplus/apdc0cb7ad64/web) (primary, read in search results only); resolution 720p to 1080p, no 4K, in user reports (user report) |
| **Apple Music** web player | Works in Chrome and Firefox (press, 2019 to 2020); without Widevine, 30-second previews only | Works | Works | user reports |
| **Spotify** web player | Not mentioned; its fix for errors is "enable the Widevine plugin" | Chrome, Firefox, Edge, Opera, Safari | | [support.spotify.com web-player-help](https://support.spotify.com/us/article/web-player-help/) (primary) |
| **Hulu**, **Paramount+** | Not confirmed; Linux absent from third-party copies of their lists | Not confirmed | | **unverified** (help sites could not be fetched) |
| **Peacock** | Not listed; Windows and Mac only (Xfinity staff, December 2024) | Chrome, Firefox, Edge; Safari | Not listed | [peacocktv.com help](https://www.peacocktv.com/help/article/what-devices-and-platforms-are-supported-by-peacock) (primary) |
| **DAZN** | "does not officially support Linux"; Chrome, Firefox, 720p | 1080p (some regional pages cap Mac Chrome and Firefox at 720p) | 1080p | [dazn.com help 16271409386269](https://www.dazn.com/en-DE/help/articles/16271409386269) (primary) |
| **Crunchyroll** | Not listed | Chrome, Firefox, Edge, Safari | | help page seen in search results only (**unverified** by fetch) |
| **BBC iPlayer** | Played in Chrome on a Raspberry Pi 5 under arm64 Linux in a July 2026 test | | | [Open Source For You, 2026-07-27](https://www.opensourceforu.com/2026/07/google-ends-widevine-workarounds-on-arm64-linux/) (report) |

What this table shows:

- **No service promises HDR or 4K in any browser except Netflix** (Windows, macOS Safari, Chromebook Plus). On the services' own pages, Linux loses mainly Netflix's 4K and HDR, and Prime Video's HD.
- **Several limits are policy, not DRM.** Amazon limits by OS and treats ChromeOS, which has L1, like Linux. Disney+ caps every browser at 720p. YouTube's paid content is SD in every browser but Safari. No DRM work of ours changes these; a conversation with the service might (inferred).
- **Being listed matters.** Disney+, HBO Max, Peacock and Crunchyroll do not list Linux. Playback may still work, but support is not promised and a service may refuse an unknown browser or OS by name (inferred from section 2.1).

## 3. Widevine's levels and what each requires

### 3.1 The levels

| Level | Where keys and decryption live | Where video is decoded | Who implements OEMCrypto | Typical use |
|---|---|---|---|---|
| L1 | TEE | inside protected hardware; frames never visible to the OS | chip or device maker | Android phones and TVs, Chromebooks' system CDM, TVs |
| L2 | TEE | outside the TEE | chip or device maker | rare |
| L3 | software, obfuscated | in the browser or by the CDM, in ordinary memory | Google | every desktop browser on Linux, and Widevine in Chrome on Windows and macOS |

Sources: Google's Chrome team: "Widevine Security Level 1 where all content processing, cryptography, and control is performed within the Trusted Execution Environment (TEE)" ([Chrome 62 media updates](https://developers.google.com/web/updates/2017/09/chrome-62-media-updates)) (primary). Licence policy names: `SW_SECURE_CRYPTO`, `SW_SECURE_DECODE`, `HW_SECURE_CRYPTO`, `HW_SECURE_DECODE`, `HW_SECURE_ALL` ([Axinom key usage policies](https://docs.axinom.com/services/drm/license-service/entitlement-message/content-key-usage-policies)) (report: a DRM vendor's documentation of Widevine's policy fields). Google's detailed Widevine documentation is available only to licensees; we did not read it.

### 3.2 What "hardware-backed" means concretely

An L1 device has all of these (sources inline):

1. **A trusted application in the TEE that implements OEMCrypto.** ChromeOS's own Arm code shows the shape: OP-TEE trusted applications alongside a closed Widevine one (`hwdrm-videoproc-ta` in ChromiumOS `platform2`, "This package will produce an OP-TEE trusted application", used to parse decrypted video headers for the decoder) ([platform2](https://chromium.googlesource.com/chromiumos/platform2/+/refs/heads/main/hwdrm-videoproc-ta/)) (primary).
2. **A device identity installed in the factory.** ChromeOS's factory test reads "the Widevine keybox from the factory device data", encrypts it with a transport key derived from the chip's serial number and model, passes it to "OEMCrypto TA to get an encrypted keybox", and writes it to the device's read-only firmware data area under `widevine_keybox` ([provision_drm_key.py](https://chromium.googlesource.com/chromiumos/platform/factory/+/HEAD/py/test/pytests/provision_drm_key.py)) (primary). Keyboxes are requested per device serial from a key provisioning service (same file, a helper's docstring) (primary). Newer devices use Provisioning 3.0 or 4.0 ("BCC", boot certificate chain) instead of a keybox ([Irdeto, Widevine 3PL services](https://irdeto.com/video-entertainment/drm-solution-content-protection/widevine-3pl-services)) (report).
3. **A secure video path.** On Intel, the Converged Security Engine provides the TEE and works with the Protected Xe Path in the graphics to decrypt and decode at 4K and HDR ([Intel, updated 2022-02-15](https://www.intel.com/content/www/us/en/developer/articles/news/bring-premium-protected-content-to-chrome-os.html)) (primary). On AMD, the kernel's Trusted Memory Zone support (Linux 5.6) (report, search summary).
4. **Output protection.** HDCP on the display link, enforced by the display driver; a licence can require HDCP 1.0 to 2.3 or "no digital output" ([Axinom](https://docs.axinom.com/services/drm/license-service/entitlement-message/content-key-usage-policies)) (report). Chrome talks to ChromeOS's DRM service through an `OutputProtection` interface ([cdm_factory_daemon mojom](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/chromeos/components/cdm_factory_daemon/mojom/)) (primary).
5. **A secure boot chain.** Google's mobile Widevine agreement sets robustness rules: a secure boot loader, tamper-resistant key protection, protection of unencrypted content on outputs, and protection that holds even if the OS is "compromised or 'rooted'"; it names a TEE as "the industry standard way" to meet them, and lets Google require self-certification ([Widevine License Agreement, mobile](https://developers.google.com/widevine/contact/widevine-mobile-license-use)) (primary). The browser and PC agreements are not public.
6. **Certification.** Each device model is tested and submitted to Google, directly or through a 3PL ([Widevine 3PL](https://developer.widevine.com/solutions/widevine-3pl)) (primary).

### 3.3 VMP

The desktop CDM can verify that the browser around it is an approved, signed build. castLabs' signing service signs Windows and macOS builds only, because "the Linux Widevine CDM does not support VMP" ([castLabs EVS wiki](https://github.com/castlabs/electron-releases/wiki/EVS)) (report: the vendor's own documentation). Services may refuse a licence without it ("Verified media path cannot be verified", HTTP 403) ([Kodi inputstream.adaptive wiki](https://github.com/xbmc/inputstream.adaptive/wiki/Verified-Media-Path-%28VMP%29)) (user report). Chromium's build has a host-verification signing step for official builds ([widevine.gni](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/third_party/widevine/cdm/widevine.gni)) (primary). So: **enforced on Windows and macOS, absent on Linux.**

### 3.4 What a service can see about the client

From a licence request, a service sees: the Widevine **system ID**, which "identifies the device model family"; the device certificate's serial number (different for L1 and L3); the **platform** (android, chromeos, windows, tizen…); the **CDM version**; a client token ([Axinom licence request info](https://docs.axinom.com/services/drm/license-service/license-request-info-message)) (report). It can require a minimum security level and HDCP version, and since Widevine API 6.30 deny devices above a **vulnerability level** or by **verification status** (unverified, verified) ([Axinom](https://docs.axinom.com/services/drm/license-service/entitlement-message/content-key-usage-policies)) (report). The client's capabilities include its maximum HDCP version and OEMCrypto version (field names in published bindings of Widevine's licence protocol, [pkg.go.dev](https://pkg.go.dev/github.com/iyear/gowidevine@v0.1.0/widevinepb)) (user report). **Revocation**: a whole system ID can be denied; L3 keys extracted by researchers were handed over "so that they get revoked" ([Patat, Sabt, Fouque, 2022](https://ar5iv.labs.arxiv.org/html/2204.09298)) (report). Old CDM versions stop working until updated ([chromium-packagers, 2021](https://groups.google.com/a/chromium.org/g/chromium-packagers/c/owGUcjM-zmI); Chromebook community) (user report). A new OS on generic hardware would appear as a desktop Linux L3 client (inferred).

## 4. How ChromeOS gets L1, and why a retail PC cannot borrow it

### 4.1 The pieces, per chip family

| | Intel | AMD | Arm (MediaTek, Qualcomm) |
|---|---|---|---|
| TEE | Converged Security Engine | AMD Secure Processor (formerly PSP), Arm TrustZone inside it, "designed to enable third-party Trusted Applications"; enabled only on APUs ([kernel docs](https://docs.kernel.org/tee/amd-tee.html)) (primary) | TrustZone with OP-TEE ([platform2](https://chromium.googlesource.com/chromiumos/platform2/+/refs/heads/main/)) (primary) |
| Upstream kernel pieces | i915 PXP, merged in Linux 5.16 ([Phoronix](https://www.phoronix.com/news/drm-intel-gt-next-5.16)) (report); PXP in the GSC engine docs ([kernel docs](https://docs.kernel.org/gpu/i915.html)) (primary); from Nova Lake, PXP no longer needs HuC firmware (Linux 7.3) ([Phoronix](https://phoronix.com/news/Linux-7.3-More-Nova-Lake-S-IDs)) (report); HDCP 1.4 and 2.2 in i915, first proposed by a ChromeOS engineer in 2017 "based on what Google has already been using within Chrome OS" ([lore.kernel.org](https://lore.kernel.org/r/20180108195545.218615-4-seanpaul@chromium.org)) (primary) | `amdtee` TEE driver, Linux 5.6, linked by reporting to Chromebook requirements (search summary of Phoronix); Trusted Memory Zone, Linux 5.6 (report); HDCP 1.4 for Raven and newer, Linux 5.5, initially "not a complete, compliant content protection solution" ([amd-gfx](https://lore.kernel.org/all/20190910190422.794-1-Bhawanpreet.Lakha@amd.com/T/)) (primary) | Generic TEE subsystem and OP-TEE driver (upstream); chip-specific secure decoders |
| Generations on ChromeOS | 11th and 12th generation Core, per Intel's 2022 article; later ones **unverified** | **unverified** | MediaTek: no public statement found ([Starry Hope, 2026-07-19](https://www.starryhope.com/chromebooks/netflix-chromebook-streaming-caps/)) (report) |

**The DRM service on ChromeOS** is a system daemon, not Chrome's own module: Chrome talks over D-Bus and Mojo to a ChromeOS daemon for "remoting of the Widevine CE CDM and the underlying OEMCrypto implementation" ([cdm_factory_daemon.mojom](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/chromeos/components/cdm_factory_daemon/mojom/), copyright 2020) (primary). That daemon is not in the open ChromiumOS tree we listed (inferred from the `platform2` listing). ChromeOS Linux patches also carry downstream PXP interfaces "to avoid ioctl collisions with upstream" ([kernel-rebase-patches](https://chromium.googlesource.com/chromiumos/third_party/kernel-rebase-patches/+/6a607c15fd095dc1b85a22c174b6ee77aa345b18/f67b0fc3f70b35f30df45e54068a9156f7b76ac8b1a2d5b0123e71f0.patch)) (primary).

**Where the keys come from:** the device maker's factory, per device, from Google's key provisioning, written into firmware data (section 3.2, primary). **What Google certifies:** each Chromebook model; for Netflix 4K, Netflix additionally names Chromebook Plus models (section 2.1).

### 4.2 On a retail PC that never shipped ChromeOS

Take a current Intel Core Ultra laptop, an AMD Ryzen laptop, and a desktop with an Nvidia card.

| Needed for L1 | Intel laptop | AMD laptop | Nvidia desktop | Who could supply it |
|---|---|---|---|---|
| A TEE in the chip | Present (CSE) | Present (Secure Processor, APUs) | Present on the CPU side; no Linux protected path on GeForce found | Already there |
| Kernel drivers for protected video and HDCP | Upstream (PXP, HDCP) | Upstream (amdtee, TMZ, HDCP) | Nvidia's Linux driver: HDCP works on Windows but not on Linux in user reports ([Nvidia forum](https://forums.developer.nvidia.com/t/hdcp-ok-in-windows-nok-in-linux/275594)) (user report); no protected decode path found | Kernel: done. Nvidia: Nvidia only |
| Widevine trusted application inside the TEE | Not shipped for general Linux; whether the CSE firmware on retail laptops contains the ChromeOS one is **unverified** | Whether AMD signs or licenses TAs for other OSes is **unverified** | n/a | The chip maker, under its own Widevine agreement |
| Per-device keybox or certificate | **Missing.** Written at the Chromebook factory; retail PCs have none for Widevine | **Missing** | **Missing** | Device maker at manufacture, from Google; whether keys can be provisioned after sale (Provisioning 4.0) for a PC is **unverified** |
| Widevine CE CDM and the OS daemon | Closed, licensed to device makers | same | same | Google, by contract |
| Media driver and compositor keeping frames protected and enforcing HDCP | Intel's media driver and ChromeOS's compositor do it; Weston has a content-protection protocol whose design "assumes a trusted compositor" ([Collabora, 2019](https://www.collabora.com/news-and-blog/blog/2019/10/03/why-hdcp-support-in-weston-is-a-good-thing/)) (report) | same | — | Us, partly; the hardware-specific parts, the chip maker |
| Certification of the model | none | none | none | Google or a 3PL, per model |
| Service acceptance for 4K | — | — | — | Each service (Netflix names Chromebook Plus) |

**So what is missing is not hardware.** It is firmware (the chip maker's trusted application), keys (installed at the factory), code we cannot write (the CE CDM and OEMCrypto client), contracts (Google's device licence, the chip makers' cooperation, the laptop maker's factory) and certification. None of it can be added by an OS after the machine is sold, as far as we found (inferred).

**ChromeOS Flex**, the closest precedent: Google's own page lists its differences from ChromeOS; Flex devices "don't contain a Google security chip", verified boot is unavailable, device signals lack "the strong hardware-backed attestation available on standard ChromeOS devices", and Google does not manage their firmware ([ChromeOS Flex help](https://support.google.com/chromeosflex/answer/11542901?hl=en)) (primary). The page does not mention DRM. Nothing we found says Flex gets L1 on ordinary PCs; since L1 needs a factory-installed keybox that Flex machines never received, we expect **L3 only (inferred, unverified)**. Even Google, with its own OS on the same chips, does not get L1 on hardware it did not provision.

### 4.3 How Windows does it, and why that does not carry over

- **Windows ships PlayReady in the OS.** "Microsoft ensures all Windows 10 devices include a PlayReady Client integrated in the Windows OS itself, or in the chip's firmware of the device (TEE)", free to apps with no agreement ([Microsoft Learn, updated 2025-06-19](https://learn.microsoft.com/en-us/playready/overview/developing-applications)) (primary).
- **The protected part is in the graphics driver.** Windows routes PlayReady's TEE calls "to either the Windows TrEE (Trusted Execution Environment) driver or the OEM's graphics driver"; hardware DRM enforces HDCP on all monitors and binds licences to a graphics card's hardware keys ([Microsoft Learn, hardware DRM](https://learn.microsoft.com/en-us/windows/uwp/audio-video-camera/hardware-drm)) (primary).
- **Chrome now uses it.** Chromium added PlayReady hosted by Windows' Media Foundation on 2025-05-13 (change 6092020); enabled "direct PlayReady SL3000 support" by default on Windows 11 on 2025-10-21 (change 7068654, reviewed by a Microsoft engineer); and on 2026-02-07 disabled "Widevine Hardware Secure Decryption on Windows" in its favour (change 7552797) ([chromium-review](https://chromium-review.googlesource.com/c/chromium/src/+/7552797), commit messages read through Gerrit) (primary).

So on Windows a browser "piggybacks" on Microsoft's arrangement with Intel, AMD and Nvidia, delivered through their Windows drivers. On Linux no OS vendor has that arrangement and the graphics vendors' Linux drivers contain no such component (inferred from section 4.2). An independent browser on Windows gets the same component, which is how our browser on Windows could reach 4K (inferred; Chromium's code is open, and Microsoft's page says no agreement is needed to use the built-in client).

### 4.4 Other precedents

| Precedent | What it gets | What it had to do |
|---|---|---|
| **ChromeOS** (Chromebooks) | L1 in Chrome; Netflix 4K on Chromebook Plus | Google owns the OS; chip makers built TAs and drivers with Google; laptop makers provision keys in the factory (section 4.1) |
| **ChromeOS Flex** | L3 expected (section 4.2) | Nothing beyond Chrome |
| **"Googlebook"** (Android on PCs, announced 2026) | L1 claimed, for Android apps | Runs Android natively on devices "built natively to pass Widevine L1 and OEMCrypto security certifications" ([Chrome Unboxed, 2026-08-17](https://chromeunboxed.com/why-streaming-on-chromebooks-has-always-felt-broken-and-how-googlebook-will-fix-it/)) (report; claims about an unreleased product) |
| **SteamOS / Steam Deck** | Browser L3 like any Linux; Netflix in desktop-mode Chrome | Nothing; no official statement found (user reports) |
| **Android-x86, Waydroid** | L3 only: "Google grants Widevine certification per device"; generic builds get L3, uncertified ([Waydroid issue](https://www.github.com/waydroid/waydroid/issues/1408)) (user report) | — |
| **Linux TVs: LG webOS, Samsung Tizen** | Widevine Modular (v16 to v17 by model year) and PlayReady (3.3 on Samsung 2018+) | The TV maker integrates the CE CDM and PlayReady porting kit on the SoC's TEE and certifies each model ([LG](https://webostv.developer.lge.com/develop/specifications/streaming-protocol-drm), [Samsung](https://developer.samsung.com/smarttv/develop/specifications/media-specifications.html?device=htv)) (primary) |
| **RDK** (operators' set-top Linux) | Widevine and PlayReady | A trusted application in the TEE (RDK's TA SecAPI lists "Netflix device activation" and "Widevine DRM individualization" among its uses) ([rdkcentral/tasecureapi](https://github.com/rdkcentral/tasecureapi)) (primary) |
| **Amazon Fire OS** | L1 on its devices | An Android-based OS on Amazon's own certified hardware (inferred; no source read) |

Every Linux-based system that reaches the hardware level is shipped by the hardware's maker or the operator who buys the hardware, per model. None is an OS installed on hardware bought elsewhere.

## 5. PlayReady

- **Levels** ([Microsoft Learn, updated 2026-08-18](https://learn.microsoft.com/en-us/playready/overview/security-level)) (primary): SL150, tests only; SL2000, "hardened devices and applications", secrets protected by software or hardware; SL3000, "devices only", core in the processor's TEE, PlayReady 3.0 or later. A licence carries a minimum level; a server can give SL3000 clients higher resolution or a different catalogue.
- **Who can license it:** a server agreement (no fees); an Intermediate Product licence (the Device Porting Kit, source code); a Final Product licence for distributing to users, royalty-bearing; all under a Master agreement ([licensing options](https://www.microsoft.com/playready/licensing/licensingOptions), [FAQ](https://www.microsoft.com/playready/licensing/faq), [sample agreements](https://www.microsoft.com/playready/sampleAgreements)) (primary). The royalty amounts are not published: **unverified**.
- **Linux clients outside set-top boxes:** Microsoft's own table lists "Linux TVs: Yes on most models", "Chrome OS: No", and no desktop Linux ([Microsoft Learn](https://learn.microsoft.com/en-us/playready/overview/developing-applications)) (primary). We found no PlayReady client for a desktop Linux browser. Edge for Linux does not use one; a March 2025 report says Edge on Linux has no Widevine either ([Microsoft Q&A](https://learn.microsoft.com/en-us/answers/a/2017661)) (user report), while Netflix's page lists Edge on Linux at 1080p. The two disagree.
- **How Windows gets 4K Netflix:** PlayReady SL3000 in Windows, with the TEE part in the GPU driver (section 4.3), on the GPUs Netflix lists (section 2.1), with HEVC and HDCP 2.2.
- **Reachable from Linux?** SL3000 needs a TEE implementation in the chip or GPU driver, which on PCs exists only in Windows drivers. An SL2000 software client in our browser is licensable in principle; whether services give it more than Widevine L3 was not found: **unverified**. Services on desktop Linux use Widevine, so a PlayReady client alone gains nothing unless a service chooses to serve it (inferred).

## 6. An independent Chromium-based browser and Widevine

### 6.1 The agreement

- **Required.** The module's licence: "You may not use, modify, sell, or otherwise distribute the Software without a separate license agreement with Google. The Software is not open source software." (read in Google's Chrome package, 2026-12-15) (primary). Chromium does not enable Widevine by default; it "can be optionally enabled in Chromium on non-Android platforms. Please see //src/third_party/widevine/LICENSE" ([widevine.gni](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/third_party/widevine/cdm/widevine.gni)) (primary).
- **Cost.** "Widevine does not assess any fee for use of its products and services." Applications go through Google's contact page ([Widevine overview](https://developers.google.com/widevine/drm/overview)) (primary). The browser agreement's text is not public.
- **How long, and refusals.** Metastream, an MIT-licensed Electron browser, waited about four months and was refused in 2019: "I'm sorry but we're not supporting an open source solution like this" ([Maddock, 2019-04-02](https://blog.samuelmaddock.com/posts/google-widevine-blocked-my-browser/); [The Register, 2019-04-03](https://www.theregister.com/2019/04/03/googles_widevine_drm/)) (user report, covered by press). In January 2020 the same author listed several small browsers left without answer and said Brave also waited ([Maddock, 2020-01-08](https://blog.samuelmaddock.com/posts/the-end-of-indie-web-browsers/)) (user report). Nothing newer was found about Google's current practice: **unverified** whether a company with an open-source browser is refused today.
- **Who has it.** Brave downloads Widevine "from Google's public servers" after the user agrees, because its terms "do not allow us to redistribute it" ([Brave, 2024-02-13](https://brave.com/blog/native-arm64-windows-support/)) (primary). Vivaldi fetches it at install on Linux ([Vivaldi, 2018-11-07](https://vivaldi.com/blog/snapshots/desktop/better-widevine-eme-support-on-linux/)) (primary). Opera is listed by Netflix. That these companies hold Google agreements is our inference from their shipping VMP-signed builds on Windows and macOS; the agreements themselves are not public.
- **The Electron route.** castLabs' Electron for Content Security downloads Widevine at run time through the component updater, and its free signing service (EVS) gives VMP signatures on Windows and macOS; "Previously a license agreement with Google Widevine was required to get your own VMP signing certificate", no longer with EVS ([castLabs electron-releases](https://github.com/castlabs/electron-releases)) (report: vendor). **Custom Chromium builds** need commercial VMP certification through castLabs' Widevine 3PL programme, which involves an audit ([EVS wiki](https://github.com/castlabs/electron-releases/wiki/EVS)) (report: vendor). Our browser is a custom build, so this applies to its Windows and macOS versions (inferred).

### 6.2 What is possible without an agreement, and what the licence allows

| | Technically | Licence |
|---|---|---|
| A Chromium build with `enable_widevine` that downloads Google's module through the component updater | Works on Linux: Chromium downloads it in the background without asking, "working as intended" upstream ([chromium-packagers, 2021-03-18](https://groups.google.com/a/chromium.org/g/chromium-packagers/c/owGUcjM-zmI)) (primary) | Not covered for a product without an agreement (module licence) |
| Loading Chrome's installed copy | Works on Linux (no VMP); how Vivaldi worked before 2018 | Same |
| The same on Windows and macOS | Refused by services that require VMP | — |

### 6.3 Firefox and Linux distributions

- **Firefox** downloads Google's Widevine at first use (Mozilla bug history; Mozilla's page lists x64 Linux, Windows and macOS) ([Mozilla support](https://support.mozilla.org/en-US/kb/enable-drm), read via search summary) (primary, partly). Mozilla serves the module through its update rules ([bug 1801201](https://bugzilla.mozilla.org/show_bug.cgi?id=1801201)) (primary).
- **Distributions' Chromium** packages build with `enable_widevine=true` and let Chromium fetch Google's module (Debian, NixOS and others discussed in [the 2021 thread](https://groups.google.com/a/chromium.org/g/chromium-packagers/c/owGUcjM-zmI)); Ubuntu users have asked for a way not to download it ([Launchpad 2067027](https://bugs.launchpad.net/ubuntu/+source/chromium-browser/+bug/2067027)) (user report). Whether any distribution holds an agreement for this: **unverified**.

### 6.4 A consequence for the browser's embedding (Q84)

The owner chose off-screen rendering of Chromium into a texture that our renderer composites (D69). With Widevine L3 on Linux, decrypted frames are ordinary frames, so this works (inferred). With a hardware level (PlayReady SL3000 on Windows, L1 anywhere), frames are protected surfaces that the OS will not let an application read back, so off-screen rendering into our own texture would likely break protected playback, or force a fallback to software DRM (inferred, **unverified**). The Q84 study should check this before committing to the embedding on Windows.

## 7. aarch64 Linux

- **Google ships Widevine for Linux on arm64.** The arm64 Chrome stable package (159.0.8154.58) in Google's Linux repository contains `WidevineCdm/_platform_specific/linux_arm64/libwidevinecdm.so`, an AArch64 ELF; its manifest gives version 4.10.3112.0, platforms `linux x64` and `linux arm64`, codecs `vp8, vp09, avc1, av01`, and its update URL is Google's component updater (read 2026-12-15) (primary). Google's repository index lists `amd64 arm64` (primary).
- **Since when.** Chrome for arm64 Linux appeared quietly around Chrome 150 in July to August 2026 ([OMG! Ubuntu, updated 2026-08-17](https://www.omgubuntu.co.uk/2026/07/chrome-arm64-linux-available); [Open Source For You, 2026-07-27](https://www.opensourceforu.com/2026/07/google-ends-widevine-workarounds-on-arm64-linux/)) (report). Google's Chrome requirements page says Linux needs "an Intel Pentium 4 processor or later that's SSE3 capable, or an ARM processor" ([support.google.com](https://support.google.com/chrome/a/answer/7100626?hl=en)) (primary).
- **Level: L3.** No hardware path on generic arm64 Linux; the reports describe software DRM (report).
- **Firefox on arm64 Linux:** not shipped by default. Mozilla bug 1612995 is open (last change 2026-10-28); a contributor got Google's module working in Firefox 153 on a Raspberry Pi 5 on 2026-07-30 and a Mozilla engineer took it on; a related bug is open ([bug 1612995](https://bugzilla.mozilla.org/show_bug.cgi?id=1612995), [bug 2064467](https://bugzilla.mozilla.org/show_bug.cgi?id=2064467)) (primary).
- **Before this,** projects took the module out of ChromeOS images: Raspberry Pi OS packaged it, Asahi Linux wrote an installer and patched it for 16K pages ([Buchanan, 2023](https://www.da.vidbuchanan.co.uk/blog/netflix-on-asahi.html)) (user report). A Raspberry Pi engineer wrote on 2026-08-19 that Google's official arm64 module "now seem[s] to be linked with 64k alignment" and worked on a 16K-page Pi 5 (bug 1612995 comment) (user report). That suggests it loads on Apple Silicon's 16K pages too: **unverified** on Asahi.
- **Flathub's Chrome** package installs Google's arm64 package on aarch64 ([flathub/com.google.Chrome](https://github.com/flathub/com.google.Chrome)) (primary).

## 8. Apple Silicon Macs running Linux

Software level only. Widevine L3 through Chrome for arm64 (section 7), likely loading on 16K pages (unverified). Nothing of Apple's protected video path or Secure Enclave is available for DRM to another OS: no source describes any such use, and Asahi Linux's "broken software" page does not mention DRM at all ([asahilinux.org](https://asahilinux.org/docs/sw/broken-software/)) (primary). Expect L3 ceilings as on any Linux.

## 9. FairPlay

Not needed on Linux. FairPlay is Safari's and Apple platforms' system; Google's page lists Safari as without Widevine ([Widevine overview](https://developers.google.com/widevine/drm/overview)) (primary). Apple TV in Chrome and Firefox (named by Apple for ChromeOS and Android) and Apple Music on the web play through Widevine outside Apple platforms (user reports; Apple does not document the DRM: **unverified**). Apple's own Macs give Netflix 4K only in Safari (section 2.1).

## 10. Where a closed module would live, and codecs

### 10.1 Delivery

| Model | Who does it | Fits a sealed, signed image? |
|---|---|---|
| Bundled inside the browser | Chrome (its package carries `WidevineCdm`) | Only if the browser is in the image; a closed binary in an open OS, and redistribution needs Google's agreement |
| Downloaded at first use, updated by the browser | Firefox, Brave (after consent), Chromium builds, castLabs Electron | Yes: it lands in the app's own data, outside the verified OS. The download is Google's signed component package (inferred: Chrome's component updater verifies its packages); the D102 guarantee is about the OS, not app data, so it is unaffected (inferred) |
| Fetched at install | Vivaldi on Linux | As above |
| Flatpak app or extension | Chrome on Flathub downloads Google's `.deb` at install as "extra data" ([flathub/com.google.Chrome](https://github.com/flathub/com.google.Chrome)) (primary) | Lives in the user's `apps` folder, outside the image |
| In the OS image, as a system service | ChromeOS's CE CDM daemon, TVs | The only model for a hardware level: the CE CDM, the OEMCrypto client and the OS's integrity become part of what Google certifies. Closed, licensed binaries inside our signed image |

**Recommendation for software level:** download at first use into the browser's own data, with the user's consent, as Firefox and Brave do. It keeps closed code out of the image, keeps the image redistributable, and follows Google's update cadence; an outdated module is a known failure cause.

**For a hardware level,** the module and its daemon must be in the signed image, and the boot chain, kernel lockdown and the absence of a root shell (spec 21, pillar 6) become arguments in certification. Our integrity design is an asset there; Secure Boot being optional (D106) is not: a hardware level would require Secure Boot on (inferred from the robustness rules in section 3.2).

### 10.2 Codecs that come along

- **The Linux CDM decrypts H.264, VP8, VP9 and AV1, not HEVC** (manifest, section 7). On Linux the browser decodes; so what the browser can decode, in software or on the GPU, sets what plays (inferred).
- **Netflix 4K on Windows needs HEVC** (section 2.1). Chrome's Windows PlayReady path supports encrypted HEVC and Dolby Vision (Chromium changes, section 4.3; a third party's summary of the Dolby Vision default, [StaZhu PR #110](https://github.com/StaZhu/enable-chromium-hevc-hardware-decoding/pull/110), user report).
- **Patents.** H.264 and HEVC are patented; Fedora stopped shipping Mesa's H.264, HEVC and VC-1 hardware decode in 2022 for that reason ([LWN](https://lwn.net/Articles/910978/)) (report). freedesktop-sdk replaced OpenH264 and `ffmpeg-full` with the `codecs-extra` runtime extension in 25.08, installed with apps by default ([Flathub announcement](https://discourse.flathub.org/t/freedesktop-sdk-25-08-0-released/10399)) (report). Our image uses freedesktop-sdk, so the codec choice is that project's unless we add our own element (inferred). The patent position of a commercial OS shipping H.264 and HEVC decode is a question for counsel, not research: **unverified**.
- **Dolby Vision and Dolby Atmos** need Dolby licences and appear only in the hardware paths (Windows, TVs) in what we read; none of the services offers them in a Linux browser (inferred).

## 11. Realistic paths, ranked

| Path | What it needs | Who has done it | Ceiling | Lead time |
|---|---|---|---|---|
| **(a) Users install Chrome or Firefox** (Flathub) | Nothing from us; perhaps a first-run suggestion | Every Linux distribution | Netflix 1080p (per Netflix's page; 720p in earlier versions), Prime SD, Disney+ 720p, YouTube purchases SD, no HDR, no 4K. aarch64: Chrome yes; Firefox not yet | None |
| **(b) Our browser with Widevine L3** | A company; Google's browser agreement; VMP certification for Windows and macOS (Google or a 3PL such as castLabs); download at first use; on Windows, the OS's PlayReady | Brave, Vivaldi, Opera; Electron apps via castLabs | Same as (a) on Linux. On Windows, 4K and HDR through Windows' PlayReady, subject to the embedding question (section 6.4) | Months (four months to a refusal in 2019; current practice unverified) |
| **(c) Hardware Widevine on certified models** | A device maker who provisions keys in its factory; chip makers' Widevine TAs (Intel, AMD, or an Arm SoC) usable under our OS; Google's CE CDM device licence; a secure path through our kernel, media drivers and compositor, with HDCP; certification per model via Google or a 3PL; Secure Boot required; Netflix's own acceptance for 4K | Google (ChromeOS), TV makers, RDK operators. **No independent desktop OS** | Up to 4K and HDR in Netflix, if Netflix accepts it; no effect on Prime, Disney+, YouTube policy limits | Years; depends on partners who have no reason yet to say yes. Nvidia desktops: no path found |
| **(d) PlayReady SL3000** | Microsoft's Master, Intermediate and Final Product licences; an SL3000 TEE implementation from the chip or GPU maker; services choosing to serve it to a Linux browser | Linux TVs and set-top boxes | Same as (c) | Same as (c), plus royalties |
| **(e) Others found** | An Android-based OS on certified hardware ("Googlebook") gives L1 to Android apps, but that is Google's platform, not ours. A 3PL (castLabs, Irdeto) can integrate and certify, but cannot supply the chip's TA or factory keys. Waydroid and Android-x86 give L3 only | — | — | — |

**What no amount of engineering gets around:**

1. **Per-device keys installed at manufacture**, and the chip maker's trusted application that uses them. An OS cannot add either to a machine already sold.
2. **Google's and Microsoft's licences and their per-model certification.** Google's browser licence also governs software level.
3. **Services' own policies**: Amazon's SD for any OS other than Windows and macOS, Disney+'s 720p for every browser, YouTube's SD for every browser but Safari, and which systems a service lists as supported. These need a business relationship with each service.
4. **Apple hardware**: no protected path is offered to another OS.
5. **Nvidia on Linux**: a protected path would have to come from Nvidia's driver.

## 12. Open questions for the owner

Each with a recommendation. **Points 1 to 5 were decided on 2026-12-17 as recommended ([D159](../decisions/D159-drm-launch-bar-and-first-steps.md)); the company that point 2 waits for exists. Points 6 and 7 are open.**

1. **What does "full" mean at launch?** Recommendation: define D145's first bar as "every major service plays in a browser at the best level any Linux browser gets", which path (a) meets today on x86_64 and, with Chrome, on aarch64; state openly that 4K and HDR on Netflix are not available on Linux.
2. **Apply for Google's Widevine browser agreement, and when?** It needs a company; lead time is months; our browser also targets Windows and macOS, where VMP is enforced. Recommendation: apply as soon as a company exists and the browser has a public build; plan VMP certification through a 3PL for Windows and macOS. Have a fallback ready in case of refusal: our browser without Widevine, pointing users to Chrome or Firefox for streaming.
3. **Pursue the hardware level?** Recommendation: not now. Revisit only alongside the certification programme (spec 27) with a laptop maker willing to provision keys, and ask Intel and AMD, at business level, whether their ChromeOS DRM firmware and Widevine agreements could cover another OS. This is a business conversation only the owner can start.
4. **Pre-install a browser that has its own agreement** (Chrome or Firefox) until ours exists? Redistribution of Chrome needs Google's consent (module licence; Chrome's own distribution terms not read: unverified). Recommendation: suggest them at first run from Flathub rather than ship them in the image.
5. **Our browser on Windows: use Windows' PlayReady for 4K?** Recommendation: yes, it needs no PlayReady agreement for apps using the built-in client; but check the embedding first (section 6.4).
6. **Services' policies** (Amazon SD, being listed by Disney+, HBO Max, Peacock): recommendation: none now; a later business task once the OS has users.
7. **Codec patents** for H.264 and HEVC decode in a commercial product: recommendation: keep freedesktop-sdk's choice for now and take legal advice before launch.

## 13. What we could not verify

- Whether Linux browsers actually receive 1080p from Netflix today (Netflix's page says so; reports through mid-2026 said 720p).
- Hulu's and Paramount+'s current pages; Crunchyroll's and Apple's pages were seen only in search results.
- The text of Google's Widevine browser agreement, its current approval practice, and whether it still refuses open-source browsers.
- Whether Brave, Vivaldi and Opera hold direct agreements (inferred from VMP-signed builds).
- Whether ChromeOS Flex gets L1 anywhere (expected: no).
- Which Intel generations after 12th, and which AMD chips, have L1 on ChromeOS; whether retail laptops' firmware contains those trusted applications; whether AMD signs third-party TAs.
- Whether Widevine Provisioning 4.0 could provision a PC after sale.
- PlayReady's royalty amounts; whether any service would serve a PlayReady SL2000 client on Linux better than Widevine L3.
- Whether hardware-protected frames survive our off-screen embedding of Chromium on Windows (section 6.4).
- Whether Google's arm64 module loads on Asahi Linux's 16K pages.
- Whether Edge on Linux has Widevine today (a 2025 report says no; Netflix's page lists it).
