// The pictures drawn for the lock screen's looks (lockLivePicture.tsx), as the entries' controls call them,
// in the order they are shown: the hard ones for white text first.
import type { LivePicture } from "./lockLivePicture.tsx";

export const PICTURE_NAMES: Readonly<Record<LivePicture, string>> = {
  white: "White",
  split: "Bright top, dark bottom",
  busy: "Busy tiles",
  colorful: "Colorful circles",
  gray: "Gray",
  black: "Black",
  gold: "Gold lock scene",
};

export const SHOWN_PICTURES = Object.keys(PICTURE_NAMES) as readonly LivePicture[];

export const pictureNamed = (name: string): LivePicture => SHOWN_PICTURES.find(p => PICTURE_NAMES[p] === name) ?? "gold";
