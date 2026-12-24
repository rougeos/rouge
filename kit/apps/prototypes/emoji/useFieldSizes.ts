// Three emoji sizes in one window (T131), a dev-only trial on its branch, not to land as it is:
// while it is mounted no font is the window's emoji font, so each font role draws emoji with the
// one in its own list (dev/emoji-roles.py makes them). The font chosen before comes back when it
// goes.
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { emojiFonts, setEmojiFont } from "@rouge-kit/canvas";
import { BY_ROLE } from "./useEmojiFonts.ts";

const LABELS = ["3D", "3D old size", BY_ROLE];

export interface FieldSizesController {
  /** The canvas was started with the fonts of the three sizes. */
  readonly isGiven: boolean;
}

export const useFieldSizes = controller(function useFieldSizes(): FieldSizesController {
  const [given] = useState(emojiFonts);
  const isGiven =
    LABELS.every((label) => given?.fonts.some((f) => f.label === label && f.isLoaded)) &&
    (process.env.KIT_FONT_INTERFACE ?? "").includes("emoji-mac-size") &&
    (process.env.KIT_FONT_CODE ?? "").includes("role-old-size");
  const before = given?.chosen;

  useEffect(() => {
    if (!isGiven) {
      return undefined;
    }
    setEmojiFont(BY_ROLE);
    return () => {
      if (before !== undefined) {
        setEmojiFont(before);
      }
    };
  }, [isGiven, before]);

  return { isGiven };
});
