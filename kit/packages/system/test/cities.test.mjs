// The search in the system's list of cities (T2962), over the stand-in's made list.
import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { CITIES_AT_MOST, cityLooker, citySearcher } from "../src/cities.ts";
import { FAKE_CITY_HEADER, FAKE_CITY_LIST, fakeCities, startFakeCities } from "../src/citiesTesting.ts";

/** A line of the list, by the columns that a test cares for. */
function line({ number, name, de = "", fr = "", es = "", pt = "", it = "", zh = "", ko = "", local = "", country = "US", region = "Ohio", latitude = "1.00", longitude = "2.00", zone = "America/New_York", population = "10" }) {
  return [number, name, de, fr, es, pt, it, zh, ko, local, country, region, latitude, longitude, zone, population].join("\t");
}
const listOf = (...lines) => [FAKE_CITY_HEADER, ...lines].join("\n") + "\n";

/** The first state of `looker` for what was asked that is no longer on its way. */
function settled(looker, current) {
  return new Promise((resolve) => {
    let stop = () => {};
    const look = () => {
      const state = current();
      if (state.kind === "unknown" || state.isOutdated) return false;
      queueMicrotask(() => stop());
      resolve(state);
      return true;
    };
    stop = looker.subscribe(look);
    look();
  });
}

async function search(typed, language = "en") {
  const searcher = citySearcher();
  const answer = settled(searcher, () => searcher.current(typed, language));
  searcher.ask(typed, language);
  return answer;
}

async function lookUp(number, language = "en") {
  const looker = cityLooker();
  const answer = settled(looker, () => looker.current(number, language));
  looker.ask(number, language);
  return answer;
}

const numbers = (answer) => answer.cities.map((city) => city.number - 900000);

/** Runs `check` with the stand-in's list, or `options`'. */
const withList = (check, options) => async () => {
  const fake = startFakeCities(options);
  try {
    await check(fake);
  } finally {
    fake.stop();
  }
};

test("a city is found by the start of its name in each of the nine columns", withList(async () => {
  for (const [typed, number] of [
    ["Muni", 7], ["Münch", 7], ["Múni", 7], ["Muniq", 7], ["Monaco di", 7], ["慕尼", 7], ["뮌", 7],
    ["N'Djaména", 6], ["乌鲁木齐", 4], ["Santa Cruz", 5],
  ]) {
    assert.ok(numbers(await search(typed)).includes(number), `${typed} finds ${number}`);
  }
}));

test("both sides are folded: case, marks, ł, ø, đ and the apostrophe", withList(async () => {
  for (const [typed, number] of [
    ["SHANG", 1], ["urumqi", 4], ["lodz", 10], ["ŁÓDŹ", 10], ["tromso", 15], ["TROMSØ", 15], ["da nang", 8], ["ĐÀ", 8],
    ["n'dj", 6], ["n’dj", 6], ["tromsö", 15], ["  san   francisco ", 9], ["서우", 2],
  ]) {
    assert.equal(numbers(await search(typed))[0], number, `${typed} finds ${number}`);
  }
}));

test("the start of a later word counts, the middle of one does not", withList(async () => {
  assert.deepEqual(numbers(await search("Francisco")), [9]);
  assert.deepEqual(numbers(await search("Denis")), [19]);
  assert.deepEqual(numbers(await search("York")), [3, 17, 18]);
  assert.deepEqual(numbers(await search("rancisco")), []);
}));

test("names of several words find what a person means", withList(async () => {
  assert.equal(numbers(await search("San Francisco"))[0], 9);
  assert.deepEqual(numbers(await search("San Francisco California")), [9]);
  assert.deepEqual(numbers(await search("Santa Cruz")), [5, 11, 16]);
  assert.deepEqual(numbers(await search("New York")), [3, 18]);
}));

test("a second part narrows by region, by the country's name in the app's language or by its letters", withList(async () => {
  assert.deepEqual(numbers(await search("Springfield")), [12, 13, 14]);
  assert.deepEqual(numbers(await search("Springfield Illinois")), [14]);
  assert.deepEqual(numbers(await search("springfield, mass")), [13]);
  assert.deepEqual(numbers(await search("Springfield Illinois", "de")), [14]);
  assert.deepEqual(numbers(await search("Santa Cruz US")), [16]);
  assert.deepEqual(numbers(await search("Santa Cruz, Spanien", "de")), [11]);
  assert.deepEqual(numbers(await search("Santa Cruz Spain")), [11]);
  assert.deepEqual(numbers(await search("York Vereinigtes König", "de")), [17]);
  assert.deepEqual(numbers(await search("Springfield Texas")), []);
  assert.deepEqual(numbers(await search("Springfield,")), [12, 13, 14]);
}));

/** What people type, and the city that each means. */
const TYPED = [
  ["Saint-Denis", 19], ["saint denis", 19], ["winston salem", 25], ["Winston-Salem", 25], ["aix en provence", 26],
  ["stratford upon", 30], ["stratford-upon", 30], ["N'Djamena", 6], ["ndjamena", 6], ["n djamena", 6], ["L'Aquila", 29],
  ["laquila", 29], ["l aquila", 29], ["l’aquila", 29], ["st petersburg", 20], ["St. Petersburg", 20], ["st.petersburg", 20],
  ["saint petersburg", 20], ["washington dc", 22], ["washington d.c.", 22], ["muenchen", 7], ["münchen", 7], ["koeln", 21],
  ["köln", 21], ["zuerich", 23], ["zürich", 23], ["giessen", 28], ["Gießen", 28], ["Springfield USA", 14], ["Springfield US", 14],
  ["Springfield U.S.A.", 14], ["Cambridge UK", 27], ["Cambridge GB", 27], ["Cambridge UK", 27, "de"], ["San Francisco California", 9],
  ["Santa Cruz", 16], ["New York", 3], ["Springfield Illinois", 14],
];

test("what people type finds the city that they mean", withList(async () => {
  const lost = [];
  for (const [typed, number, language = "en"] of TYPED) {
    if (!numbers(await search(typed, language)).includes(number)) lost.push(`${typed} (${language})`);
  }
  assert.deepEqual(lost, []);
  assert.deepEqual(numbers(await search("st petersburg")), [20, 24]);
  for (const typed of ["sai", "sain", "saint"]) {
    assert.ok(numbers(await search(typed)).includes(20), typed);
  }
}));

test("typing a letter at a time never loses the city that the whole text finds", withList(async () => {
  const lost = [];
  for (const [typed, number, language = "en"] of TYPED) {
    for (let length = 1; length <= typed.length; length += 1) {
      const start = typed.slice(0, length);
      if (!numbers(await search(start, language)).includes(number)) lost.push(`"${start}" of "${typed}" (${language})`);
    }
  }
  assert.deepEqual(lost, []);
}));

test("a result has the name in the app's language, what tells it apart, and what is saved", withList(async () => {
  const [munich] = (await search("munich", "de-DE")).cities;
  assert.deepEqual(munich, {
    number: 900007, name: "München", region: "Bavaria", country: "DE", countryName: "Deutschland", zone: "Europe/Berlin",
    place: { city: 900007, name: "München", latitude: 48.14, longitude: 11.58 },
  });
  assert.equal((await search("munich", "zh-CN")).cities[0].name, "慕尼黑");
  assert.equal((await search("munich", "ko")).cities[0].name, "뮌헨");
  // An empty column is the English name, and so is a language with no column.
  assert.equal((await search("munich", "fr")).cities[0].name, "Munich");
  assert.equal((await search("munich", "ja")).cities[0].name, "Munich");
  assert.equal((await search("urumqi")).cities[0].zone, undefined);
  for (const fake of fakeCities) {
    assert.deepEqual((await lookUp(fake.number)).city, fake);
  }
}));

test("at most 24 come, the largest first, with a sign that there are more", withList(async () => {
  assert.equal(CITIES_AT_MOST, 24);
  const many = await search("same");
  assert.equal(many.cities.length, 24);
  assert.equal(many.hasMore, true);
  assert.deepEqual([many.cities[0].number, many.cities[23].number], [1, 24]);
  const few = await search("same", "en");
  assert.equal(few.hasMore, true);
  const all = await search("other");
  assert.equal(all.cities.length, 24);
  assert.equal(all.hasMore, false);
}, {
  list: listOf(
    ...Array.from({ length: 3000 }, (_, i) => line({ number: i + 1, name: "Same" })),
    ...Array.from({ length: 24 }, (_, i) => line({ number: i + 5001, name: "Other" })),
  ),
}));

test("nothing typed reads nothing and is idle", withList(async () => {
  for (const typed of ["", "   ", ",", "́"]) {
    const searcher = citySearcher();
    searcher.ask(typed, "en");
    assert.deepEqual(searcher.current(typed, "en"), { kind: "idle" });
  }
}, { list: null }));

test("a lookup finds a number again, and says when the list no longer has it", withList(async () => {
  assert.equal((await lookUp(900014)).city.region, "Illinois");
  assert.deepEqual(await lookUp(12), { kind: "notInList" });
  const looker = cityLooker();
  looker.ask(undefined, "en");
  assert.deepEqual(looker.current(undefined, "en"), { kind: "idle" });
}));

test("a list that is missing, of another version or broken is told apart from no match", async () => {
  for (const [list, why] of [
    [null, "missing"],
    [FAKE_CITY_LIST.replace("#rouge-cities\t1\t", "#rouge-cities\t2\t"), "version"],
    ["", "broken"],
    ["<html>\n", "broken"],
    [FAKE_CITY_HEADER.replace("population", "people") + "\n" + line({ number: 1, name: "A" }) + "\n", "broken"],
    [FAKE_CITY_HEADER + "\n", "broken"],
    [listOf("not a line"), "broken"],
    [listOf(line({ number: 1, name: "A" })) + "x".repeat(17 * 1024 * 1024), "broken"],
  ]) {
    await withList(async () => {
      assert.deepEqual(await search("a"), { kind: "noList", why });
      assert.deepEqual(await lookUp(1), { kind: "noList", why });
    }, { list })();
  }
  await withList(async () => {
    assert.deepEqual(await search("qqqq"), { kind: "value", cities: [], hasMore: false, isOutdated: false });
  })();
});

test("a bad line is dropped and the others stay", withList(async () => {
  const found = await search("good");
  assert.deepEqual(found.cities.map((city) => city.number), [1, 7, 8, 9]);
  assert.equal(found.cities[1].zone, undefined);
  // A translated name that no place may have is passed over.
  assert.equal((await search("good", "de")).cities[2].name, "Good Name");
}, {
  list: listOf(
    line({ number: 1, name: "Good" }),
    line({ number: 2, name: "Good Long", region: "r".repeat(2000) }),
    line({ number: 3, name: "Good Short" }).replace(/\t10$/, ""),
    line({ number: 0, name: "Good Zero" }),
    line({ number: 4, name: "Good \"Quoted\"" }),
    line({ number: 5, name: "Good North", latitude: "91.00" }),
    line({ number: 6, name: "Good Land", country: "usa" }),
    line({ number: 7, name: "Good Zone", zone: "no zone!" }),
    line({ number: 8, name: "Good Name", de: "Good: Name" }),
    line({ number: 9, name: "Good Last" }),
  ) + line({ number: 10, name: "Good Cut" }),
}));

test("an older search's answer never comes after a newer one's", withList(async () => {
  const searcher = citySearcher();
  const seen = [];
  let typed = "s";
  const stop = searcher.subscribe(() => seen.push(searcher.current(typed, "en")));
  searcher.ask(typed, "en");
  assert.deepEqual(searcher.current(typed, "en"), { kind: "unknown" });
  typed = "springfield";
  searcher.ask(typed, "en");
  await sleep(100);
  assert.deepEqual(seen.map(numbers), [[12, 13, 14]]);
  // Until the next answer, the last one stays and says that it is of an earlier text.
  typed = "york";
  const meanwhile = searcher.current(typed, "en");
  assert.equal(meanwhile.isOutdated, true);
  assert.deepEqual(numbers(meanwhile), [12, 13, 14]);
  assert.equal(searcher.current(typed, "en"), meanwhile, "the same object until it changes");
  searcher.ask(typed, "en");
  await sleep(100);
  assert.deepEqual(numbers(searcher.current(typed, "en")), [3, 17, 18]);
  stop();
}));

test("the list is read at the first use, kept while it is used and let go afterwards", withList(async (fake) => {
  const searcher = citySearcher();
  const stop = searcher.subscribe(() => {});
  writeFileSync(fake.path, listOf(line({ number: 1, name: "First" })));
  searcher.ask("first", "en");
  await sleep(100);
  assert.equal(searcher.current("first", "en").cities.length, 1);
  writeFileSync(fake.path, listOf(line({ number: 2, name: "Second" })));
  await sleep(100);
  searcher.ask("second", "en");
  await sleep(100);
  assert.equal(searcher.current("second", "en").cities.length, 0, "kept while a search holds it");
  stop();
  await sleep(100);
  assert.equal((await search("second")).cities.length, 1, "read again after nobody held it");
}, { keepFor: 20 }));

test("reading a list of the real one's size lets other work run in between", async () => {
  const lines = Array.from({ length: 65000 }, (_, i) => line({ number: i + 1, name: `Cité ${i}`, de: `Stadt ${i}`, zh: `城市${i}` }));
  await withList(async () => {
    let turns = 0;
    let isDone = false;
    const turn = () => {
      turns += 1;
      if (!isDone) setImmediate(turn);
    };
    setImmediate(turn);
    const found = await search("cite 64999");
    isDone = true;
    assert.equal(found.cities.length, 1);
    assert.ok(turns > 10, `${turns} turns`);
  }, { list: listOf(...lines) })();
});
