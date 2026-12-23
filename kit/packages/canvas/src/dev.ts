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

/** Dev-only trial (T131), on its branch only: not to land as it is. The emoji fonts this process
 *  was started with (`KIT_DEV_EMOJI_FONTS`), which of them the renderer loaded, and which is in
 *  use; undefined where the module predates it. */
export interface EmojiFonts {
  readonly chosen: string | undefined;
  readonly fonts: readonly { readonly label: string; readonly isLoaded: boolean; readonly bytes: number; readonly reason: string | undefined }[];
}

export function emojiFonts(): EmojiFonts | undefined {
  const json = loadHost().devEmojiFonts?.();
  if (json === undefined) {
    return undefined;
  }
  const v = JSON.parse(json) as { chosen: string | null; fonts: { label: string; isLoaded: boolean; bytes: number; reason: string | null }[] };
  return { chosen: v.chosen ?? undefined, fonts: v.fonts.map((f) => ({ label: f.label, isLoaded: f.isLoaded, bytes: f.bytes, reason: f.reason ?? undefined })) };
}

/** Dev-only trial (T131), as `emojiFonts`: the emoji font in use, by its label. */
export function setEmojiFont(label: string) {
  loadHost().devEmojiFont?.(label);
}
