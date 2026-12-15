# 27 — Certified for Rouge: tracking document

**Status: started on 2026-12-14 at the owner's request (D136). Nothing in it is decided except that the programme will exist.** It collects, in one place, what a certification of a hardware configuration should check, so that a testing protocol can be defined later. Add to it whenever work on real hardware shows something a certified machine must do.

## 1. What is decided

- Rouge will mark specific hardware configurations as "certified for Rouge", against defined criteria and a testing protocol (D136).
- A list of machines certified for sleep will be published; the owner made it part of this programme (D135). Spec [22](22-sleep-and-power.md) section 7 proposes three tiers for sleep; the tiers are a proposal.
- Sleep and power are paramount (D119), so they will be part of any certification of a laptop.

## 2. What is not decided

Each is a question for the owner when the protocol is written (tracked as Q127):

1. What exactly is certified: a model, or an exact configuration (board, processor, graphics card, Wi-Fi card, firmware version)?
2. Tiers: one mark, or levels (for example "certified", "works with known limits", "not supported")?
3. Who runs the tests: us, the hardware's maker, the community, an agent on the machine?
4. How long a certification holds: per OS release, per kernel, per firmware version?
5. What a machine without certification gets: the same image with a warning, or nothing promised?
6. How results are published, and whether raw measurements are.
7. Decided since (D137): hardware differences live in a profile per machine inside a common image. The natural unit to certify is then a machine together with its profile; how that works in practice follows the profile design (Q128).

## 3. Candidate criteria

Collected from the other specs and from the first work on real hardware. A list to choose from, not a protocol.

| Area | What a test would show | Source |
| --- | --- | --- |
| Install | Our installer brings the machine from empty disk to first sign-in without a manual firmware step beyond the one key enrollment | [21](21-boot-integrity.md), the hardware lab work (Q124) |
| Key enrollment | What the firmware asks of the user when our key is enrolled (for example a code typed within a countdown), and what happens if the user misses it | [25](25-hardware-lab.md) section 5.2, [21](21-boot-integrity.md) section 7.1 |
| Unattended start | The machine starts by itself when power returns and can be woken over the network, with the firmware settings this needs named | [25](25-hardware-lab.md) section 9.3 |
| Boot integrity | Secure Boot on with our key; a tampered boot loader, kernel or OS file is refused; the TPM is present and gives a stable machine identity | [21](21-boot-integrity.md), [08](08-base-build.md) |
| Updates | An update, a kernel-changing update and a rollback all work on the machine | [08](08-base-build.md) section 10 |
| Accounts under power loss | No sign-in is lost to a power cut at any moment | [04](04-state-model.md) section 14.1 |
| Sleep and power | The promises P1 to P10, measured | [22](22-sleep-and-power.md) sections 1 and 6 |
| Hardware function | Display and external displays, graphics acceleration, Wi-Fi, Bluetooth, audio, camera, keyboard, touchpad, fingerprint reader, every port | to be written |
| Performance | The measurements of [24](24-performance.md), against a baseline | [24](24-performance.md) |
| Firmware | Which firmware settings the machine needs, and whether they survive a power loss | the hardware lab work (Q124) |
| Recovery | A machine that does not boot can be brought back without special tools | to be written |

## 4. What real hardware has taught us so far

Facts from the first machine in the lab (an Alienware desktop with an Nvidia card, 2026-12-14), kept here because each suggests a check:

- The image booted and installed with no change for this machine; wired network worked at once.
- Wi-Fi loaded its driver and firmware but could not work: the kernel asks for the regulatory database before the file is reachable ([08](08-base-build.md) section 8.2.1), and the image has no tool to join a network. A certification must test each radio, not only that a driver loads.
- The image assumed a serial port the machine does not have.
- The machine offers only suspend-to-idle.
- Its firmware exposes its settings to the running OS, which lets a test read and set them without the firmware's screens.
- A setting we depend on in the lab (start when power returns) was reverted by the firmware after an abnormal start. Settings a certification relies on need checking, not assuming.
- Three firmware settings made the machine start without a person: start when power returns, standby power kept while off, and wake over the network. The OS also has to arm the network card for wake at every start.
- A change to the Secure Boot keys had to be confirmed by a code typed at the machine within a countdown, and was reverted when it was not. The firmware's own screens did not take keys from a remote keyboard.

## 5. Candidate machines

From the owner's list of first hardware (D117, D130): Framework 13 (Intel Core Ultra X7 358H), the reference for sleep; the Alienware desktop in the lab; MacBook Air M5 and Mac mini M6, where hardware support is being worked on separately.

## 6. Equipment

The sleep plan asks for a power-measurement rig per machine and a Windows installation on the Framework as a baseline ([22](22-sleep-and-power.md) section 6). The owner approved this in principle and deferred it, suggesting a smart plug with the battery removed as a first means (D135). Not checked: whether a smart plug resolves the fraction of a watt a sleeping laptop draws.
