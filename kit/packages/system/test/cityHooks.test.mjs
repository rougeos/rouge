// useCitySearch and useCity in React (T2962), rendered with react-test-renderer: no native host.
import assert from "node:assert/strict";
import { test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { createElement, StrictMode } from "react";
import { act, create } from "react-test-renderer";
import { startFakeCities } from "../src/citiesTesting.ts";
import { useCity } from "../src/useCity.ts";
import { useCitySearch } from "../src/useCitySearch.ts";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

test("a component follows what is typed and finds a saved city again", async () => {
  const fake = startFakeCities();
  try {
    let seen;
    const Probe = ({ typed, number }) => {
      seen = { search: useCitySearch(typed), saved: useCity(number) };
      return null;
    };
    const of = (typed, number) => createElement(StrictMode, null, createElement(Probe, { typed, number }));
    const wait = () => act(() => sleep(100));
    let tree;
    act(() => {
      tree = create(of("", undefined));
    });
    assert.deepEqual(seen, { search: { kind: "idle" }, saved: { kind: "idle" } });
    act(() => tree.update(of("spring", 900009)));
    assert.deepEqual(seen, { search: { kind: "unknown" }, saved: { kind: "unknown" } });
    await wait();
    assert.equal(seen.search.cities.length, 3);
    assert.equal(seen.saved.city.name, "San Francisco");
    act(() => tree.update(of("york", 12)));
    assert.equal(seen.search.isOutdated, true);
    assert.deepEqual(seen.saved, { kind: "unknown" }, "never another number's city");
    await wait();
    assert.equal(seen.search.isOutdated, false);
    assert.equal(seen.search.cities[0].name, "New York City");
    assert.deepEqual(seen.saved, { kind: "notInList" });
    act(() => tree.update(of("", undefined)));
    assert.deepEqual(seen, { search: { kind: "idle" }, saved: { kind: "idle" } });
    act(() => tree.unmount());
  } finally {
    fake.stop();
  }
});
