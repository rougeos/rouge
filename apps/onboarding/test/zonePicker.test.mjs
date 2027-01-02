import assert from "node:assert/strict";
import { test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { act, createElement as h } from "react";
import {
  fake,
  Fakes,
  ids,
  nodes,
  render,
  send,
  startFakeCities,
  useZonePicker,
  Window,
  ZonePicker,
} from "./setupHost.mjs";

const west = "America/Los_Angeles";
const utc = "Etc/UTC";
const zones = [west, "America/Chicago", "America/New_York", "UTC", utc, "Factory", "Zulu"];
const rows = () => nodes.get(ids.get("setup-zone-list"))?.items ?? [];
const empty = () => nodes.get(ids.get("setup-zone-empty"))?.text;
const status = () => [...nodes.values()].find((node) => node.role === "status")?.text;

async function until(check) {
  const end = performance.now() + 3000;
  while (!check()) {
    assert.ok(performance.now() < end, "city search did not settle");
    await act(async () => sleep(5));
  }
}

async function open(t, props = {}, cities = {}, fakes = []) {
  const fixture = startFakeCities({ ...cities, keepFor: 0 });
  t.after(async () => {
    await act(async () => render(null));
    nodes.clear();
    ids.clear();
    fixture.stop();
  });
  const changes = [];
  const waits = [];
  const onAwaitingPickChange = (isAwaitingPick) => waits.push(isAwaitingPick);
  const show = async (value) =>
    act(async () => {
      render(
        h(
          Fakes,
          { fakes },
          h(
            Window,
            { title: "Test", onClose() {} },
            h(ZonePicker, {
              zones,
              isDisabled: false,
              onChange: (choice) => changes.push(choice),
              onAwaitingPickChange,
              ...props,
              value,
            }),
          ),
        ),
      );
    });
  await show(props.value);
  let seq = 0;
  const input = (v) =>
    act(async () => send({ t: "input", id: ids.get("setup-city"), v, seq: ++seq }));
  const submit = (v) => act(async () => send({ t: "submit", id: ids.get("setup-city"), v, seq }));
  const press = (key) =>
    act(async () => send({ t: "row", id: ids.get("setup-zone-list"), key, action: 0 }));
  return { changes, waits, show, input, submit, press };
}

test("only a listed suggestion and explicit UTC are pinned, with no default", async (t) => {
  const page = await open(t, { suggestion: west });
  assert.equal(nodes.get(ids.get("setup-zone-list")).estimate, 34);
  assert.deepEqual(
    rows().map((row) => [row.key, row.accessory, row.isSelected]),
    [
      [west, "Suggested", false],
      [utc, "", false],
    ],
  );
  await page.submit("");
  assert.deepEqual(page.changes, []);
  await page.press(utc);
  assert.deepEqual(page.changes, [{ zone: utc, city: "UTC" }]);
});

test("bare UTC and an unlisted suggestion are not choices", async (t) => {
  const page = await open(t, { zones: ["UTC", "Zulu", "Factory"], suggestion: west });
  assert.deepEqual(rows(), []);
  await page.input("UTC");
  await until(() => empty() === "No cities found");
  await page.submit("UTC");
  assert.deepEqual(page.changes, []);
});

test("a city keeps its number and name when clearing the field and returning to the page", async (t) => {
  const page = await open(t, { suggestion: west });
  await page.input("Francisco");
  await until(() => rows()[0]?.title === "San Francisco");
  assert.equal(rows()[0].accessory, "California, United States");
  await page.submit("Francisco");
  assert.deepEqual(page.changes, [{ zone: west, city: "San Francisco", number: 900009 }]);
  await page.show(page.changes[0]);
  await page.input("");
  assert.equal(rows().find((row) => row.isSelected).title, "San Francisco");
  assert.equal(status(), "Selected time zone · San Francisco");
  await act(async () => render(null));
  await page.show(page.changes[0]);
  await until(
    () => rows().find((row) => row.isSelected)?.accessory === "California, United States",
  );
  assert.equal(rows().find((row) => row.isSelected).title, "San Francisco");
});

test("cities with the same name and zone can be chosen separately", async (t) => {
  const page = await open(t);
  await page.input("Springfield");
  await until(() => rows().length === 3);
  assert.deepEqual(
    rows().map((row) => row.accessory),
    ["Missouri, United States", "Massachusetts, United States", "Illinois, United States"],
  );
  await page.submit("Springfield");
  assert.deepEqual(page.changes, []);
  await page.press(rows().find((row) => row.accessory === "Illinois, United States").key);
  assert.deepEqual(page.changes, [
    { zone: "America/Chicago", city: "Springfield", number: 900014 },
  ]);
});

test("a city without a zone or with a different zone spelling cannot be chosen", async (t) => {
  const page = await open(t, { zones: ["America/los_angeles", utc] });
  for (const [typed, title] of [
    ["Francisco", "San Francisco"],
    ["Urumqi", "Ürümqi"],
  ]) {
    await page.input(typed);
    await until(() => rows()[0]?.title === title);
    assert.equal(rows()[0].sel, "off");
    await page.submit(typed);
    await page.press(rows()[0].key);
  }
  assert.deepEqual(page.changes, []);
});

test("a missing list keeps the saved city label and differs from an empty match", async (t) => {
  const value = { zone: west, city: "Saved city", number: 900009 };
  const page = await open(t, { value }, { list: null });
  await page.input("San");
  await until(() => empty() === "City list unavailable");
  assert.equal(status(), "Selected time zone · Saved city");
  await page.input("");
  assert.equal(rows().find((row) => row.isSelected).title, value.city);
  assert.deepEqual(page.changes, []);
});

test("earlier search results remain visible but cannot be accepted", async (t) => {
  const cities = [{ number: 7, name: "A", region: "", countryName: "Example", zone: west }];
  const fakes = [
    fake(useZonePicker, (query) => ({
      search: { kind: "value", cities, hasMore: query === "A", isOutdated: query !== "A" },
    })),
  ];
  const page = await open(t, {}, {}, fakes);
  await page.input("A");
  assert.equal(status(), "Type more to narrow the search");
  await page.submit("A");
  await page.input("B");
  assert.equal(rows()[0].title, "A");
  assert.equal(rows()[0].sel, "off");
  await page.submit("B");
  await page.press(rows()[0].key);
  assert.deepEqual(page.changes, []);
});

test("lookup refreshes a saved label by number without changing the choice", async (t) => {
  const value = { zone: west, city: "Earlier label", number: 900009 };
  const page = await open(t, { value });
  await until(() => status() === "Selected time zone · San Francisco");
  assert.equal(rows().find((row) => row.isSelected).title, "San Francisco");
  assert.deepEqual(page.changes, []);
});

test("a disabled picker rejects presses and submission", async (t) => {
  const page = await open(t, { isDisabled: true, suggestion: west });
  assert.ok(rows().every((row) => row.sel === "off"));
  await page.press(west);
  await page.input("UTC");
  await page.submit("UTC");
  await page.press(utc);
  assert.deepEqual(page.changes, []);
});

test("a search with none of its results chosen waits for a pick", async (t) => {
  const old = { zone: utc, city: "UTC" };
  const page = await open(t, { value: old });
  assert.equal(page.waits.at(-1), false);
  await page.input("new york");
  assert.equal(page.waits.at(-1), true);
  await until(() => rows().length > 0);
  assert.equal(page.waits.at(-1), true);
  await page.press(rows()[0].key);
  await page.show(page.changes[0]);
  assert.equal(page.waits.at(-1), false);
  await page.input("");
  assert.equal(page.waits.at(-1), false);
});

test("the field takes Return only while it has one city to choose", async (t) => {
  const page = await open(t);
  const takesReturn = () => (nodes.get(ids.get("setup-city")).ev & 4) !== 0;
  assert.equal(takesReturn(), false);
  await page.input("Springfield");
  await until(() => rows().length === 3);
  assert.equal(takesReturn(), false);
  await page.input("qq");
  await until(() => empty() === "No cities found");
  assert.equal(takesReturn(), false);
  await page.input("Francisco");
  await until(() => rows()[0]?.title === "San Francisco");
  assert.equal(takesReturn(), true);
  await page.submit("Francisco");
  await page.show(page.changes[0]);
  assert.equal(takesReturn(), false);
});
