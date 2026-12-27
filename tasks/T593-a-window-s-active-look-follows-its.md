---
id: T593
title: A window's active look follows its activated state on Wayland
status: done
owner: t535-overlay-surfaces
area: kit
created: 2026-12-23
updated: 2026-12-23T16:32Z
---

## Goal

A window's active look (its title bar, its selection colors) follows the keyboard's enter and leave, because that is all the renderer reports on Wayland. The window's own activated state, which the compositor sends with each configure, is parsed by the renderer and handed to nobody.

The two differ whenever a popup of the window holds the keyboard: the window is still the active one but has no keyboard. Today the backend covers that with a rule of its own (active while its popup holds the keyboard), and a popup dismissed because another app took over leaves it with no event at all. Found by the menus agent on 2026-12-23 (T535).

On our compositor the keyboard's events say the truth once the popup keyboard fix (T583) is in. On other compositors, where our apps will also run, they do not.

The cure is a patch to our renderer fork: the Wayland window reports a change of its activated state as an event of its own, apart from the keyboard's focus, and the backend draws the look from it. macOS needs nothing: its key-window notifications already mean this.

## Done when

- [x] The patch on the fork, with its row among the carried patches and a check that fails without it: a window whose popup was dismissed by another client taking the keyboard draws inactive, with no timer
- [x] The backend's own rule for a popup holding the keyboard is removed; held keys and the caret still follow the keyboard
- [x] Checked under our compositor and under the second compositor the checks use; changes.md says it if an app can notice

## Log

- 2026-12-23T10:43Z assigned: t535-overlay-surfaces
- 2026-12-23T10:43Z started
- 2026-12-23T10:45Z Read at main's pin of the renderer. The Wayland window already parses the activated state from each configure and drops it: only 'suspended' and the size become events.
  - Proposed to the coordinator: WindowEvent::Activated(bool), sent when the state changes, and App::on_activated for the app. A window not activated in its first configure sends nothing, so that no window opens with an inactive frame.
  - The patch is being written; the backend part waits for the coordinator's word.
- 2026-12-23T10:54Z The patch and the backend's part are written and pushed on kit/t593-activated-look; nothing is compiled yet.
  - The patch (kit/patches/rune/proposed/window-activated.patch, on the pin 0a1cf38f6) applies before and after T668's, checked both ways.
  - A window that opens behind hears 'false' at its first frame's callback from the display server, so once it has been shown; one that opens in front hears 'true' before that.
  - The backend's rule is in one new file, activation.rs. A new part, active-look, checks both openings and the menu whose keyboard is taken, on sway and under our compositor.
  - To do: compile, see the check fail without the patch, time the part.
- 2026-12-23T10:56Z Remote job 20261223-105551-4f4d queued: the new check with main's backend (it must fail), then with the patch built in, and the parts beside it.
  - Asked the coordinator to rule on one visible change: a window keeps its active look while a shell piece, such as the launcher, has the keyboard, since our compositor leaves it activated. Its open menus still close.
- 2026-12-23T10:57Z The coordinator accepted the patch and the backend part (#5023).
  - The patch is on a work branch of the fork at 0f6583592, and kit/t593-pinned at c37c0eb97 pins it. Its full hosted run started at 10:56Z.
  - Ruled (D63): a window keeps its active look while the launcher or another shell piece has the keyboard, as on macOS with Spotlight. Its open menus still close. Now said in overlays.md and changes.md.
  - Remote job 20261223-105551-4f4d stopped before it gave a result. The short one, 20261223-105655-e5c7, runs only the check with main's backend, where it must fail. The hosted run judges the build with the patch.
- 2026-12-23T11:15Z Remote job 20261223-105655-e5c7 gave no verdict: my script took main's four backend files from an older main than the branch stands on, so they did not compile. It names the base now. Queued again as 20261223-111448-faf3.
- 2026-12-23T11:23Z Remote job 20261223-111448-faf3, the new check with main's backend, fails where it must: a window that opens behind another has the active look (behind, behind-comes-forward), and so does the window whose menu lost the keyboard (menu-taken), on sway and under our compositor.
  - Its other lines pass there (front, menu-held).
  - The build with the patch is judged by the hosted run on kit/t593-pinned.
- 2026-12-23T11:26Z Hosted run 51314909495 (kit/t593-pinned, c37c0eb97): everything passes on arm64 and macOS but one line, active.sway.front. A window that opened in front on sway was told inactive, then active, and was drawn inactive for a moment.
  - It is the patch's fault: it told 'inactive' at the first frame's callback, and in that run sway sent the callback before the activated state.
  - Fixed in 440c39569: at that callback the patch asks the display server for an answer (wl_display.sync) and waits for it, since anything already owed comes before.
  - Not compiled yet. A remote job will open the window 80 times on sway with the old patch and with the new one.
- 2026-12-23T11:46Z The fix is run and passes: remote job 20261223-113018-30fd on 440c39569.
  - Corrected: the fault was no rare race. With the patch as pinned, 80 of 80 windows opened in front on sway were told inactive first, since sway always sends the first frame's callback before the activated state.
  - With the fix 0 of 80. The part active-look passes twice, 10 lines each, on sway and under our compositor; the parts beside it give 118 PASS and no failure.
  - Head 9aa888f03 with main merged in (conflicts in two documents only). The merged code is not compiled yet.
  - Waiting for the coordinator's new pin and its hosted run.
- 2026-12-23T12:02Z The corrected patch is on the fork's work branch window-activated-2 (ee439e169). It goes into one pin with T668, T684 and T766, so that the renderer moves once; one hosted run judges all four (#5454).
- 2026-12-23T13:42Z Nothing is left to do on the branch (9aa888f03). It waits for the renderer's one pin shared with T668, T684 and T766, and for that hosted run, which would also be the first to compile it with today's main.
- 2026-12-23T13:42Z Main merged in again: 697f1f718, [skip ci]. T511's first step had landed, and the branch no longer merged by itself (changes.md and the backend's lib.rs; both sides kept).
  - By T511's document a new window without a token still takes the keyboard, so what the check expects holds. Its second step will change that.
  - Not compiled since the merge; the shared pin's run would be the first.
- 2026-12-23T15:24Z Nothing changed: it is done on its branch and waits for the shared renderer pin, which now has every part it waited for from my side (T624's head went to the coordinator).
- 2026-12-23T16:32Z checked: The patch on the fork, with its row among the carried patches and a check that fails without it: a window whose popup was dismissed by another client taking the keyboard draws inactive, with no timer
- 2026-12-23T16:32Z checked: The backend's own rule for a popup holding the keyboard is removed; held keys and the caret still follow the keyboard
- 2026-12-23T16:32Z checked: Checked under our compositor and under the second compositor the checks use; changes.md says it if an app can notice
- 2026-12-23T16:32Z done

## Result

A window's active look follows its activated state on Wayland. On main with the renderer's pin (46d500b7d); the check passes under our compositor and under a second one, in kit run 51367326535 on arm64, macOS and x86_64.
