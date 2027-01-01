// What a person reads for an environment's color (T2952): the color picker of Settings and whatever
// else says it take their words from here. "Default" for none, and for a word that is not one of the
// eight.
import { select, t, type Text } from "@rouge-kit/intl";

export function environmentColorName(color: string | undefined): Text {
  const word = color ?? "other";

  return t`${select(word, {
    red: "Red",
    orange: "Orange",
    yellow: "Yellow",
    green: "Green",
    teal: "Teal",
    blue: "Blue",
    purple: "Purple",
    pink: "Pink",
    other: "Default",
  })}`;
}
