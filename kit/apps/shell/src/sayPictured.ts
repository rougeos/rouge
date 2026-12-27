// Which apps' windows may be pictured, said to the compositor as it changes (T426;
// docs/proposals/hidden-from-captures.md, "Which apps have no kept picture"). Nothing is decided here:
// the helper reads it from the launcher files and our list. The compositor pictures nobody of whom it
// was told nothing, and forgets what the program before this one said.
import type { SystemValue } from "@rouge-kit/system";

/** Takes each value of the apps that may be pictured, and says what is new in it. */
export function sayPictured(say: (ids: readonly string[], isOn: boolean) => void): (apps: SystemValue<ReadonlySet<string>>) => void {
  let said: ReadonlySet<string> = new Set();
  return (apps) => {
    // Not known, as the helper is started again: what was said holds until it is known better.
    if (apps.kind !== "value") {
      return;
    }
    const off = [...said].filter((id) => !apps.value.has(id));
    const on = [...apps.value].filter((id) => !said.has(id));
    said = apps.value;
    if (off.length > 0) {
      say(off, false);
    }
    if (on.length > 0) {
      say(on, true);
    }
  };
}
