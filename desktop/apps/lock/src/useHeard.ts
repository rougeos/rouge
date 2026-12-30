// What a person who cannot see hears on these screens (T2610). Which control has the keys is only drawn here
// (the compositor has the keys), so each part of a screen says in words what there is to hear, and heard.tsx
// tells it: to the accessibility bus, and on the locked screen and the sign-in screen, where no screen reader
// runs (D478), to the compositor, which has it said.
//
// Other programs of the same person can read the bus and use the voice: nothing of what is typed, not how much
// of it, and not that a key was typed, ever goes through here. The compositor makes the marks of typing itself.
import { createContext, useContext, useEffect } from "react";
import { t, type Text } from "@rouge-kit/intl";

//
// Constants.
//

export const Telling = createContext<{ readonly tell: (sentence: string) => void; readonly again: number }>({ tell: () => {}, again: 0 });

//
// Words.
//

/** The sentences as one text for the voice, each with its end, so that it pauses between them. */
export const asSpoken = (sentences: readonly string[]): string =>
  sentences.flatMap(s => s.split("\n")).map(s => (/[.!?…:。！？：]["”’»」』]?$/.test(s) ? s : `${s}.`)).join(" ");

/** What sight gets from a control's shape, or from the check beside an entry. */
export const asButton = (label: Text): Text => t`${label}, button`;
export const asMenu = (label: Text): Text => t`${label}, menu`;
export const asSelected = (label: Text): Text => t`${label}, selected`;

//
// Controller.
//

/** Tells these sentences together, as they come and each time one of them changes; and once more as `again`
 *  moves, as the screen reader comes on. None: nothing to hear, and what was said before is said again once it
 *  comes back. */
export function useHeard(...sentences: readonly (Text | undefined)[]): void {
  const { tell, again } = useContext(Telling);
  const all = sentences.filter(Boolean).join("\n");

  useEffect(() => {
    if (all) {
      tell(all);
    }
  }, [all, again]);
}
