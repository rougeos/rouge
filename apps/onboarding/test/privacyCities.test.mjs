import assert from "node:assert/strict";
import { test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { act, createElement as h, useState } from "react";
import { confirmPrivacy, privacyDraft } from "../src/privacyAnswers.ts";
import {
  fake,
  Fakes,
  ids,
  nodes,
  render,
  send,
  SetupPrivacy,
  startFakeCities,
  usePrivacyCities,
  Window,
} from "./setupHost.mjs";

const field = "setup-place";
const results = "setup-place-results";
const list = "setup-place-matches-list";
const node = (name) => nodes.get(ids.get(name));
const rows = () => node(list)?.items;
const hasText = (text) => [...nodes.values()].some((item) => item.text === text);
const press = (name) => act(async () => send({ t: "press", id: ids.get(name) }));
const choose = (key) => act(async () => send({ t: "row", id: ids.get(list), key, action: 0 }));

async function until(check) {
  const end = performance.now() + 3000;
  while (!check()) {
    assert.ok(performance.now() < end, "city search did not settle");
    await act(async () => sleep(5));
  }
}

async function open(t, { cities, fakes = [], hasNextPage = true } = {}) {
  const fixture = startFakeCities({ ...cities, keepFor: 0 });
  let seq = 0;
  const page = {
    answers: [],
    type: (v) => act(async () => send({ t: "input", id: ids.get(field), v, seq: ++seq })),
  };
  function Page() {
    const [value, onChange] = useState(() => privacyDraft({}));
    page.draft = value;
    return h(SetupPrivacy, {
      value,
      isLarge: false,
      isStrong: false,
      onChange,
      onBack() {},
      onContinue: hasNextPage ? () => page.answers.push(confirmPrivacy(value)) : undefined,
    });
  }
  t.after(async () => {
    await act(async () => render(null));
    nodes.clear();
    ids.clear();
    fixture.stop();
  });
  await act(async () => {
    render(h(Fakes, { fakes }, h(Window, { title: "Test", onClose() {} }, h(Page))));
  });
  return page;
}

test("Continue stays disabled before the next page is available", async (t) => {
  await open(t, { hasNextPage: false });
  assert.equal(node("setup-next").disabled, true);
});

test("a city without a time zone can be chosen, hidden and restored in the same draft", async (t) => {
  const page = await open(t);
  assert.equal(node(results), undefined);
  await page.type("urumqi");
  await until(() => rows()?.length === 1);
  assert.ok(node(results));
  assert.equal(node(list).estimate, 34);
  assert.equal(rows()[0].accessory, "Xinjiang, China");
  assert.equal(node("setup-next").disabled, true);
  await press("setup-next");
  assert.deepEqual(page.answers, []);
  await choose(rows()[0].key);
  const place = { city: 900004, name: "Ürümqi", latitude: 43.8, longitude: 87.6 };
  assert.deepEqual(page.draft.place, place);
  assert.equal(page.draft.cityName, place.name);
  assert.ok(!node("setup-next").disabled);
  assert.equal(node(results), undefined);
  await press("setup-location");
  assert.equal(node("setup-place-row"), undefined);
  await press("setup-next");
  assert.deepEqual(page.answers, [
    { isLocationOn: true, isUsageDataOn: false, areErrorReportsOn: false },
  ]);
  await press("setup-location");
  assert.ok(node("setup-place-row"));
  assert.equal(node(results), undefined);
  await press("setup-next");
  assert.deepEqual(page.answers[1].place, place);
});

test("a name alone never picks one of several cities and an edit clears a selection", async (t) => {
  const page = await open(t);
  await page.type("Springfield");
  await until(() => rows()?.length === 3);
  assert.equal(page.draft.place, undefined);
  const row = rows().find((item) => item.accessory === "Illinois, United States");
  await choose(row.key);
  assert.deepEqual(page.draft.place, {
    city: 900014,
    name: "Springfield",
    latitude: 39.8,
    longitude: -89.64,
  });
  await page.type("Nowhere");
  assert.equal(page.draft.place, undefined);
  await until(() => hasText("No cities found"));
  await press("setup-next");
  assert.deepEqual(page.answers, []);
  await page.type("");
  assert.equal(node(results), undefined);
  await press("setup-next");
  assert.deepEqual(page.answers, [
    { isLocationOn: false, isUsageDataOn: false, areErrorReportsOn: false },
  ]);
});

test("a missing list explains why the optional city cannot be chosen", async (t) => {
  const page = await open(t, { cities: { list: null } });
  await page.type("Springfield");
  await until(() => hasText("City list unavailable"));
  assert.ok(!hasText("No cities found"));
  await press("setup-next");
  assert.deepEqual(page.answers, []);
});

test("the previous rows stay visible but cannot be chosen during a new search", async (t) => {
  const place = { city: 13, name: "Springfield", latitude: 42, longitude: -72 };
  const city = { number: 13, name: place.name, region: "", countryName: "United States", place };
  const fakes = [
    fake(usePrivacyCities, (query) => ({
      search: { kind: "value", cities: [city], hasMore: true, isOutdated: query !== "S" },
    })),
  ];
  const page = await open(t, { fakes });
  await page.type("S");
  assert.ok(hasText("Type more to narrow the search"));
  const row = rows()[0];
  assert.equal(row.accessory, "United States");
  await page.type("San");
  assert.equal(rows()[0].key, row.key);
  assert.equal(rows()[0].sel, "off");
  await choose(row.key);
  assert.equal(page.draft.place, undefined);
  assert.equal(page.draft.cityName, "San");
});
