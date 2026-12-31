---
id: T1917
title: Kernel: the virtual Wi-Fi radio only in the test images
status: done
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-29T09:02Z
parent: T898
---

## Goal

The kernel's virtual Wi-Fi radio (`mac80211_hwsim`) is only in the test images, as the module that hangs a sleep on purpose already is.

The base's kernel settings build it, and nothing of ours takes it out, so the image for people very likely carries it too. It is of use to tests only, and only root can load it.

It goes with the next change of the kernel, because a change of that element rebuilds the kernel. T898's and T897's tests need it to stay in the test images.

## Done when

- [x] The module is in the kernel element's part for tests, and the test images still load it
- [x] A check on the product images says that it is not there

## Log

- 2026-12-27T18:17Z T1114's trial (VPN apps in the sandbox) needs three more entries in the kernel's settings, to come with the same change:
  - routing rules by person, for IPv4 and for IPv6
  - the packet filter's match by control group
- 2026-12-28T08:00Z The same kernel change also leaves out the network between two computers over a Thunderbolt cable (USB4_NET): nothing of ours offers it. With it the kernel is told not to greet another computer at such a cable (thunderbolt.xdomain=0, a line in kargs.d).
- 2026-12-28T10:04Z One more line for this change of the kernel (T1901, T2345): on aarch64 the option for several route tables over IPv4 is off (IP_ADVANCED_ROUTER with IP_MULTIPLE_TABLES). The x86_64 image has both.
  - Our own network manager needs it for its first stage on aarch64, and the VPN service (T1114) needs the same one.
- 2026-12-28T12:40Z One more option for the base's next kernel change: IPV6_ROUTER_PREF, off in both of our kernels. Without it a cable that is put back may not become the first way out again for IPv6, on networks whose router does not name its card's address (seen in T2345's trial). Its test has such a router.
- 2026-12-28T13:44Z The Mac kernel takes the same option for IPv6 routes now, in its next batch. The base follows in one of the next joint branches.
- 2026-12-28T19:14Z The Mac's kernel has the options for routing (revision 8, on main c679471ad), and leaves out the network over a Thunderbolt cable between two computers. The generic kernel's change is still to come.
- 2026-12-28T23:37Z started
- 2026-12-28T23:54Z On base/kernel-options, a local commit for the twenty-fourth, not run yet. The shared kernel recipe now asks for the route tables on both processors and the router preference; nothing of ours offers a network over a cable between two computers, so it leaves the kernel; the virtual radio is in the test images alone; the build and the image check stop where one of these is not so.
  - Tried: the recipe's configure steps on Linux 7.4 for both processors, before and after. Only the intended settings change. The match by control group and the rules by person for IPv6 were on already.
  - Size: about 0.35 MB smaller in modules, unpacked, by another kernel's module sizes; the route tables add a little on aarch64.
- 2026-12-29T00:01Z The Mac's and the 16 KiB page kernels' configure steps with the change: every option is there, and the radio's module is built at the same place. On a branch on top (base/kernel-options-nc10b), NC10b judges where the running kernel has the router preference.
- 2026-12-29T09:02Z checked: The module is in the kernel element's part for tests, and the test images still load it
- 2026-12-29T09:02Z checked: A check on the product images says that it is not there
- 2026-12-29T09:02Z On main (95a99f198c, run 52464569007): the virtual Wi-Fi radio is in the test images alone. The check of the product images says so on both processors, and the Wi-Fi tests still load it.
- 2026-12-29T09:02Z done
