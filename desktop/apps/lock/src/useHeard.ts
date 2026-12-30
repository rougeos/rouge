// What a person who cannot see hears on these screens (T2610). Which control has the keys is only drawn here
// (the compositor has the keys), so each part of a screen says in words what there is to hear, and heard.tsx
// tells it. Here that is the accessibility bus; where no screen reader runs (D478) the voice takes it from
// the same place.
//
// Other programs of the same person can read the bus: nothing of what is typed, not how much of it, and not
// that a key was typed, ever goes through here. The voice may say that, and takes it from the lock's state.
import { createContext, useContext, useEffect } from "react";
import { t, type Text } from "@rouge-kit/intl";

//
// Constants.
//

export const Telling = createContext<(sentence: string) => void>(() => {});

//
// Words.
//

/** What sight gets from a control's shape, or from the check beside an entry. */
export const asButton = (label: Text): Text => t`${label}, button`;
export const asMenu = (label: Text): Text => t`${label}, menu`;
export const asSelected = (label: Text): Text => t`${label}, selected`;

//
// Controller.
//

/** Tells these sentences together, as they come and each time one of them changes. None: nothing to hear,
 *  and what was said before is said again once it comes back. */
export function useHeard(...sentences: readonly (Text | undefined)[]): void {
  const tell = useContext(Telling);
  const all = sentences.filter(Boolean).join("\n");

  useEffect(() => {
    if (all) {
      tell(all);
    }
  }, [all]);
}
