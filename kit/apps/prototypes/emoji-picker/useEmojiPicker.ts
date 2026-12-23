// The emoji picker's controller (T616; kit/docs/app-structure.md): the catalog in the person's
// language, what they use most, their skin tones, and an insert. What the picker keeps is in its
// database, so that it comes back as it was (D501): every use (how often, how lately), the
// default skin tone and the tone chosen for each emoji. Where the emoji goes is the writer the
// root gives (`onInsert`): in the system, the compositor's insert into the focused field.
import { useMemo } from "react";
import { getDb, useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import type { Emoji, Tone } from "./emoji.ts";
import { SAMPLE } from "./sample.ts";

//
// Types.
//

export interface EmojiPickerController {
  /** Every emoji, in the catalog's order. */
  readonly catalog: readonly Emoji[];
  /** The emoji used before, the most used first (recent uses count for more). */
  readonly frequent: readonly Emoji[];
  /** How much each emoji has been used, by its text, as the search orders equals. */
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

//
// Constants.
//

/** The tables the picker keeps. Its own, in its folder; nothing else reads them. */
export const SCHEMA = `
  CREATE TABLE IF NOT EXISTS emoji_uses (text TEXT PRIMARY KEY, count INTEGER NOT NULL, last_used INTEGER NOT NULL);
  CREATE TABLE IF NOT EXISTS emoji_tones (text TEXT PRIMARY KEY, tone INTEGER NOT NULL);
  CREATE TABLE IF NOT EXISTS emoji_settings (id INTEGER PRIMARY KEY CHECK (id = 1), default_tone INTEGER NOT NULL);`;

/** A use counts half as much after two weeks. */
const HALF_LIFE_MS = 14 * 24 * 3600 * 1000;

//
// Controller.
//

export const useEmojiPicker = controller(function useEmojiPicker(onInsert: (text: string) => void): EmojiPickerController {
  const useRows = useLiveQuery<UseRow>("SELECT text, count, last_used AS lastUsed FROM emoji_uses", [], ["emoji_uses"]);
  const toneRows = useLiveQuery<{ text: string; tone: Tone }>("SELECT text, tone FROM emoji_tones", [], ["emoji_tones"]);
  const [settings] = useLiveQuery<{ defaultTone: Tone }>("SELECT default_tone AS defaultTone FROM emoji_settings WHERE id = 1", [], ["emoji_settings"]);

  // The weight of a use falls with its age, measured from the latest use, so that a picker
  // left alone for a month opens on the same favorites.
  const { frequent, uses } = useMemo(() => {
    const latest = Math.max(0, ...useRows.map((r) => r.lastUsed));
    const scored = useRows.map((r) => ({ text: r.text, score: r.count * 0.5 ** ((latest - r.lastUsed) / HALF_LIFE_MS) }));
    scored.sort((a, b) => b.score - a.score);
    const byText = new Map(SAMPLE.map((e) => [e.text, e]));
    return {
      frequent: scored.map((s) => byText.get(s.text)).filter((e): e is Emoji => e !== undefined),
      uses: new Map(scored.map((s) => [s.text, s.score])),
    };
  }, [useRows]);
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

  return { catalog: SAMPLE, frequent, uses, defaultTone: settings?.defaultTone ?? 0, tones, insert, setDefaultTone };
});
