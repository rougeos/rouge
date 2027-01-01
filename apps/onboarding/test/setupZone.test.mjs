import assert from "node:assert/strict";
import { test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { act, createElement } from "react";
import { startFakeComputer } from "@rouge-kit/system/testing";
import {
  ComputerSetup,
  computer,
  computerDraft,
  current,
  fake,
  Fakes,
  focused,
  ids,
  nodes,
  render,
  send,
  ShellSurface,
  under,
  useComputerSetup,
  useSetupNetwork,
  useSetupZone,
  useSystemValue,
  watch,
  Window,
} from "./setupHost.mjs";

const fresh = { inForce: "UTC", kept: { kind: "unanswered" } };
const kept = (value) => ({ inForce: value, kept: { kind: "answered", value } });
const listed = (...zones) => ({ kind: "listed", zones });
const india = "Asia/Kolkata";
const utc = "Etc/UTC";

async function open(t, initial) {
  const page = {
    draw: (settings) => render(createElement(Read, { settings })),
    press(zone, early) {
      page.zone = zone;
      send({ t: "press", id: ids.get("save-zone"), early });
      return page.result;
    },
    close: () => act(async () => render(null)),
  };
  function Read({ settings }) {
    page.view = useSetupZone(settings);
    return createElement(
      Window,
      { title: "Test", onClose() {} },
      createElement("view", {
        testID: "save-zone",
        onPress: () => {
          page.result = (page.previous ?? page.view.save)(page.zone);
        },
      }),
    );
  }
  await act(async () => page.draw(initial));
  t.after(page.close);
  return page;
}

// Keep the setting, its available choices and each reply independently controllable.
function fixture() {
  const state = { scans: 0, writes: [], zones: listed(utc, india) };
  state.timeZones = {
    family: "test-zone-list",
    name: "list",
    observe(publish, unavailable, unknown) {
      state.scans++;
      state.publish = publish;
      state.unavailable = unavailable;
      state.unknown = unknown;
      publish(state.zones);
      return () => {};
    },
  };
  state.timeZone = {
    family: "test-zone",
    name: "setting",
    observe(publish) {
      state.report = publish;
      publish(fresh);
      return () => {};
    },
    request(zone) {
      const response = Promise.withResolvers();
      state.writes.push(zone);
      state.answer = response.resolve;
      return response.promise;
    },
  };
  return state;
}

test("a page opened after startup receives the computer’s exact choices and needs an explicit Etc/UTC answer", async (t) => {
  const fake = await startFakeComputer({ timeZone: fresh, timeZones: listed("UTC", utc, india) });
  const page = await open(t, undefined);
  // Name is the last startup answer, after the time zone. Keep that helper alive across pages.
  const stop = watch(computer.name, () => {});
  t.after(async () => {
    stop();
    // Give the helper time to close its input before removing the file it watches.
    await sleep(500);
    await fake.stop();
  });
  const end = performance.now() + 5000;
  while (current(computer.name).kind !== "value") {
    assert.ok(performance.now() < end, "computer did not start");
    await sleep(5);
  }
  await act(async () => page.draw(computer));
  while (page.view.status === "loading") {
    assert.ok(performance.now() < end, "computer did not answer");
    await act(async () => sleep(5));
  }
  assert.equal(page.view.status, "ready");
  assert.equal(page.view.saved, undefined);
  assert.deepEqual(page.view.zones, [utc, india]);
  await act(async () => {
    assert.equal(page.press("UTC"), undefined);
    assert.equal(page.press("Asia/Calcutta"), undefined);
    assert.equal(page.press(utc, "focus"), undefined);
    assert.equal(page.press(utc, "repeat"), undefined);
    assert.deepEqual(fake.writes(), []);
    const result = page.press(utc);
    assert.equal(page.press(india), undefined);
    assert.equal(await result, true);
  });
  assert.equal(page.view.saved, utc);
  await act(async () => assert.equal(await page.press(utc), true));
  await act(async () => assert.equal(await page.press(india), true));
  assert.equal(page.view.saved, india);
  assert.deepEqual(
    fake.writes(),
    [utc, india].map((value) => ({ question: "timeZone", value })),
  );
});

test("a failed or absent list gets another reading only on retry, with no bare UTC fallback", async (t) => {
  const settings = fixture();
  settings.zones = { kind: "failed" };
  const page = await open(t, settings);
  assert.equal(page.view.status, "failed");
  assert.equal(settings.scans, 1);
  settings.zones = listed("UTC");
  await act(async () => page.view.retry());
  assert.equal(settings.scans, 2);
  assert.equal(page.view.status, "failed");
  assert.deepEqual(page.view.zones, []);
  await act(async () => settings.unknown());
  assert.equal(page.view.status, "loading");
  await act(async () => settings.unavailable());
  assert.equal(page.view.status, "unavailable");
  settings.zones = listed(india);
  await act(async () => page.view.retry());
  assert.equal(settings.scans, 3);
  assert.equal(page.view.status, "ready");
  assert.deepEqual(page.view.zones, [india]);
  await act(async () => settings.report({ kept: { kind: "unknown" } }));
  assert.equal(page.view.status, "loading");
  await act(async () => settings.report({ kept: { kind: "answered" } }));
  assert.equal(page.view.status, "failed");
  await act(async () => assert.equal(page.press(india), undefined));
  assert.deepEqual(settings.writes, []);
});

test("another reading retires a press before the redraw, and unmount retires the reply", async (t) => {
  const settings = fixture();
  const page = await open(t, settings);
  page.previous = page.view.save;
  await act(async () => {
    settings.report(kept(india));
    assert.equal(page.press(utc), undefined);
  });
  assert.equal(page.view.saved, india);
  await act(async () => assert.equal(page.press(utc), undefined));
  page.previous = undefined;
  await act(async () => {
    settings.publish(listed(utc));
    assert.equal(page.press(india), undefined);
  });
  assert.deepEqual(settings.writes, []);
  await act(async () => {
    page.press(utc);
  });
  assert.equal(page.view.isSaving, true);
  await page.close();
  settings.answer({ kind: "done" });
  assert.equal(await page.result, false);
  assert.deepEqual(settings.writes, [utc]);
});

test("neither a success reply alone nor the running time zone proves a saved answer", async (t) => {
  const settings = fixture();
  const page = await open(t, settings);
  for (const kind of ["notKept", "refused", "unavailable", "done", "unknown"]) {
    await act(async () => {
      const result = page.press(utc);
      settings.report({ inForce: utc, kept: { kind: "unanswered" } });
      settings.answer({ kind });
      assert.equal(await result, false);
    });
    assert.equal(page.view.saved, undefined);
    assert.equal(page.view.failure, kind === "done" ? "unknown" : kind);
  }
  await act(async () => settings.report({ ...kept(utc), inForce: india }));
  assert.equal(page.view.saved, undefined);
  await act(async () => settings.report(kept(utc)));
  assert.equal(page.view.saved, utc);
  await act(async () => assert.equal(await page.press(utc), true));
  assert.equal(page.view.failure, undefined);
  assert.deepEqual(settings.writes, Array(5).fill(utc));
});

test("a changed service or a removed choice cannot advance the page", async (t) => {
  const settings = fixture();
  const page = await open(t, settings);
  await act(async () => {
    const result = page.press(india);
    settings.report(kept(india));
    settings.publish(listed(utc));
    settings.answer({ kind: "done" });
    assert.equal(await result, false);
  });
  assert.equal(page.view.saved, undefined);
  await act(async () => {
    page.press(utc);
  });
  await act(async () => page.draw(undefined));
  settings.answer({ kind: "done" });
  assert.equal(await page.result, false);
  assert.equal(page.view.isSaving, false);
  assert.equal(page.view.status, "unavailable");
  await act(async () => assert.equal(page.press(utc), undefined));
  assert.deepEqual(settings.writes, [india, utc]);
});

test("offline setup waits for the exact zone, keeps Privacy separate and resumes from the computer", async (t) => {
  const settings = fixture();
  const keyboard = { layout: "us", variant: "" };
  const fakes = [
    fake(useComputerSetup, function useReading() {
      const zone = useSystemValue(settings.timeZone);
      return {
        account: { kind: "ready", create() {} },
        reading: { language: kept("en_US.UTF-8"), keyboard: kept(keyboard), timeZone: zone.value },
        layouts: [keyboard],
      };
    }),
    fake(useSetupNetwork, () => ({
      state: { kind: "unknown" },
      rows: [],
      password: { isEmpty: true },
    })),
  ];
  const h = createElement;
  const node = (name) => nodes.get(ids.get(name));
  const press = (name, early) => act(async () => send({ t: "press", id: ids.get(name), early }));
  const draft = computerDraft();
  const draw = (draft, suggestion) =>
    act(async () => {
      render(
        h(
          Fakes,
          { fakes },
          h(
            ShellSurface,
            { name: "setup", level: "aboveAll", keyboard: "whileShown" },
            h(ComputerSetup, {
              draft,
              settings,
              suggestions: { timeZone: suggestion },
              isFrozen: true,
            }),
          ),
        ),
      );
    });
  t.after(async () => act(async () => render(null)));
  await draw(draft, "Asia/Calcutta");
  assert.equal(draft.read().page, "network");
  assert.equal(settings.scans, 0);
  await press("setup-next");
  assert.equal(draft.read().page, "zone");
  assert.equal(node("setup-next").disabled, true);
  await draw(draft, india);
  assert.ok(!node("setup-next").disabled);
  for (const early of ["shown", "focus", "repeat"]) {
    await press("setup-next", early);
    assert.equal(draft.read().page, "zone");
  }
  assert.deepEqual(settings.writes, []);
  await press("setup-next");
  assert.deepEqual(settings.writes, [india]);
  await act(async () => settings.report(kept(india)));
  assert.equal(draft.read().page, "zone");
  await act(async () => settings.answer({ kind: "done" }));
  assert.equal(draft.read().page, "privacy");
  assert.ok(!node("setup-next").disabled);
  await press("setup-location");
  assert.ok(node("setup-place-row"));
  assert.ok(!node("setup-place").value);
  await press("setup-back");
  assert.equal(draft.read().page, "zone");
  await press("setup-next");
  assert.equal(draft.read().page, "privacy");
  assert.ok(node("setup-place-row"));
  assert.deepEqual(settings.writes, [india]);

  await act(async () => render(null));
  ids.clear();
  nodes.clear();
  settings.timeZone.observe = (publish) => {
    settings.report = publish;
    publish(kept(india));
    return () => {};
  };
  const restored = computerDraft();
  await draw(restored, utc);
  assert.equal(restored.read().page, "privacy");
  assert.equal(node("setup-place-row"), undefined);
  await act(async () => settings.report(kept(utc)));
  assert.ok(node("setup-page-zone"));
  assert.deepEqual(settings.writes, [india]);
});

for (const isMoved of [false, true]) {
  const name = isMoved ? "stays where the person moved it" : "goes to the search field";
  test(`the keyboard ${name} when the zones come after the panel (T2999)`, async (t) => {
    const settings = fixture();
    // No list yet: the panel shows with no field, and Back is all it has.
    settings.timeZones.observe = (publish) => {
      settings.publish = publish;
      return () => {};
    };
    const keyboard = { layout: "us", variant: "" };
    const fakes = [
      fake(useComputerSetup, function useReading() {
        const zone = useSystemValue(settings.timeZone);
        return {
          account: { kind: "ready", create() {} },
          reading: { language: kept("en_US.UTF-8"), keyboard: kept(keyboard), timeZone: zone.value },
          layouts: [keyboard],
        };
      }),
      fake(useSetupNetwork, () => ({ state: { kind: "unknown" }, rows: [], password: { isEmpty: true } })),
    ];
    const h = createElement;
    ids.clear();
    nodes.clear();
    t.after(async () => act(async () => render(null)));
    await act(async () =>
      render(
        h(Fakes, { fakes }, h(ShellSurface, { name: "setup", level: "aboveAll", keyboard: "whileShown" },
          h(ComputerSetup, { draft: computerDraft(), settings, suggestions: {}, isFrozen: true }))),
      ),
    );
    await act(async () => send({ t: "press", id: ids.get("setup-next") }));
    assert.ok(nodes.get(ids.get("setup-page-zone")));
    assert.equal(ids.has("setup-city"), false);
    if (isMoved) {
      // The keyboard goes from the buttons to something else: the row hears that it left.
      await act(async () => {
        for (const [id, props] of nodes) {
          if (under(ids.get("setup-back"), id) && props.ev & 131072) send({ t: "focuswithin", id, on: false });
        }
      });
    }
    focused.length = 0;
    await act(async () => settings.publish(listed(utc, india)));
    const field = ids.get("setup-city");
    assert.ok(field);
    assert.equal(focused.some((id) => under(field, id)), !isMoved);
  });
}
