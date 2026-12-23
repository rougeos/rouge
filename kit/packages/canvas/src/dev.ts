// Dev settings the canvas sets for the whole process, so that what a platform lacks can be tried
// there. Not an interface to write an app against: each goes when the platform has its own.
import { loadHost } from "@rouge-kit/react/platform";

/** Where the platform's checker cannot be asked which words it accepts (macOS), the English word
 *  list stands in for the dictionary while on, so that the rule can be tried by typing. Never on our
 *  OS, whose dictionary is real. */
export function setAutocorrectStandIn(isOn: boolean) {
  loadHost().devAutocorrectStandIn?.(isOn);
}
