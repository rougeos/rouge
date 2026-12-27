// Made-up apps for each case the dialog meets (T1734). The shape follows what the base's service is
// to tell (T1733): who publishes, whether that is confirmed, the permissions with the app's reasons.
import type { Word } from "./strings.ts";

export interface AskedPermission {
  readonly word: Word;
  /** The app's own words, at most 120 characters. */
  readonly reason: string | undefined;
}

export type CaseId = "confirmed" | "unnamed" | "unconfirmed" | "nothing" | "update" | "long" | "german" | "failing" | "later";

export interface FirstCase {
  readonly name: string;
  /** Shown when the name is only the app's own claim. */
  readonly claimedId: string | undefined;
  readonly tile: "paper" | "recorder" | "tide" | "notes";
  readonly isConfirmed: boolean;
  /** What the source confirmed the publisher by; some confirmed apps have none. */
  readonly publisher: string | undefined;
  readonly kind: "first" | "update";
  readonly permissions: readonly AskedPermission[];
}

/** The switches' one order, whatever the app declares. */
export const ORDER: readonly Word[] = ["files", "camera", "microphone", "location", "notifications"];

/** These start off even for a confirmed publisher (D443). */
export const ALWAYS_OFF: readonly Word[] = ["camera", "microphone", "location"];

const PAPERKITE: FirstCase = {
  name: "Paperkite",
  claimedId: undefined,
  tile: "paper",
  isConfirmed: true,
  publisher: "paperkite.example",
  kind: "first",
  permissions: [
    { word: "files", reason: undefined },
    { word: "camera", reason: "To scan a page into a note" },
    { word: "microphone", reason: "To record a voice note" },
    { word: "notifications", reason: undefined },
  ],
};

const EVERYTHING = (name: string, reason: string, second: string): FirstCase => ({
  name,
  claimedId: "org.example.MarginaliaFieldNotesAndSketchbook",
  tile: "notes",
  isConfirmed: false,
  publisher: undefined,
  kind: "first",
  permissions: [
    { word: "files", reason: undefined },
    { word: "camera", reason: second },
    { word: "microphone", reason },
    { word: "location", reason: undefined },
    { word: "notifications", reason: undefined },
  ],
});

export const CASES: Record<CaseId, FirstCase> = {
  confirmed: PAPERKITE,
  unnamed: { ...PAPERKITE, publisher: undefined },
  unconfirmed: {
    name: "Recorder",
    claimedId: "org.example.Recorder",
    tile: "recorder",
    isConfirmed: false,
    publisher: undefined,
    kind: "first",
    permissions: [
      { word: "files", reason: undefined },
      { word: "microphone", reason: "To record voice messages" },
    ],
  },
  nothing: {
    name: "Tidepool",
    claimedId: "org.example.Tidepool",
    tile: "tide",
    isConfirmed: false,
    publisher: undefined,
    kind: "first",
    permissions: [],
  },
  update: { ...PAPERKITE, kind: "update", permissions: [{ word: "files", reason: "To keep your notes as files you can open" }] },
  long: EVERYTHING(
    "Marginalia Field Notes and Sketchbook for Long Expeditions",
    "To record what you hear on a walk, so that you can write it down later at your desk without losing any of the details",
    "To add a photo to a note",
  ),
  german: EVERYTHING(
    "Randbemerkungen Feldnotizbuch",
    "Damit Sie unterwegs festhalten können, was Sie hören, und es später am Schreibtisch in aller Ruhe aufschreiben können.",
    "Um ein Foto in eine Notiz einzufügen",
  ),
  failing: PAPERKITE,
  later: { ...PAPERKITE, permissions: [{ word: "microphone", reason: "To record a voice note" }] },
};
