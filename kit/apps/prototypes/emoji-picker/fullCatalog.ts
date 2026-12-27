// Every emoji the runtime knows, for measuring the emoji picker's search at its real size (T616).
// The emoji are found by asking the JavaScript engine's own Unicode tables (`\p{RGI_Emoji}`)
// which candidate sequences are emoji: no data set is read or copied. Their names and keywords
// are made-up words from a seeded generator, used for the measurement only; the categories are
// dealt in turn.
import { CATEGORIES, type Emoji } from "./emoji.ts";

// Built from a string: the type checker targets a language version older than the `v` flag.
const RGI = new RegExp("^\\p{RGI_Emoji}$", "v");
const MODIFIER_BASE = /^\p{Emoji_Modifier_Base}/u;
const ZWJ = "\u200D";
const VS16 = "\uFE0F";
const TONES = ["\u{1F3FB}", "\u{1F3FC}", "\u{1F3FD}", "\u{1F3FE}", "\u{1F3FF}"];
const PEOPLE: readonly string[] = ["🧑", "👨", "👩", "👧", "👦", "🧒"];
const BETWEEN = ["🤝", "❤️", "❤️‍💋"];
// The second part of a pair whose first is not one of PEOPLE: the gender signs, the arrows, and the
// few others (a heart on fire, a polar bear). Trying every pair instead is four million questions to
// the engine, 10.6 s of them with Node 22, each time a canvas loads its entries (T465).
const SECONDS = "♀♂↔↕➡🔥🩹💥❄🟫🟩⬛🦺🗨🌈⚧☠💨💫🌫";

/** A small seeded generator (mulberry32), so that every run measures the same catalog. */
export function seeded(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const rgi = (s: string): string | undefined => (RGI.test(s) ? s : RGI.test(s + VS16) ? s + VS16 : undefined);

/** The emoji texts: single characters, keycaps, flags, the toned forms, and the sequences
 *  joined by U+200D that the engine accepts. */
export function allEmojiTexts(): string[] {
  const found = new Set<string>();
  const singles: string[] = [];
  for (const [from, to] of [[0x00a9, 0x00ae], [0x203c, 0x3299], [0x1f000, 0x1faff]]) {
    for (let cp = from; cp <= to; cp++) {
      const s = rgi(String.fromCodePoint(cp));
      if (s && !/^[\u{1F1E6}-\u{1F1FF}]$/u.test(s)) {
        singles.push(s);
        found.add(s);
      }
    }
  }
  for (const k of "0123456789#*") {
    found.add(`${k}${VS16}\u20E3`);
  }
  for (let a = 0; a < 26; a++) {
    for (let b = 0; b < 26; b++) {
      const flag = String.fromCodePoint(0x1f1e6 + a, 0x1f1e6 + b);
      if (RGI.test(flag)) {
        found.add(flag);
      }
    }
  }
  const toned = (s: string): string[] => {
    const first = [...s][0];
    if (!MODIFIER_BASE.test(first)) {
      return [];
    }
    const rest = [...s].slice(1);
    const tail = (rest[0] === VS16 ? rest.slice(1) : rest).join("");
    return TONES.map((t) => first + t + tail);
  };
  for (const s of singles) {
    for (const t of toned(s)) {
      if (RGI.test(t)) {
        found.add(t);
      }
    }
  }
  // Two parts joined: any single after one of PEOPLE, and one of SECONDS after any single.
  const tryAdd = (s: string): boolean => {
    if (RGI.test(s)) {
      found.add(s);
      for (const t of toned(s)) {
        if (RGI.test(t)) {
          found.add(t);
        }
      }
      return true;
    }
    return false;
  };
  const seconds = singles.filter((s) => SECONDS.includes([...s][0]));
  for (const a of singles) {
    for (const b of PEOPLE.includes(a) ? singles : seconds) {
      tryAdd(a + ZWJ + b) || tryAdd(a.replace(VS16, "") + ZWJ + b);
    }
  }
  // Couples, with a tone on each person or on neither.
  const tonesOrNone = ["", ...TONES];
  for (const p of PEOPLE.slice(0, 3)) {
    for (const q of PEOPLE.slice(0, 3)) {
      for (const between of BETWEEN) {
        for (const tp of tonesOrNone) {
          for (const tq of tonesOrNone) {
            const s = p + tp + ZWJ + between + ZWJ + q + tq;
            if (RGI.test(s)) {
              found.add(s);
            }
          }
        }
      }
    }
  }
  // Families of two to four.
  const walk = (prefix: string, depth: number): void => {
    for (const p of PEOPLE) {
      const s = prefix === "" ? p : prefix + ZWJ + p;
      if (depth > 1 && RGI.test(s)) {
        found.add(s);
      }
      if (depth < 4) {
        walk(s, depth + 1);
      }
    }
  };
  walk("", 1);
  // Facing the other way: a person (in a tone, of a gender) and an arrow.
  for (const s of [...found]) {
    const turned = s + ZWJ + "\u27A1\uFE0F";
    if (RGI.test(turned)) {
      found.add(turned);
    }
  }
  // The flags of a region, written with tag characters.
  for (const region of ["gbeng", "gbsct", "gbwls"]) {
    const flag = "\u{1F3F4}" + [...region].map((c) => String.fromCodePoint(0xe0000 + c.charCodeAt(0))).join("") + "\u{E007F}";
    if (RGI.test(flag)) {
      found.add(flag);
    }
  }
  return [...found];
}

const SYLLABLES = ["ka", "lo", "mi", "ne", "ru", "sa", "to", "vi", "be", "da", "fu", "go", "hi", "ja", "ko", "lu", "ma", "no", "pe", "ri", "so", "ta", "ve", "wo", "ye", "zu", "an", "el", "in", "or"];

/** The catalog at full size: the real emoji, with made-up words. */
export function fullCatalog(seed = 616): Emoji[] {
  const random = seeded(seed);
  const word = () => Array.from({ length: 2 + Math.floor(random() * 3) }, () => SYLLABLES[Math.floor(random() * SYLLABLES.length)]).join("");
  const words = (min: number, max: number) => Array.from({ length: min + Math.floor(random() * (max - min + 1)) }, word);
  return allEmojiTexts().map((text, i) => {
    const name = words(1, 4).join(" ");
    return { text, name: name[0].toUpperCase() + name.slice(1), keywords: words(2, 6), category: CATEGORIES[i % CATEGORIES.length], hasTones: false };
  });
}
