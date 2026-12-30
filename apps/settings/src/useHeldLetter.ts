// What a held letter does (D481). Nothing on this computer keeps the choice yet, so Settings offers none:
// the canvas shows the row over a fake of this.
import { controller } from "@rouge-kit/react";

//
// Types.
//

export type HeldLetter = "accents" | "repeat";

export interface HeldLetterController {
  /** Undefined: there is no such choice. */
  readonly value: HeldLetter | undefined;
  readonly onChange: (value: HeldLetter) => void;
}

//
// Controller.
//

export const useHeldLetter = controller(function useHeldLetter(): HeldLetterController {
  return { value: undefined, onChange: () => undefined };
});
