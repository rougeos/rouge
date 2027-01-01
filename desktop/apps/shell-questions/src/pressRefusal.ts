// Why a press on a question is not taken, for the line in the log: the rule of each question is its
// own, and this puts it in words. No app's or environment's name is in them.
import { countsFrom } from "@rouge-kit/components/in-sight";
import type { InputBegan } from "@rouge-kit/react/platform";

export interface PressedCard {
  readonly isSeen: boolean;
  readonly isDrawn: boolean;
  readonly isWaited: boolean;
  readonly isSending: boolean;
}

/** `undefined`: the press is taken. */
export function pressRefusal(card: PressedCard, input: InputBegan | undefined, armedAt: number): string | undefined {
  const { isSeen, isDrawn, isWaited, isSending } = card;
  if (!isSeen) return "the card is not in sight";
  if (!isDrawn) return "the card is not drawn yet";
  if (!isWaited) return "the card has not been in sight long enough";
  if (isSending) return "another press is being answered";
  if (countsFrom(input, armedAt)) return undefined;
  if (!input) return "it has no time";
  return input.isRepeat ? "it is a key that is held" : "it went down before presses counted";
}
