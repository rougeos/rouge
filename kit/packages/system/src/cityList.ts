// The system's list of cities and the search in it (T2962): the bytes of the file, and what is made of them
// to find a city by the start of a name. Nothing here reads a file or waits: the two long pieces of work are
// generators, which stop often, so that whoever runs them can let other work in between (cities.ts).
//
// What a person typed is private. Nothing here writes it anywhere or puts it in an error.

//
// Types.
//

/** A city as the person's choice is saved: exactly what an account keeps as its place. `city` is the city's
 *  lasting number in the list, `name` the name that was shown. */
export interface CityPlace {
  readonly city: number;
  readonly name: string;
  readonly latitude: number;
  readonly longitude: number;
}

export interface City {
  /** Its lasting number in the list. */
  readonly number: number;
  /** In the app's language, or in English where the list has no name in it. */
  readonly name: string;
  /** In English; `""` where the list has none. */
  readonly region: string;
  /** Two letters: `US`. */
  readonly country: string;
  /** In the app's language. */
  readonly countryName: string;
  /** A name of the time zone database; `undefined` where the list is not sure of it. */
  readonly zone: string | undefined;
  /** What to save. */
  readonly place: CityPlace;
}

/** Why there is no list to look in: there is no file, it is of a form that this library does not know, or it
 *  cannot be read. */
export type CityListFault = "missing" | "version" | "broken";

export interface Found {
  readonly cities: readonly City[];
  readonly hasMore: boolean;
}

/** A part of the file, about CHUNK_BYTES of it: the arrays have one entry per line that was kept, the largest
 *  city first. */
interface Chunk {
  /** The folded names of each line: a tab before each, and before each of its later words with what follows. */
  readonly names: Buffer;
  /** Where each line begins in `names`, and then where `names` ends. */
  readonly starts: Uint32Array;
  readonly from: Uint32Array;
  readonly to: Uint32Array;
  readonly numbers: Uint32Array;
  readonly regions: Uint16Array;
  readonly countries: Uint16Array;
}

export interface CityList {
  readonly bytes: Buffer;
  readonly chunks: readonly Chunk[];
  /** Each region folded, a space before each of its words. */
  readonly regions: readonly string[];
  /** Each country's two letters. */
  readonly countries: readonly string[];
}

export interface CityQuery {
  /** All that was typed, as the start of a name; none where a comma parts it. */
  readonly whole: Buffer | undefined;
  /** As the start of a name, and then the start of a region's or a country's. */
  readonly narrowed: readonly { readonly name: Buffer; readonly place: string }[];
}

//
// Constants.
//

export const CITIES_AT_MOST = 24;

const CHUNK_BYTES = 16 * 1024;
const COUNTRIES_AT_ONCE = 16;
const LINE_BYTES = 1024;
const TYPED_LENGTH = 100;
const TYPED_WORDS = 8;
/** The names of the columns, which the first line has after the mark, the version and the date. */
const COLUMNS = "number name de fr es pt it zh ko local country region latitude longitude zone population".split(" ");
/** The languages of the columns that follow `name`, in their order. Any other takes the English names. */
const LANGUAGES = "de fr es pt it zh ko".split(" ");
/** What a place's name may be, as the accounts' service takes it. */
const NAME = /^[^:"\\\p{Cc}\p{Cs}]+$/u;
const REGION = /^\P{Cc}{0,128}$/u;
const ZONE = /^[A-Za-z0-9_+\-/]{1,64}$/;
const DEGREES = /^-?\d{1,3}(\.\d+)?$/;
const PLAIN: Readonly<Record<string, string>> = { "ł": "l", "ø": "o", "đ": "d", "’": "'", "ß": "ss" };
/** A space, and what stands where another writes one: all count the same. A tab and a line's end are not
 *  among them, since they part the names and the lines of a part's text. */
const BETWEEN = /[ \-‐-―/\\()（）[\]_'‘ʼʻ`´,·・]+/g;
const APOSTROPHES = /['’‘ʼʻ`´]/g;
/** The German letters that are also written with an `e` after the plain one. */
const UMLAUTS: Readonly<Record<string, string>> = { "ä": "ae", "ö": "oe", "ü": "ue", "Ä": "Ae", "Ö": "Oe", "Ü": "Ue" };
/** What people write for a country beside its two letters. */
const ALSO_CALLED: Readonly<Record<string, string>> = { US: "usa", GB: "uk" };

//
// Functions.
//

/** As the list's form says, for both sides of a search, and ß as ss. */
const fold = (text: string) => text.toLowerCase().normalize("NFD").replace(/\p{Mn}/gu, "").replace(/[łøđ’ß]/g, (letter) => PLAIN[letter]!);

/** Folded text with its words parted by one space each and no dots, so that "St. John's", "st johns" and
 *  "Washington D.C." are written one way. It may begin or end with a space. */
const spaced = (folded: string) => folded.replace(/\bst\./g, "st ").replace(/\./g, "").replace(BETWEEN, " ");

const isName = (name: string) => NAME.test(name) && (name.length <= 128 || [...name].length <= 128);

const isWithin = (degrees: string, most: number) => DEGREES.test(degrees) && Math.abs(Number(degrees)) <= most;

/** The fields of a line, or undefined for one that is dropped. */
function fieldsOf(line: string): readonly string[] | undefined {
  const fields = line.split("\t");
  const isRight = fields.length === COLUMNS.length
    && /^[1-9]\d{0,9}$/.test(fields[0]!) && Number(fields[0]) <= 0xffff_ffff
    && isName(fields[1]!) && /^[A-Z]{2}$/.test(fields[10]!) && REGION.test(fields[11]!)
    && isWithin(fields[12]!, 90) && isWithin(fields[13]!, 180);
  return isRight ? fields : undefined;
}

/** The ways in which a line's names are written, before they are folded: each name, the German one also with
 *  ae, oe and ue, and one with an apostrophe also as one word. */
function spellings(fields: readonly string[]): readonly string[] {
  const names = [fields[1]!, ...fields.slice(2, 10).filter((other) => other !== "" && isName(other))];
  const german = (fields[2] || fields[1]!).normalize("NFC");
  names.push(german.replace(/[äöüÄÖÜ]/g, (letter) => UMLAUTS[letter]!));
  const joined = names.filter((name) => name.search(APOSTROPHES) >= 0).map((name) => name.replace(APOSTROPHES, ""));
  return [...new Set([...names, ...joined])];
}

/** A line's part of `Chunk.names`, of its folded and spaced names with tabs between them. A name is found by
 *  each of its words, and one with the word "saint" also as if "st" stood there. */
function startsOfWords(line: string): string {
  const starts = new Set<string>();
  for (const written of line.split("\t")) {
    const name = written.trim();
    for (const form of name.includes("saint") ? [name, name.replace(/(?<![^ ])saint(?![^ ])/g, "st")] : [name]) {
      for (let at = 0; at >= 0; at = form.indexOf(" ", at + 1)) {
        starts.add(form.slice(at === 0 ? 0 : at + 1));
      }
    }
  }
  return `\t${[...starts].join("\t")}\n`;
}

/** Where `key` is in `keys`, which gets it at its end if it is new. */
function idOf(ids: Map<string, number>, keys: string[], key: string, as: string): number {
  let id = ids.get(key);
  if (id === undefined) {
    ids.set(key, (id = keys.push(as) - 1));
  }
  return id;
}

/** The list in a file's bytes, or why there is none. It stops after each part of the file. */
export function* readCityList(bytes: Buffer): Generator<void, CityList | CityListFault> {
  const headerEnd = bytes.indexOf(10);
  const [mark, version, , ...columns] = headerEnd < 0 || headerEnd > LINE_BYTES ? [] : bytes.toString("utf8", 0, headerEnd).split("\t");
  if (mark !== "#rouge-cities" || version === undefined) {
    return "broken";
  }
  if (version !== "1") {
    return "version";
  }
  if (columns.join(" ") !== COLUMNS.join(" ")) {
    return "broken";
  }

  const chunks: Chunk[] = [];
  const regions: string[] = [];
  const countries: string[] = [];
  const [regionIds, countryIds] = [new Map<string, number>(), new Map<string, number>()];
  let at = headerEnd + 1;
  while (at < bytes.length) {
    const until = at + CHUNK_BYTES;
    const names: string[] = [];
    const kept: { from: number; to: number; number: number; region: number; country: number }[] = [];
    // A last line with no end is one that was cut off: it is left out.
    for (let end = bytes.indexOf(10, at); end >= 0 && at < until; end = bytes.indexOf(10, at)) {
      const fields = end - at <= LINE_BYTES ? fieldsOf(bytes.toString("utf8", at, end)) : undefined;
      if (fields !== undefined) {
        const [number, , , , , , , , , , country, region] = fields as [string, ...string[]];
        names.push(spellings(fields).join("\t"));
        kept.push({
          from: at, to: end, number: Number(number),
          region: idOf(regionIds, regions, region!, ` ${spaced(fold(region!)).trim()}`),
          country: idOf(countryIds, countries, country!, country!),
        });
      }
      at = end + 1;
    }
    if (at < until) {
      at = bytes.length;
    }
    if (kept.length === 0) {
      continue;
    }
    // All the names of a part are folded in one go, which costs far less than one at a time.
    const lines = spaced(fold(names.join("\n"))).split("\n").map((line) => Buffer.from(startsOfWords(line)));
    const starts = new Uint32Array(lines.length + 1);
    lines.forEach((line, i) => (starts[i + 1] = starts[i]! + line.length));
    chunks.push({
      names: Buffer.concat(lines), starts,
      from: Uint32Array.from(kept, (line) => line.from),
      to: Uint32Array.from(kept, (line) => line.to),
      numbers: Uint32Array.from(kept, (line) => line.number),
      regions: Uint16Array.from(kept, (line) => line.region),
      countries: Uint16Array.from(kept, (line) => line.country),
    });
    yield;
  }
  return chunks.length === 0 ? "broken" : { bytes, chunks, regions, countries };
}

/** What to look for, or undefined where nothing was typed. A comma parts a name from a region or a country;
 *  without one, each space may be where the two meet. */
export function cityQuery(typed: string): CityQuery | undefined {
  const plain = (text: string) => spaced(fold(text).replace(/\s+/g, " ")).replace(/ +/g, " ").trim();
  const text = typed.slice(0, TYPED_LENGTH);
  const comma = text.search(/[,，]/);
  const name = plain(comma < 0 ? text : text.slice(0, comma));
  const place = comma < 0 ? "" : plain(text.slice(comma));
  if (name === "") {
    return undefined;
  }
  const needle = (start: string) => Buffer.from(`\t${start}`);
  if (place !== "") {
    return { whole: undefined, narrowed: [{ name: needle(name), place }] };
  }
  const words = comma < 0 ? name.split(" ").slice(0, TYPED_WORDS) : [];
  return {
    whole: needle(name),
    narrowed: words.slice(1).map((_, i) => ({ name: needle(words.slice(0, i + 1).join(" ")), place: name.split(" ").slice(i + 1).join(" ") })),
  };
}

/** Calls `visit` with each line of `chunk` that has a name starting with `needle`, while it says true. */
function eachLine({ names, starts }: Chunk, needle: Buffer, visit: (line: number) => boolean) {
  for (let at = names.indexOf(needle); at >= 0; ) {
    let [line, after] = [0, starts.length - 1];
    while (after - line > 1) {
      const middle = (line + after) >> 1;
      if (starts[middle]! <= at) {
        line = middle;
      } else {
        after = middle;
      }
    }
    if (!visit(line)) {
      return;
    }
    at = names.indexOf(needle, starts[line + 1]);
  }
}

/** The names of countries in `language`, a BCP 47 tag. */
function countryNames(language: string): (code: string) => string {
  const names = new Intl.DisplayNames([language], { type: "region" });
  return (code) => names.of(code) ?? code;
}

function cityAt({ bytes }: CityList, chunk: Chunk, line: number, language: string, countryName: (code: string) => string): City {
  const fields = bytes.toString("utf8", chunk.from[line], chunk.to[line]).split("\t");
  const [number, english, country, region, latitude, longitude, zone] = [0, 1, 10, 11, 12, 13, 14].map((i) => fields[i]!) as [string, string, string, string, string, string, string];
  const column = LANGUAGES.indexOf(new Intl.Locale(language).language);
  const own = column < 0 ? "" : fields[2 + column]!;
  const name = own !== "" && isName(own) ? own : english;
  return {
    number: Number(number), name, region, country, countryName: countryName(country), zone: ZONE.test(zone) ? zone : undefined,
    place: { city: Number(number), name, latitude: Number(latitude), longitude: Number(longitude) },
  };
}

/** The cities that `query` finds: those whose name starts with all that was typed, and then those that the
 *  narrowed readings find, each group the largest first. It stops after each part of the list. */
export function* findCities(list: CityList, query: CityQuery, language: string): Generator<void, Found> {
  const countryName = countryNames(language);
  // Only a narrowed reading needs every country's name. The first ones that a process asks for take some
  // milliseconds, so they are made a few at a time.
  const countries: { codes: readonly string[]; name: string }[] = [];
  if (query.narrowed.length > 0) {
    for (const code of list.countries) {
      const codes = [code.toLowerCase(), ALSO_CALLED[code] ?? ""];
      countries.push({ codes, name: ` ${spaced(fold(countryName(code))).trim()}` });
      if (countries.length % COUNTRIES_AT_ONCE === 0) {
        yield;
      }
    }
  }
  const narrowed = query.narrowed.map(({ name, place }) => {
    const words = ` ${place}`;
    return {
      name,
      regions: list.regions.map((region) => region.includes(words)),
      countries: countries.map((country) => country.codes.some((code) => code.startsWith(place)) || country.name.includes(words)),
    };
  });
  const whole: [Chunk, number][] = [];
  const others: [Chunk, number][] = [];

  for (const chunk of list.chunks) {
    const inWhole = new Set<number>();
    if (query.whole !== undefined) {
      eachLine(chunk, query.whole, (line) => {
        inWhole.add(line);
        return whole.push([chunk, line]) <= CITIES_AT_MOST;
      });
      if (whole.length > CITIES_AT_MOST) {
        break;
      }
    }
    if (others.length <= CITIES_AT_MOST) {
      const lines = new Set<number>();
      for (const { name, regions, countries } of narrowed) {
        eachLine(chunk, name, (line) => {
          if (!inWhole.has(line) && (regions[chunk.regions[line]!] || countries[chunk.countries[line]!])) {
            lines.add(line);
          }
          return true;
        });
      }
      others.push(...[...lines].sort((a, b) => a - b).map((line): [Chunk, number] => [chunk, line]));
    } else if (query.whole === undefined) {
      break;
    }
    yield;
  }

  const found = [...whole, ...others];
  return {
    cities: found.slice(0, CITIES_AT_MOST).map(([chunk, line]) => cityAt(list, chunk, line, language, countryName)),
    hasMore: found.length > CITIES_AT_MOST,
  };
}

/** The city with this number, or undefined where the list has none. */
export function cityWith(list: CityList, number: number, language: string): City | undefined {
  for (const chunk of list.chunks) {
    const line = chunk.numbers.indexOf(number);
    if (line >= 0 && number > 0) {
      return cityAt(list, chunk, line, language, countryNames(language));
    }
  }
  return undefined;
}
