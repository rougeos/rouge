## 2026-12-31: the battery says whether the computer is on external power (T2846)

- **New:** `power.battery` of `@rouge-kit/system` has `isOnExternalPower` (`undefined` where the computer's adapters
  do not say). It changes at the plug, seconds before `state` does.
- **For apps that draw the battery:** draw `shownBatteryState(battery)` rather than `battery.state`, so that the plug
  shows at once. `state` itself is what the power service says, as before.
