// Dev settings the canvas sets for the whole process, so that the owner can compare choices that
// are not yet made. Not an interface to write an app against: each is removed, or becomes a
// system setting, once the owner has chosen.
import { loadHost } from "@rouge-kit/react/platform";

/** The autocorrect rule's form (T343, D216): as measured (the default), with common slips (a
 *  swap or a doubled letter) or with common typos too. No effect where the module predates it. */
export type AutocorrectVariant = "measured" | "common-slips" | "common-typos";

export function setAutocorrectVariant(variant: AutocorrectVariant) {
  loadHost().devAutocorrectVariant?.(variant);
}

/** Where the platform's checker cannot be asked which words it accepts (macOS), the English word
 *  list stands in for the dictionary while on, so that the rule can be tried by typing. Never on our
 *  OS, whose dictionary is real. */
export function setAutocorrectStandIn(isOn: boolean) {
  loadHost().devAutocorrectStandIn?.(isOn);
}
