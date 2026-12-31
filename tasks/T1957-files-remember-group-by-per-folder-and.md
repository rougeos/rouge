---
id: T1957
title: Files — Remember Group By per folder and start Applications grouped by status
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-27
updated: 2026-12-31T01:10Z
blocked: Waiting for shared Table headings in T1960 and review of the Applications sample in T771. The folder preference trial remains separate from installed storage.
parent: T771
---

## Goal

Give Files a Group By choice independently of Sort. Start with the Applications preview in T771 and the folder preferences from T637 and T1929.

Owner, 27 December 2026 UTC in T771

“I think the Files app should also support "group by" like finder. And like we do for sort, there's a global default (no grouping) and then the user can override per folder. For the Applications folder we would default override to group by status so that Uninstalled apps are separated at the bottom.”

Keep Installed and Uninstalled distinct without making a separate section for built-in apps. Keep the set of grouping options for ordinary folders open for the design round.

## Done when

- [ ] Show Group By alongside sorting. Start with no grouping except Applications, where Uninstalled follows Installed. Let a person change that folder’s choice and return to the global default.
- [ ] Preserve the folder override across visits and restart. Check two windows, sorting inside groups, search and a change of installation state. Keep another folder with a reused name independent.
- [ ] Review the design with the owner and check the installed Files app on main.

## Log

- 2026-12-27T04:55Z started: Check the folder preference trial against Group By. T771 will use the shared row menu and try the Applications default.
- 2026-12-27T04:56Z T1929 separates each visit from saved folder choices. A sort change in one window must also preserve a newer Group By choice made in another, and vice versa.
  - Files currently exposes installed apps by ID. A missing row alone cannot prove an uninstall. I will use explicit generated statuses and a separate Applications location in the trial.
- 2026-12-27T04:57Z The private model updates just the field the person changed, even from a window holding an older sort or group. Applications stores an explicit None on reset because removing it would restore Status.
  - The first attempt to run the generated example stopped before Node started. The Mac reported memory pressure level 2.
- 2026-12-27T04:58Z The generated trial passed at normal memory pressure. Run bash build/t1957/replay. It uses Files’ name sort and search, generated app statuses and an in-memory round trip for restoration.
  - A kept None A–Z, B kept Status Z–A, and a fresh visit or Back used None Z–A. With search active, installing Mint moved it above the remaining Uninstalled match. System apps stayed with Installed.
  - The simulated rename kept both choices. A new directory under the same name inherited neither. Storage, actual restart, live status changes and the installed window still need checks.
- 2026-12-27T05:00Z Recorded D553. An explicit None in Applications survives a later sort in another window in the trial. Ordinary folder options and the global control remain open.
- 2026-12-27T05:02Z Kit T1960 tracks section headings. In the current T771 sample, the Status column identifies the two groups. A heading cannot be an app row with actions.
- 2026-12-27T05:02Z blocked: Waiting for shared Table headings in T1960 and review of the Applications sample in T771. The folder preference trial remains separate from installed storage.
- 2026-12-27T05:18Z Kit has proposed headings that follow the order Files supplies. A heading must stay out of selection and app actions. I requested a stable group key so translated labels cannot accidentally split or merge groups. T1962 is checking saved settings through a process restart.
- 2026-12-27T05:22Z T1962 verified both edit orders across restarts in a private database. A newly opened window read the latest choice for each field. Existing windows retained their own choices. Refusing a save left both the visit and the preference unchanged. The installed Files app and the headings remain open.
- 2026-12-27T05:51Z Kit has a first preview with headings identified by key and title. I asked for a combined local version because the shared context menu and group headings change the same Table code.
  - The owner’s current sample remains on iteration 7.
- 2026-12-27T05:52Z Kit supplied 305c94736 with headings and row menus. It needs a matching native module and a merge with the T772 dimming change. Keep the current sample available during that work.
- 2026-12-27T05:57Z T771 iteration 8 combines T1960 headings, T1670 row menus and T772 dimming. The choices in this sample last only for the preview. The database checks in T1962 are separate.
- 2026-12-31T01:10Z The owner, 2026-12-30, in Kit T1960
  - “Overall works with 32pt heading.
  - Let's try with smaller text, and let's unify this work with the sidebar heading redesign that we're tracking elsewhere.”
  - Kit is showing the two headings together in T1960. Check the shared heading above Installed and Uninstalled when it lands. The T771 review and installed checks remain open.
