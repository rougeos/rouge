---
id: T3188
title: Software: Install stays after a try with no network
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T07:13Z
blocked: Waiting for image 48, which carries desktop 98: a look on an installed image with the network really off
parent: T3094
---

## Goal

A person opens an app's page while online, the network goes away, and they press Install. The page says that they are offline, and Install is gone. It stays gone when the network is back, until they press Reload.

Seen on an installed image (the build of 53219419430, x86_64, gh-53238261513), in every round. The build before (gh-53238254857) keeps Install.

It came with 84023accc9 (T3094): after an install that failed, the source is asked again. While the computer is offline that fails too, and nothing asks once more.

The repair: where the failure says only that the network or the source could not be reached, the offer read before still fits, so the page keeps it and looks again at what is installed, as it did before. The service checks the app anew at every install.

The rest of Software waits for the owner's rethink. This is only the dead end.

## Done when

- [x] After an install that failed because the computer is offline or the source is down, Install stays and a second press works once the network is back, without Reload
- [x] After any other failure the source is asked again, as today
- [ ] Covered by a unit test that fails without the change, and by the window check on both processors

## Log

- 2027-01-02T03:13Z started
- 2027-01-02T03:15Z Repair on kit/t3188-install-stays (fb07f27daa): after an install that failed as Offline or SourceDown, the offer read before stays and what is installed is looked at again. 375 Software tests and types pass on the Mac; the two new offline cases fail without the change. The window part software-window runs on both processors (gh-53240782363, gh-53240787922).
- 2027-01-02T03:24Z Window part software-window passed on both processors at fb07f27daa, 49 of 49 on each, none unjudged (arm64 gh-53240782363, x86_64 gh-53240787922). Its stand-in has no service, so it has no offline case; the unit test carries it. Ready for the coordinator to read.
- 2027-01-02T03:24Z checked: After an install that failed because the computer is offline or the source is down, Install stays and a second press works once the network is back, without Reload
- 2027-01-02T03:24Z checked: After any other failure the source is asked again, as today
- 2027-01-02T03:24Z Read by the coordinator: yes, and joined on kit/apps-98 (2e0db36abf) for desktop 98. 49 of 49 window checks on each processor (gh-53240782363, gh-53240787922), 375 unit tests; the two offline cases fail without the change.
  - The offer that stays cannot install something else than what the page showed: the service refuses when the source has another build by then.
  - Left: a look at it on an installed image, with the network really off. The window check has no service that could answer “offline”.
  - For the rethink of Software, not repaired here: leaving the page while offline and coming back, and quitting and opening again, both need Reload before Install is there.
- 2027-01-02T05:02Z blocked: Waiting for desktop 98 to land (it is in kit/apps-98), then a look on an installed image with the network really off.
- 2027-01-02T05:02Z assigned: apps-coordinator
- 2027-01-02T07:13Z On main with desktop 98 (3674a48aae).
- 2027-01-02T07:13Z blocked: Waiting for image 48, which carries desktop 98: a look on an installed image with the network really off
