// The emoji fonts this process was started with and the one in use: the controller of the
// emoji trial (T131), a dev-only trial on its branch, not to land as it is. The fonts are files
// outside the repository, named by KIT_DEV_EMOJI_FONTS when the canvas starts; the renderer
// registers each under a family of its own, and the switch makes one the emoji family.
import { useState } from "react";
import { controller } from "@rouge-kit/react";
import { emojiFonts, setEmojiFont, type EmojiFonts } from "@rouge-kit/canvas";

/** The choice that names no font, so that each font role draws its own (useFieldSizes.ts). */
export const BY_ROLE = "By role";

export interface EmojiFontsController {
  /** The fonts to choose from; undefined where the native module predates the trial. */
  readonly given: EmojiFonts["fonts"] | undefined;
  readonly chosen: string | undefined;
  readonly choose: (label: string) => void;
}

export const useEmojiFonts = controller(function useEmojiFonts(): EmojiFontsController {
  const [given] = useState(emojiFonts);
  const [chosen, setChosen] = useState(given?.chosen);
  const choose = (label: string) => {
    setEmojiFont(label);
    setChosen(label);
  };
  return { given: given?.fonts.filter((f) => f.label !== BY_ROLE), chosen, choose };
});
