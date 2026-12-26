# Apps design review · 23 December 2026

**T854 and T855.** The most urgent failures hide a decision or make two different files look the same. Reproduce these with real amounts of content before judging a layout from its default example.

We compared the 16 Apps tasks with previews at the start of this review against their threads and the working code at `7f7917597`. The independent Files review covered 85 drawings and animation frames across 17 entries on ten of those tasks. Store had a separate second reading. The evidence includes compact windows, both appearances, error states and generated stress cases. These offscreen observations establish what was drawn. Native focus and a clean install still need separate checks.

## Fix first

| Where | Reproduction and impact | Action |
| --- | --- | --- |
| Open With · T644 | At 680 × 360, six viewers clip Cancel and Open Once. Nine hide both. The branch and current Kit produce the same result. | Kit T860 keeps the title and actions visible and scrolls the choices. Check arrows, Tab, Shift+Tab and long labels. Recheck Default App Unavailable, No Other App, App Failed to Start, Only One Viewer and Can’t Read Preferences. |
| Copy and move · T797 | Four rows show useful speeds. With six at 980 × 600 the window hides Keep Both and Skip. A person can see that work is waiting without being able to resolve it. | T856 keeps the decision reachable as the list grows. Restore collapsed work when the last browser closes. Check one queue across pop-outs, finalization without a rate, explicit Quit and cancellation. |
| Browse Home · T484 | At 680 × 360 three items show identical shortened names and the same Kind, even on selection. Empty and failed reads share faint styling. Measured contrast was 2.12 to 1 in light and 2.54 to 1 in dark. | The T866 preview distinguishes a failed read, an empty folder and a search with no matches. Retry uses the original path. The accessible tree keeps the full names, but the visible endings still need Kit T861. T862 and T871 cover contrast and keeping headers and focus during recovery. |
| Folder Views · T775 | The ordered grid reflows from five to three across. The selected PDF in Large Icons loses its extension. Columns can expose the full name. | Apply the shared name treatment across List, Large Icons and Columns. Keep the grid ordered. Check selection by keyboard down a deep path, then switch views and return (T776, T779). |

**Files follow-up (T994).** In a 680 × 360 window the shared table kept Name and Kind above the empty folder and above Go Up and Retry after a failed read. Cutting the middle of the name left all three endings visible, including the selected one. The examples ended in `rev 01.pdf`, `rev 02.docx` and `rev 02.pdf`. The toolbar count and Favorites heading were still faint in both themes (T862).

The offscreen comparison used Kit 171946f81 and its matching renderer. The combined design also passed a type check on d4b69b9f6. The registered T866 preview still shows the earlier design. Check the newer Kit and canvas together before updating it.

## Compatibility with Kit on 23 December

T997 compared all 18 registered previews, including recovery and the resizable sidebar, with Kit at `b7b300fd6`. The style check reported no warnings or errors on 335 inputs, counting repeated files across branches. None used the removed window minimum option or the previous player property. This was a source review. The registered designs still need checks with their integrated controls.

| Where | What needs to work when the designs come together |
| --- | --- |
| Files and Open With · T644 | Table can select a row and invoke Open in the same call. The draft checks the previous selection and can ignore the newly requested file. Keep the exact invoked name and folder until selection matches. Drop an obsolete request. |
| Rename and Browse Home · T634, T1001 | The pointer path checks for a pending edit. The accessible action can still select and invoke a row. Kit needs to check the edit guard and which selectable rows should offer Open. |
| Open and Save · T659, T943 | With the table focused, the default action should enter a selected folder. Save currently submits the name and Attach disables itself. Keep filename submission separate from entering a folder. |
| Files controls · T771, T775, T797, T875 | The four previews depend on separate work for a selectable absent app, the icon grid, the progress bar and the split view. Check T772, T777, T804 and T822 before moving them to a newer Kit. |
| Preview · T643, T910 | Leave comparison spacing in the sample. Use the agreed T667 title spacing and keep the 500 × 320 minimum in the packaged app. |
| Store and Storage · T508, T802 | Connect the Store’s Back button to actual history and the shared command. Settings owns Back on the Storage page. Setup’s previous step is a separate action. |

T1204 checked all 18 registered examples against Kit’s picture and Edit changes. In Quick Look the T650 comparison holds the previous name and picture together until the next result arrives. Kit T1146 can hold an image it decodes itself. Files supplies decoded pixels, so keep the explicit handoff in T650. If Open stays, it must open the item on screen (T1189). The shared reader in the integration branch still switches immediately when the item changes.

Select All stays in the field while someone types, even when the field is empty. The table’s own menu can still select rows. When adding an Edit menu, declare each command in the window’s shortcuts so it works from both the keyboard and the menu (T1094).

## Check the purpose of each screen

| Entry | What the review found | Next check |
| --- | --- | --- |
| App catalog · T508 | A 248-point sidebar for three items took 39% of a 640-point window. The original opened on technical details. The revised sample shows Discover, eight categories, 4,901 listings, app pages, Library and Updates. The second reading caught missing collection labels and a faint action. Both are corrected in the drawing. | All Apps now sorts by name. In the revised preview, opening an app from the 613 audio results and going Back restored the same query and rows. Check real keyboard focus and long result sets. T851 simulates installing. A request grants no permission. |
| Choose apps · T497 | Calendar and Mail choices demonstrate resumption but give no sense of setting up a computer. The revised Welcome uses the lock screen’s gold Sand scene. It leads from accessibility and offline setup through the first account, recovery and personal choices to a sample desktop. | T864 asks where sign-in belongs. The new preview uses invented choices and resets on close. A longer recovery confirmation was cut off at 760 × 560. Check wrapping and focus with Kit T870 before testing translated instructions. |
| Local library · T496 | The body looks like a short form. About 220 points lie unused below it at 860 × 550. The 228-point list uses 38% of the width at 600 × 390. | Let the editor use the page, distinguish the title, and compare a narrow library, a long draft, an empty library and a failed save. Check keyboard creation and recovery after relaunch. |
| Running apps · T506 | Two short notes were 342 pixels apart. The revised centered footer fits at 640 × 460 and 480 × 280. Sorting and search remain available. | Check longer translations and live readings, including an unknown counter and an app exiting during selection. T788 and T853 cover session data and delivery. |
| Storage · T802 | The registered second iteration labels the 314 GB account and 512 GB disk separately. The earlier unlabeled chart is obsolete. Storage with account totals and Storage with missing figures distinguish other users and unknown sizes. File paths disambiguate two movies with the same name. | Keep retained data separate from estimates and avoid double counting shared files. T805 covers who may see per-account totals. Check the actual service response in T803 and calculation in T813. |
| Preview · T643 | View an image, View a small image and Read a PDF give content priority. Compare title spacing and Compare 100% at 2× make the scale choice visible. The page and zoom subtitle is faint. Switch documents models a change of file. | T862 covers contrast. Check actual display scale, resizing and changing documents with the viewer on T849 and T865. A simulated 2× comparison cannot establish behavior on a second display. |

## What changed during the review

The second iterations of Store (T508), Task Manager (T506) and Onboarding (T497) are available through **Open Preview** in their tasks. These are local designs awaiting review. Only the review and the task records have landed for those iterations.

The second transfer preview (T797, T856) keeps Skip and Keep Both in view at 680 × 360 with six transfers. Next switches between the two conflicts. Details shows both complete filenames and sizes when the row is too short. Closing the sample browser keeps detached transfers visible and reopens collapsed work in a locked window. Kit T858 covers the real window controls.

The Notes error sample always failed, including after Retry. The new sample in T496 refuses one update so the existing controller can retry the draft. The list now takes 30% of the narrow window and can be hidden. Long notes use the available height. Kit T791 covers the remaining space under short notes, title styling and restoring the caret.

## Keep these details when joining the Files designs

| Entry | Finding and follow-up |
| --- | --- |
| Image thumbnails · T524 | Keep the compact rows and generic fallback on decode failure. A very wide panorama is a sliver at 1×. Compare real pictures and the selected edge in T642. |
| New folder and rename · T634 | Preserve inline editing and stem selection. The Projects conflict appears twelve rows below the field. Try the warning beside the field. Recheck Up and Down after a rename changes the sort order. |
| Quick Look · T650 | The picture and title read clearly. A 500 × 350 parent leaves fragments of the browser toolbar behind the panel. Check filled frames during motion, repeated Space, Escape, rapid selection and focus return on the actual overlay before changing timing. |
| Browse Home and After changing the Downloads folder · T658 | The earlier label hid the location of Incoming. The revised sample shows Work/Incoming for new downloads and Downloads for earlier files. The example supplies this history explicitly. A folder name alone cannot establish it. |
| Attach a Picture and Save a Picture · T659 | The original examples opened Documents with a custom Downloads shortcut. Both now open ordinary Downloads. Selecting 01 Dawn.svg for Quick Look leaves Cover.svg in Save As. Check Quick Look dismissal, Cancel on replacement and the result of a refused write. |
| Apps · T771 | The fourth preview leads with Keep or Delete, makes Cancel the default and distinguishes an unknown size from no saved data. A simulated Mail removal leaves 286 MB after deletion fails. The row remains selected and a separate confirmation is required to delete the retained data. Changing the selection or replacing the installation dismisses the earlier question. Check these cases against the real inventory before enabling removal (T836, T770). |

## What was working at the review point

- **Files** had a working read-only browser, shared folder listings, history, search, sort and SQLite window records. The earlier empty first frame in T589 was resolved in T703 on headless arm64 Linux, with correct rows on 24 cold starts and 24 reopens. This leaves real desktop launch latency and selection after replacement to check. A controller or a passing file operation in isolation does not put that action in the window.
- **Preview** had a document source and cancellable reader. The package trial in T702 checked inputs only. T849 adds a viewer on a branch. The first launch, actual resize and installed image or PDF handoff still need verification.
- **Settings** had a provider and disposable package trial (T489, T491). The battery controller trial (T498) used generated updates. The Settings layout belongs to Kit T372. No physical battery or live account integration was established by these trials.
- **Other designs** used branches and generated data. Local persistence in the Notes and Onboarding samples is separate from their resettable previews. The Store and Task Manager screens do not establish a live installer or session feed. Earlier work on adapters, recovery, package delivery and app boundaries is covered by the [Apps plan](apps-plan.md), T387, T717 and T718. No additional Apps window was found for those contracts.

Follow the linked tasks through design approval and installed checks. The product decisions remain in the linked specs.
