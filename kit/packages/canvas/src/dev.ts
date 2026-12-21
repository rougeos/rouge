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
