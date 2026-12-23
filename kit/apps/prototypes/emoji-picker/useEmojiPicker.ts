// The emoji picker's controller (T616; kit/docs/app-structure.md): the catalog in the person's
// language, what they use most, their skin tones, and an insert. What the picker keeps is in its
// database, so that it comes back as it was (D501): every use (how often, how lately), the
// default skin tone and the tone chosen for each emoji. Where the emoji goes is the writer the
// root gives (`onInsert`): in the system, the compositor's insert into the focused field.
import { useEffect, useMemo, useState } from "react";
import { getDb, useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import type { Emoji, Tone } from "./emoji.ts";
import { keepPlaces } from "./places.ts";
import { COLUMNS } from "./rows.ts";
import { SAMPLE } from "./sample.ts";

//
// Types.
//

export interface EmojiPickerController {
  /** Every emoji, in the catalog's order. */
  readonly catalog: readonly Emoji[];
  /** The emoji used most (recent uses count for more), each in the place it had (places.ts). As
   *  the picker opened: an insert moves nothing while it is open. */
  readonly frequent: readonly Emoji[];
  /** How much each emoji has been used, by its text, as the search orders equals; as the picker
   *  opened too, so that an insert does not reorder the results under the pointer. */
  readonly uses: ReadonlyMap<string, number>;
  readonly defaultTone: Tone;
  /** The tone last chosen for an emoji, by its text, where one was. */
  readonly tones: ReadonlyMap<string, Tone>;
  /** Records the use, and the tone when one was chosen for this emoji (from its variants), and
   *  inserts `text`: the emoji as drawn, in its tone. */
  readonly insert: (emoji: Emoji, text: string, chosenTone: Tone | undefined) => void;
  readonly setDefaultTone: (tone: Tone) => void;
}

interface UseRow {
  readonly text: string;
  readonly count: number;
  readonly lastUsed: number;
}

/** What the picker opened with. */
interface Opened {
  readonly frequent: readonly Emoji[];
  readonly uses: ReadonlyMap<string, number>;
}

//
// Constants.
//

/** The tables the picker keeps. Its own, in its folder; nothing else reads them. */
export const SCHEMA = `
  CREATE TABLE IF NOT EXISTS emoji_uses (text TEXT PRIMARY KEY, count INTEGER NOT NULL, last_used INTEGER NOT NULL);
  CREATE TABLE IF NOT EXISTS emoji_places (place INTEGER PRIMARY KEY, text TEXT NOT NULL);
  CREATE TABLE IF NOT EXISTS emoji_tones (text TEXT PRIMARY KEY, tone INTEGER NOT NULL);
  CREATE TABLE IF NOT EXISTS emoji_settings (id INTEGER PRIMARY KEY CHECK (id = 1), default_tone INTEGER NOT NULL);`;

/** The frequently used emoji shown: two rows. */
const FREQUENT = 2 * COLUMNS;

/** A use counts half as much after two weeks. */
const HALF_LIFE_MS = 14 * 24 * 3600 * 1000;

//
// Controller.
//

export const useEmojiPicker = controller(function useEmojiPicker(onInsert: (text: string) => void): EmojiPickerController {
  const useRows = useLiveQuery<UseRow>("SELECT text, count, last_used AS lastUsed FROM emoji_uses", [], ["emoji_uses"]);
  const toneRows = useLiveQuery<{ text: string; tone: Tone }>("SELECT text, tone FROM emoji_tones", [], ["emoji_tones"]);
  const [settings] = useLiveQuery<{ defaultTone: Tone }>("SELECT default_tone AS defaultTone FROM emoji_settings WHERE id = 1", [], ["emoji_settings"]);

  const placeRows = useLiveQuery<{ text: string }>("SELECT text FROM emoji_places ORDER BY place", [], ["emoji_places"]);

  // Worked out once, as the picker opens. The weight of a use falls with its age, measured from
  // the latest use, so that a picker left alone for a month opens on the same favorites.
  const [opened] = useState<Opened>(() => {
    const latest = Math.max(0, ...useRows.map((r) => r.lastUsed));
    const byText = new Map(SAMPLE.map((e) => [e.text, e]));
    const scored = useRows
      .filter((r) => byText.has(r.text))
      .map((r) => ({ text: r.text, score: r.count * 0.5 ** ((latest - r.lastUsed) / HALF_LIFE_MS) }))
      .sort((a, b) => b.score - a.score);
    const places = keepPlaces(placeRows.map((r) => r.text), scored.map((s) => s.text), FREQUENT);
    return {
      frequent: places.map((text) => byText.get(text)).filter((e): e is Emoji => e !== undefined),
      uses: new Map(scored.map((s) => [s.text, s.score])),
    };
  });
  useEffect(() => {
    const db = getDb();
    db.transaction(() => {
      db.run("DELETE FROM emoji_places", [], ["emoji_places"]);
      opened.frequent.forEach((e, place) => db.run("INSERT INTO emoji_places (place, text) VALUES (?, ?)", [place, e.text], ["emoji_places"]));
    });
  }, []);
  const tones = useMemo(() => new Map(toneRows.map((r) => [r.text, r.tone])), [toneRows]);

  const insert = (emoji: Emoji, text: string, chosenTone: Tone | undefined) => {
    const db = getDb();
    db.run(
      "INSERT INTO emoji_uses (text, count, last_used) VALUES (?, 1, ?) ON CONFLICT(text) DO UPDATE SET count = count + 1, last_used = excluded.last_used",
      [emoji.text, Date.now()],
      ["emoji_uses"],
    );
    if (chosenTone !== undefined) {
      db.run("INSERT INTO emoji_tones (text, tone) VALUES (?, ?) ON CONFLICT(text) DO UPDATE SET tone = excluded.tone", [emoji.text, chosenTone], ["emoji_tones"]);
    }
    onInsert(text);
  };
  const setDefaultTone = (tone: Tone) => {
    getDb().run("INSERT INTO emoji_settings (id, default_tone) VALUES (1, ?) ON CONFLICT(id) DO UPDATE SET default_tone = excluded.default_tone", [tone], ["emoji_settings"]);
  };

  return { catalog: SAMPLE, ...opened, defaultTone: settings?.defaultTone ?? 0, tones, insert, setDefaultTone };
});
