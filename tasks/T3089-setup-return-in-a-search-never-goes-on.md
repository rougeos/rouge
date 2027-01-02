---
id: T3089
title: Setup: Return in a search never goes on with the choice from before
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T04:04Z
parent: T497
---

## Goal

In the setup, a person searches for a city for the time zone or the location, and presses Return with no result picked.

Since desktop 93 (T3071), Return is then the default button's. By reading the code, Continue would be pressed with the zone that was set before, and nobody is told. This was not tried yet.

It is settled before the approved screens replace the stand-in in the image (T2944).

## Done when

- [x] The setup's walk with real keys shows what Return does in both searches with nothing picked
- [x] Return does not go on with another zone or place than the one searched for

## Log

- 2027-01-01T18:31Z started
- 2027-01-01T18:31Z From Kit, read in the code: in the time zone screen the list's chosen row is the old zone, which is not among the results, so the list takes no Return and Continue gets it. Under Privacy the results never have a chosen row, so there too.
  - Kit sees no better place for it in the list: in a file dialog the same behaviour is what a person wants. So it belongs in Setup: Continue is not the default button while the search holds words and none of its results is chosen (setupPanel.tsx, zonePicker.tsx, setupPrivacy.tsx). The pointer can press Continue at any time
- 2027-01-01T18:33Z Apps agent: read the code. Only the time zone search has the fault: since desktop 93 Return in the list with nothing picked is Continue's, with the zone chosen before. In Privacy, Continue is off while a name is typed and no place is chosen, so Return picks the first row there. Added both searches to the setup's keyboard walk; running it before any change.
- 2027-01-01T18:50Z Apps agent: shown with real keys on both compositors (gh-53181257214, arm64). On the joint branch, Return in the zone search's list with nothing picked leaves the zone panel with the old zone; before desktop 93 it picked the first result and stayed. Return in the search field with several results did nothing, before and now. Privacy's place search behaves the same as before. Fix pushed; running it.
- 2027-01-01T19:10Z Apps agent: fixed on kit/t3089-setup-return at 7ef29c33fe. While the zone search holds words and none of its results is picked, Continue is not the default button, so it is also drawn plain then. Green on both processors (gh-53184382500 arm64, gh-53184389669 x86_64): the setup's whole walk on both compositors, the Files Save dialog including Return with a file picked, and default-return. Ready for joining into 94.
- 2027-01-01T19:10Z checked: The setup's walk with real keys shows what Return does in both searches with nothing picked
- 2027-01-01T19:10Z checked: Return does not go on with another zone or place than the one searched for
- 2027-01-01T19:12Z Ready and handed to Kit for desktop 94: 7ef29c33fe. In the search for a time zone Return picks the first result and a second one continues. Until a result is picked, Continue is drawn without the accent colour, as it is not what Return does then.
- 2027-01-01T19:12Z Kit: read at 7ef29c33fe and taken for desktop 94. The keyboard walk of Setup goes into a part of the kit run with it, so that this cannot come back unnoticed
- 2027-01-01T19:12Z Kit has read it and taken it for desktop 94. The setup’s whole walk with real keys becomes part of Kit’s own checks with it, so that this can’t come back unnoticed.
- 2027-01-01T20:44Z Looking into the one red setup-focus.ours.zones-late-moved (arm64 run of desktop 94): reading the code, then a hosted job that repeats the case with a trace.
- 2027-01-01T20:55Z Reproduced the red check on a hosted arm64 runner: 3 of 60 runs with load, 0 of 20 without (gh-53197228618). The trace shows Continue disabled all along, and Tab still gives it the keyboard. So it is a fault of the product, older than desktop 94: by reading, the framework takes the new panel's disabled Continue for the focused button of the panel before (same test id). Proving it next.
- 2027-01-01T21:48Z On main with desktop 94 (8bb87493d5), green on both processors. Open until it has been seen on image 44
- 2027-01-02T02:37Z On the build of 53219419430, x86_64 VM: with nothing picked, Return does not go on, 2 of 2 each with no city found and with many; with one city found the first Return picks it and stays (gh-53235537955).
- 2027-01-02T02:54Z On the build of 53219419430, x86_64 VM (gh-53236839597): with one city found, the first Return picks it; a second and third Return from the search field do not press the highlighted Continue, 2 of 2.
- 2027-01-02T04:04Z done

## Result

With nothing picked, Return in Setup’s searches goes nowhere. Seen on the build of image 45, which is on main (x86_64 virtual machine): gh-53235537955. A second Return after the one city found is picked is T3187, for desktop 98.
