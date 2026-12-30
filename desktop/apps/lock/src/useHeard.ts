// What a person who cannot see hears on these screens (T2610). Which control has the keys is only drawn here
// (the compositor has the keys), so each part of a screen says in words what there is to hear, and heard.tsx
// tells it: to the accessibility bus, and on the locked screen and the sign-in screen, where no screen reader
// runs (D478), to the compositor, which has it said.
//
// Other programs of the same person can read the bus and use the voice: nothing of what is typed, not how much
// of it, and not that a key was typed, ever goes through here. The compositor makes the marks of typing itself.
import { createContext, useContext, useEffect, useRef } from "react";
import { t, type Text } from "@rouge-kit/intl";

//
// Constants.
//

export const Telling = createContext<{
  /** `of`: the number of the state that the sentence was drawn from. */
  readonly tell: (of: number, sentence: string) => void;
  readonly number: number;
  /** Changes as the screen reader comes on. */
  readonly again: number | undefined;
}>({ tell: () => {}, number: 0, again: undefined });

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
  const { tell, number, again } = useContext(Telling);
  const all = sentences.filter(Boolean).join("\n");

  useEffect(() => {
    if (all) {
      tell(number, all);
    }
  }, [all, again]);
}

/** Tells the sentence once for `key`, as it is when it first stands there, however it counts on and however
 *  often it is covered and comes back; and once more as the screen reader comes on, as it is then. No key:
 *  nobody is there, and the next one is told. */
export function useHeardOnce(key: number | undefined, sentence: Text | undefined): void {
  const { tell, number, again } = useContext(Telling);
  const told = useRef<string>(undefined);

  useEffect(() => {
    if (key === undefined) {
      told.current = undefined;
    } else if (sentence !== undefined && told.current !== `${key} ${again}`) {
      told.current = `${key} ${again}`;
      tell(number, String(sentence));
    }
  }, [key, sentence === undefined, again]);
}
