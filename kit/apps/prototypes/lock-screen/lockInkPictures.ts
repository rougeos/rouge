// What is under each of the lock screen's texts over each picture drawn here (lockLivePicture.tsx), veiled,
// on a screen of 1280x800: worked out once from renders of the pictures alone, as a real screen would when
// its picture is chosen (lockInk.ts). The gold is not here: over it the texts are drawn as shipped.
import type { InkText, Under } from "@rouge-kit/lock-look";
import type { LivePicture } from "./lockLivePicture.tsx";

export const UNDER: Readonly<Record<Exclude<LivePicture, "gold">, Readonly<Record<InkText, Under>>>> = {
  white: { clock: { low: 0.445, high: 0.445 }, date: { low: 0.445, high: 0.445 }, name: { low: 0.445, high: 0.445 }, line: { low: 0.445, high: 0.445 } },
  black: { clock: { low: 0.000, high: 0.000 }, date: { low: 0.000, high: 0.000 }, name: { low: 0.000, high: 0.000 }, line: { low: 0.000, high: 0.000 } },
  gray: { clock: { low: 0.100, high: 0.100 }, date: { low: 0.100, high: 0.100 }, name: { low: 0.100, high: 0.100 }, line: { low: 0.100, high: 0.100 } },
  colorful: { clock: { low: 0.081, high: 0.263 }, date: { low: 0.081, high: 0.081 }, name: { low: 0.134, high: 0.238 }, line: { low: 0.134, high: 0.238 } },
  busy: { clock: { low: 0.004, high: 0.445 }, date: { low: 0.004, high: 0.445 }, name: { low: 0.004, high: 0.445 }, line: { low: 0.004, high: 0.445 } },
  split: { clock: { low: 0.399, high: 0.399 }, date: { low: 0.399, high: 0.399 }, name: { low: 0.009, high: 0.009 }, line: { low: 0.009, high: 0.009 } },
};
