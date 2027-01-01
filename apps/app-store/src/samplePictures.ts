// Pictures of made-up apps for the canvas: windows drawn with our own library, none of another maker's app.
import list from "./samplePictures/list.b64.txt?raw";
import note from "./samplePictures/note.b64.txt?raw";
import notes from "./samplePictures/notes.b64.txt?raw";
import orion from "./samplePictures/orion.b64.txt?raw";
import papers from "./samplePictures/papers.b64.txt?raw";
import saturn from "./samplePictures/saturn.b64.txt?raw";
import small from "./samplePictures/small.b64.txt?raw";
import tonight from "./samplePictures/tonight.b64.txt?raw";
import type { AppPicture } from "./appDetails.ts";

const picture = (text: string, width: number, height: number, caption: string): AppPicture =>
  ({ source: { bytes: new Uint8Array(Buffer.from(text, "base64")) }, width, height, caption });

export const STAR_PICTURES: readonly AppPicture[] = [
  picture(orion, 1280, 800, "Find a star by its name"),
  picture(saturn, 1280, 800, "Look at a planet up close"),
  picture(tonight, 1280, 800, "See what is worth a look tonight"),
  picture(list, 1280, 800, "Keep a list for the next clear night"),
  picture(small, 860, 1200, "The map in a small window"),
];

export const NOTE_PICTURES: readonly AppPicture[] = [
  picture(notes, 1280, 818, "All notes in one list"),
  picture(note, 1280, 818, "A long note at night"),
];

export const PAPER_PICTURES: readonly AppPicture[] = [
  picture(papers, 1280, 800, "Every source of a manuscript in one table"),
];
