// A real setup line, a generated host and disposable account and appearance services.
import assert from "node:assert/strict";
import { fork } from "node:child_process";
import { once } from "node:events";
import { join } from "node:path";
import { test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { act, createElement as h } from "react";
import { shellPieceOf } from "@rouge-kit/cli/piece";
import { startFakeAccounts, startFakeComputer } from "@rouge-kit/system/testing";

if (process.argv[2] === "screens") {
  globalThis.__kitShellSetup = 3;
  const host = await import("./setupHost.mjs");
  const { fake, Fakes, nodes, PersonalSetup, render, setLanguage, under, usePersonalStatus } = host;
  const directory = join(import.meta.dirname, "../wallpapers");
  const computer = await startFakeComputer({ result: "refused" });
  const calls = [];
  const own = {
    account: "self", revision: 3, name: "test", signed_in: true, administrator: false, own: true,
    personal_setup: "due", may: ["change"], events: [], event_counts: [],
  };
  const list = { version: 1, complete: true, accounts: [own] };
  const account = await startFakeAccounts(list, (call, serve) => {
    calls.push({ edit: call.parameters, serve });
  });

  const screens = () => [...nodes].filter(([, node]) => node.shell);
  const on = display => {
    const surface = screens().find(([, node]) => node.shell.display === display);
    return surface ? [...nodes].filter(([id]) => under(id, surface[0])) : [];
  };
  const find = (name, display = "main") => on(display).find(([, node]) => node.id === name);
  const node = (name, display) => find(name, display)?.[1];
  const sendLine = async line => act(async () => {
    process.send(line);
    await sleep(15);
  });
  const until = async (isReady, message) => {
    const end = performance.now() + 4000;
    while (!isReady()) {
      assert.ok(performance.now() < end, message);
      await act(async () => sleep(10));
    }
  };
  const ready = display => !node("setup-next", display)?.disabled && !!node("setup-next", display);
  const checkDisplays = (main, other, isLeaving = false) => {
    assert.equal(screens().length, 2);
    for (const display of [main, other]) {
      const [, { shell }] = screens().find(([, n]) => n.shell.display === display);
      const takesInput = display === main && !isLeaving;
      assert.equal(shell.needsDisplay, true);
      assert.equal(shell.level, "aboveWindows");
      assert.equal(shell.keyboard, takesInput ? "whileShown" : "never");
      assert.equal(shell.pointer, takesInput ? "all" : "none");
      if (!isLeaving) {
        assert.equal(!!node("setup-controls", display), display === main);
        assert.equal(!!node("setup-page-personal", display), display === main);
      }
    }
  };
  const press = (name, display, early) => act(async () => {
    host.send({ t: "press", id: find(name, display)[0], early });
  });
  const load = (id, t = "load") => act(async () => host.send({ t, id, width: 3888, height: 2448, kind: "corrupt" }));

  try {
    await act(async () => {
      setLanguage("en");
      render(h(Fakes, { fakes: [fake(usePersonalStatus, () => ({}))] },
        h(PersonalSetup, { directory, accounts: account.accounts, service: account.service })));
    });
    assert.equal(screens().length, 0);
    await sendLine({ setup: 1 });
    await sendLine({ screens: ["main", "other"] });
    await until(() => node("setup-next"), "first panel");
    checkDisplays("main", "other");
    for (const display of ["main", "other"]) {
      const [, gold] = on(display).find(([, n]) => n.scene === "gold");
      assert.equal(gold.params.sharedClock, 1);
      assert.equal(gold.params.red, 240 / 255);
      assert.equal(gold.params.green, 177 / 255);
      assert.equal(gold.params.blue, 0);
      assert.ok(node("personal-fade-0", display));
    }
    assert.equal(node("setup-next").label, "Go to Desktop");
    assert.equal(node("setup-wallpaper-Sunset").selected, true);
    assert.equal(node("setup-accent-orange").selected, true);
    assert.equal(node("setup-accent-orange").disabled, true);
    await press("setup-wallpaper-Glacier", "main", "shown");
    await press("setup-next", "main", "repeat");
    assert.deepEqual(computer.writes(), []);

    const first = find("personal-loading")[0];
    await load(first, "loadfailed");
    await load(find("personal-loading", "other")[0]);
    assert.ok(node("lock-background"));
    assert.ok(node("personal-fade-1", "other"));
    await press("setup-wallpaper-Glacier");
    await until(() => node("setup-notice"), "refused wallpaper");
    assert.match(node("setup-notice").label, /save the wallpaper/);
    assert.match(node("setup-notice").description, /Command-Escape/);
    assert.equal(node("setup-next").disabled, true);
    await press("setup-next");
    assert.deepEqual(calls, []);
    assert.equal(find("personal-loading")[0], first);

    await computer.set({ result: "done" });
    await press("setup-wallpaper-Glacier");
    await until(() => node("setup-wallpaper-Glacier")?.selected && ready(), "selected Glacier");
    assert.equal(node("setup-notice"), undefined);
    await load(first);
    assert.ok(node("lock-background"), "late reply ignored");
    await load(find("personal-loading")[0]);
    assert.ok(node("personal-fade-1"));
    assert.equal(node("setup-accent-blue").selected, true);
    await press("setup-accent-match");
    await until(() => !node("setup-accent-rose").disabled && ready(), "manual colors");
    await press("setup-accent-rose");
    await until(() => node("setup-accent-rose").selected && ready(), "saved color");
    await press("setup-wallpaper-Night");
    await until(() => node("setup-wallpaper-Night").selected && ready(), "changed wallpaper");
    const failed = find("personal-loading")[0];
    await load(failed, "loadfailed");
    const backdrop = find("personal-fade-1")[0];
    const image = on("main").find(([id, n]) => under(id, backdrop) && n.image);
    assert.equal(image[1].image.source.path, join(directory, "Glacier.webp"));
    assert.equal(node("setup-accent-rose").selected, true);
    assert.equal(node("setup-accent-match").checked, false);
    const saved = computer.writes();
    await press("setup-wallpaper-Night");
    assert.deepEqual(computer.writes(), saved);
    await until(() => find("personal-loading")?.[0] !== failed && ready(), "another preview attempt");
    await load(failed);
    assert.ok(node("personal-loading"));
    await load(find("personal-loading")[0]);
    assert.equal(node("personal-loading"), undefined);
    assert.ok(on("main").some(([id, n]) => under(id, backdrop) && n.image?.source.path === join(directory, "Night.webp")));
    await press("setup-theme-dark");
    await until(() => node("setup-theme-dark").selected && ready(), "dark theme");

    const level = async (level, at, muted, label, display) => {
      await sendLine({ level, at, muted });
      await until(() => node("personal-level-change", display)?.label === label, label);
    };
    await level("volume", 10000, false, "Volume, 100%", "main");
    await level("volume", 10000, true, "Volume, muted", "main");
    assert.equal(node("personal-level-change", "other"), undefined);
    await sendLine({ screens: ["other", "third"] });
    await until(() => ready("other") && node("personal-fade-0", "third"), "moved panel");
    checkDisplays("other", "third");
    assert.equal(node("setup-accent-rose", "other").selected, true);
    assert.equal(node("setup-theme-dark", "other").selected, true);
    await level("brightness", 7500, false, "Brightness, 75%", "other");
    await level("keyboard", 2500, false, "Keyboard light, 25%", "other");
    await until(() => !node("personal-level-change", "other"), "pill went away");

    await act(async () => computer.set({ wallpaper: { choice: "picture" } }));
    await until(() => node("setup-notice", "other")?.label.includes("appearance settings"), "missing setting");
    assert.match(node("setup-notice", "other").description, /Command-Escape/);
    assert.equal(node("setup-next", "other").disabled, true);
    await act(async () => computer.set({ wallpaper: { choice: "picture", picture: join(directory, "Night.webp") } }));
    await until(() => ready("other"), "appearance reading restored");
    await act(async () => account.setList(undefined));
    await until(() => node("setup-notice", "other")?.description.includes("Command-Escape"), "missing account");
    assert.equal(node("setup-next", "other").disabled, true);
    await act(async () => account.setList(list));
    await until(() => ready("other"), "account restored");
    await until(() => !node("setup-notice", "other"), "notice gone");

    assert.deepEqual(calls, []);
    await press("setup-next", "other");
    await until(() => calls.length === 1, "account completion requested");
    await sendLine({ screens: ["third", "other"] });
    await until(() => node("setup-next", "third"), "moved while waiting");
    checkDisplays("third", "other");
    assert.equal(node("setup-next", "third").disabled, true);
    await press("setup-next", "third");
    assert.deepEqual(calls.map(call => call.edit), [{ revision: 3, personal_setup: "" }]);
    await act(async () => calls[0].serve({ isLost: true }));
    await until(() => screens().every(([, n]) => n.shell.keyboard === "never"), "valid completion");
    checkDisplays("third", "other", true);
    assert.equal(calls.length, 1);
  } finally {
    await act(async () => render(null));
    await account.stop();
    await computer.stop();
    process.disconnect();
  }
} else {
  test("the signed-in piece requests the compositor's setup line", () => {
    const piece = shellPieceOf(join(import.meta.dirname, ".."), {
      name: "personal-setup", installed: "/usr/share/test-setup", bundle: "dist/personal.mjs",
    });
    assert.match(piece, /^personal_setup = yes$/m);
    assert.match(piece, /--bundle \/usr\/share\/test-setup\/dist\/personal.mjs$/m);
    assert.doesNotMatch(piece, /^(lock|feed|keys|reserves) =/m);
  });

  test("Personal setup follows the main display through edits and Finish", { timeout: 20000 }, async t => {
    const child = fork(new URL(import.meta.url), ["screens"], { stdio: ["ignore", "inherit", "inherit", "pipe", "ipc"] });
    t.after(() => child.kill());
    child.on("message", line => child.stdio[3].write(JSON.stringify(line) + "\n"));
    child.once("disconnect", () => child.stdio[3].end());
    const [code] = await once(child, "exit");
    assert.equal(code, 0);
  });
}
