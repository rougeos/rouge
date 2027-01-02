---
id: T3202
title: Apps that need to run commands on the computer: refused without Developer Mode, opened only when linked
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T10:07Z
parent: T2980
---

## Goal

The system's half of D585. The owner, 2027-01-02: "I think we should add a flatpak attribute that flatport can add to mark as app as "I know it requires spawn, but it can still work without". In that case, we allow install. In the other case, we grey out the app in the store, and in explain that it cannot be installed without dev mode."

- The apps service reads the mark `host-commands-optional=true` in `[X-Sandbox-Permissions]`, and a list in the image for sources whose packages do not carry it. It begins with the 25 apps that T2980 found.
- `Offer` gives a reason of its own, and `Install` is refused, while the account has no Developer Mode.
- Our Flatpak does not start such an app that is not linked, whatever starts it. The desktop can tell this from other faults and asks for the link.
- An app that is installed already stays, with its data.

## Done when

- [ ] On an image: an unmarked Flatport app that asks is refused without Developer Mode with its own reason, and a marked one is installed and opens
- [ ] With Developer Mode on, one that needs it is installed, does not open before it is linked, and opens after, from the Dock, a file and the command line
- [ ] The 25 of Flathub are refused and every other app of Flathub is not
- [ ] An app that comes under the rule later keeps its data and says why it does not open
- [ ] Read by both outside readers, and the specs say what is built

## Log

- 2027-01-02T07:51Z The form is settled with Apps, the desktop and Flatport: a start that needs a link waits for the person's answer and then goes on by itself, as at an app's first start. Building has begun.
- 2027-01-02T07:51Z started
- 2027-01-02T07:51Z System half started on base/host-commands: the image's list, the apps and permissions services, and our Flatpak.
- 2027-01-02T08:21Z System half written on base/host-commands: the list, both services, our Flatpak (patch 0027), tests F42 beside F41. Building and testing; not pushed, the coordinator reads the diff first.
- 2027-01-02T08:45Z System half committed on base/host-commands (not pushed): unit tests green and red without the rule; patch 0027 run as built in a Linux machine, 50 cases green, red without it. The image test F42 has not run.
- 2027-01-02T08:46Z The system's half is built and read whole by the coordinator. Four small repairs go back, the main one in the image test, which expected one case otherwise than the rule says. Then it is joined with the folders of T2882, read by two outside reviewers, and tried on image 49.
- 2027-01-02T08:51Z Review repairs committed on base/host-commands, not pushed. The image test F42 had wrong expectations and setup and is repaired; it has still not run on an image.
- 2027-01-02T08:51Z The system's half is accepted. It is being joined with the folders of T2882 for image 49; then two outside readings, and the test on a real image, which has not run yet.
- 2027-01-02T09:15Z Joining the host-commands and make-folder branches for image 49: patches and services merged; checks running.
- 2027-01-02T09:54Z Joined branch for image 49: both Flatpak scripts, element builds of Flatpak and the two services with their tests, and the source checks pass; not pushed.
- 2027-01-02T09:54Z Joined with the folders of T2882 for image 49, with a test of both together. Two readers from outside read it now. After that: the test on a built image.
- 2027-01-02T10:07Z the readings are done
