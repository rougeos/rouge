# @rouge-kit/system

System values for a TSX app: the battery today, the sound output next. Each is a typed source,
read with `useSystemValue` in a controller hook of the app's own (D209,
[docs/app-structure.md](../../docs/app-structure.md)), so a canvas entry fakes the controller and
shows the screen in any state with no service running. The design is D228; the study is
[docs/proposals/system-values.md](../../docs/proposals/system-values.md).

```ts
// src/useBatteryStatus.ts
import { controller } from "@rouge-kit/react";
import { power, useSystemValue } from "@rouge-kit/system";

export interface BatteryStatusController {
  readonly status: "unknown" | "noService" | "noBattery" | "battery";
  readonly level: number | undefined;
}

export const useBatteryStatus = controller(function useBatteryStatus(): BatteryStatusController {
  const battery = useSystemValue(power.battery);
  if (battery.kind !== "value") {
    return { status: battery.kind, level: undefined };
  }
  return battery.value.isPresent
    ? { status: "battery", level: battery.value.percentage }
    : { status: "noBattery", level: undefined };
});
```

## What a value is

`useSystemValue(source)` gives one of three:

- `{ kind: "unknown" }`: not known yet (before the first answer, and while its helper is away);
- `{ kind: "noService" }`: there is no service to ask (none running, or the app cannot reach the
  system bus, as in a sandbox);
- `{ kind: "value", value }`: the source's value, the same object until it changes.

Within a value, a field the service does not know is `undefined`, never 0.

## The sources

### `power.battery`

The machine's battery, as the power service sums it up (`Battery`):

| Field | |
| --- | --- |
| `isPresent` | false on a machine with no battery. The service runs and says so: not `noService` |
| `percentage` | 0 to 100 |
| `state` | `charging`, `discharging`, `empty`, `full`, `notCharging` (on power, not charging: a charge limit) |
| `timeToEmpty`, `timeToFull` | seconds |
| `health` | the battery's capacity now against its design, 0 to 100, where the hardware says it |
| `chargeCycles` | where the hardware says it |

A change shows at once: nothing is polled.

## What runs

The values come from the framework's helper, `kit-system` ([kit/system](../../system/README.md)),
one process per family (`power`), started at the family's first watch and ended after its last.
An app that reads no source starts nothing and loads nothing more. A helper that ends shows its
values as unknown, and is started again after a pause.

The helper is found through `KIT_SYSTEM_HELPER`, else beside the framework's native module, else
in a checkout's `kit/system/target/release`. Not found, the values stay unknown, and the app's
standard error says why, once.

## Checks

`npm test -w @rouge-kit/system`: first the package's typecheck (the node tests run with type
stripping, which checks no type), then the helper's processes as the package runs them, with a stand-in
helper (`test/fakeHelper.mjs`), and the values read from its lines. The helper with an app's side
(Node with this package, its wakeups at rest) is checked by `kit/system/tests/power.py`.
