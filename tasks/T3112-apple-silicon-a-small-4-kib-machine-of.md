---
id: T3112
title: Apple Silicon: a small 4 KiB machine of the system's for one x86 game (rouge-microvm-4k), the trial
status: queued
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T20:41Z
parent: T2977
---

## Goal

On an Apple Silicon Mac, Steam runs natively and an x86 game that it starts runs inside a small hidden machine with 4 KiB memory pages. The machine ends with the game.

The owner's direction, through the lead, 2027-01-01 (T2977): Valve's own ARM64 Steam client; a service of the system's, rouge-microvm-4k, called only when a game needs it. The service alone opens the virtual machine device. The machine gets the calling app's own folders, graphics, windows, sound, controllers and network rules, and nothing more.

This task is the trial, with one free game. Nothing of it goes into an image before its figures were with the owner.

It waits until the owner works on the Air every day, and for the x86 Steam trial (T1954).

The first thing to find out: a game talks to the Steam client while it runs, for its license, saves and the overlay, and part of that goes through shared memory, which does not cross into another machine. If that cannot be carried over, the client has to run in the machine with the game, or a small helper of Steam's has to.

## Done when

- [ ] A game started by the native client inside the small machine reaches that client: its license check and its saves work, or it is shown why not
- [ ] One free game runs with picture, sound and a controller, with its frame rate, start time, memory and power on the M1 Air written down
- [ ] From inside the machine, a folder, a device and a network address that the app was not given cannot be reached
- [ ] What the service needs is designed: who may call it, what it checks, and its two outside readings planned
- [ ] The figures are with the owner, with a recommendation to build it or not

## Log

- 2027-01-01T20:32Z Flatpak Steam client-to-game IPC notes (from com.valvesoftware.Steam packaging):
  - Shared memory (/dev/shm/ValveIPCSharedObjects*, /dev/shm/Steam*): Steamworks (steamclient.so / steam_api.so) and gameoverlayrenderer.so use a direct shared-memory ring buffer with the running Steam client for DRM/license checks, Steam Cloud saves, achievements, Steam Input, and the overlay. This cannot cross a KVM VM boundary.
  - Local pipes/sockets & namespaces: ~/.steam/steam.pipe, STEAM_IPC_PIPE, /tmp/dumps, SteamAppId/SteamGameId env vars, LD_PRELOAD=gameoverlayrenderer.so, and pressure-vessel (srt-bwrap) expect shared IPC/mount visibility with the Steam client process.
  - Practical implication for trial step 1: test a Steamworks-using free game across the VM boundary first; if /dev/shm IPC fails as expected, whole-app mode (running Steam + game together inside rouge-microvm-4k on 16 KiB Apple Silicon) is the proven fallback. Also verify upstream Valve ARM64 desktop client availability vs x86 client + FEX when the trial begins.
- 2027-01-01T20:32Z No decision record yet. The owner asked for this way to be used for Steam, and has not decided on x86 containers on Macs (T604) nor on virtual machines beyond this trial. The record is written with the trial's figures.
  - The point to try first, license, saves and overlay between the native client and a game in the machine, is put to the owner today as an open risk.
- 2027-01-01T20:33Z Owner (2027-01-01): use the same rouge-microvm-4k + FEX service for three consumers: (1) Steam ARM64 games, (2) standalone Windows/x86 games we package ourselves on Flatport with Proton + FEX (same setup as Steam, without Steam), and (3) x86_64 containers on 16 KiB Macs (T604). Portability requirement: Flatpak wrappers must work even when rouge-microvm-4k is not available (e.g. on 4 KiB ARM64 Linux distros like Snapdragon laptops -> run Proton+FEX directly when getconf PAGESIZE == 4096; delegate to rouge-microvm-4k only when needed/available on 16 KiB Rouge hosts).
- 2027-01-01T20:34Z The owner decided since: the same small machine serves Steam's games, x86 games packaged without Steam, and x86 containers on Macs (D580). So:
  - The trial begins with a free game packaged with Proton and FEX and without Steam: it has no Steam client to reach. The Flatpak coordinator prepares it.
  - Whether a game reaches the Steam client from inside the machine is tried beside it.
  - A package must also work where the service is missing: with 4 KiB pages it runs the translator directly.
- 2027-01-01T20:37Z Owner picked Babbdi (https://lemaitre-bros.itch.io/babbdi — BABBDI_WINDOWS_1.2.3.zip, ~616 MB, standalone UE4 3D Windows game, zero login, full controller support) as the first free standalone 3D trial game for rouge-microvm-4k.
- 2027-01-01T20:41Z Updated first standalone 3D trial game to Voices of the Void (0.9.0n stable) from official EternityDev archive (https://archive.votv.dev/manifest.json -> https://r2.votv.dev/archive/votv/090n.7z, 2.15 GiB, official sha256 4b80dacb0926d21d6650c6842e17785c3d9dbeaade5e2a3159346c39bba20799). Permanent direct HTTPS R2 download + clean JSON manifest makes it 100% publishable on Flatport via extra-data (x86_64 GE-Proton + ARM64 Proton/FEX), with real UE4 3D DirectX 11 rendering, audio, and zero login/Steam/anti-cheat.
