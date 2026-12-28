// The overview of every window (T801): who moves when a window opens or closes. The two layouts where
// things keep their place are held to it over random sessions; the third, laid out anew each time as
// other systems do, is measured beside them.
import { test } from "node:test";
import assert from "node:assert/strict";
import { cellOf, freeSeat, gridAt, settled, stepFor } from "../overview/seats.ts";
import { APPS_ROOM, APP_STEPS, COLUMN_STEPS, EMPTY, PLACE_STEPS, appStep, highest, inFront, reopened, roomOf, withWindow, withoutWindow } from "../overview/world.ts";
import { compared, placed } from "../overview/overviewLayout.ts";

const APPS = ["files", "browser", "mail", "messages", "calendar", "notes", "music", "terminal", "settings", "agents"];

/** The same numbers in every run. */
function numbers(seed) {
  let s = seed;
  return () => {
    s = (s * 1664525 + 1013904223) % 4294967296;
    return s / 4294967296;
  };
}

const newWindow = (next, id, desktops = 1) => {
  const w = 480 + Math.round(next() * 700), h = 320 + Math.round(next() * 420);
  // Half of all windows are of the first two apps, as a browser and a file manager have several.
  const app = next() < 0.5 ? APPS[Math.floor(next() * 2)] : APPS[Math.floor(next() * APPS.length)];
  return { id: `w${id}`, app, title: `Window ${id}`, desktop: Math.floor(next() * desktops), rect: [Math.round(next() * (1440 - w)), 28 + Math.round(next() * Math.max(0, 780 - h)), w, h] };
};

const worldOf = (next, count, desktops) => Array.from({ length: count }, (_, i) => newWindow(next, i, desktops)).reduce(withWindow, EMPTY);

test("a seat has the same column and row in every grid that has it, and no two share one", () => {
  for (const steps of [APP_STEPS, PLACE_STEPS, COLUMN_STEPS, [[1, 4], [2, 4], [2, 5]]]) {
    const seen = new Set();
    for (let seat = 0; seat < 60; seat++) {
      const [column, row] = cellOf(steps, seat);
      const [columns, rows] = gridAt(steps, stepFor(steps, seat));
      assert.ok(column < columns && row < rows, `seat ${seat} is in its grid`);
      assert.ok(!seen.has(`${column} ${row}`), `seat ${seat} has a cell of its own`);
      seen.add(`${column} ${row}`);
    }
  }
  assert.equal(freeSeat([0, 1, 3]), 2);
});

test("a smaller grid moves only those outside it, into the free seats", () => {
  assert.deepEqual(settled(PLACE_STEPS, { a: 0, b: 3 }), { a: 0, b: 1 });
  assert.deepEqual(settled(PLACE_STEPS, { a: 0, b: 1, c: 3 }), { a: 0, b: 1, c: 3 }, "three still need the grid of four");
  assert.deepEqual(settled(APP_STEPS, { a: 5, b: 1 }), { a: 5, b: 1 }, "six apps' places are there for two as well");
  assert.deepEqual(settled(APP_STEPS, { a: 7, b: 1, c: 6 }), { b: 1, c: 0, a: 2 });
});

test("an app that closes and opens again has its seat back, unless another took it", () => {
  const at = (app, id) => ({ id, app, title: id, desktop: 0, rect: [0, 28, 600, 400] });
  let world = [at("files", "f"), at("browser", "b"), at("mail", "m")].reduce(withWindow, EMPTY);
  world = withoutWindow(world, "b");
  assert.equal(withWindow(world, at("browser", "b2")).seats.browser, 1);
  const taken = withWindow(world, at("notes", "n"));
  assert.equal(taken.seats.notes, 1);
  assert.equal(withWindow(taken, at("browser", "b2")).seats.browser, 3);
});

for (const layout of ["places", "columns"]) {
  test(`${layout}: opening a window moves no other app's, unless the grid of apps grows`, () => {
    let grew = 0, opened = 0;
    for (let seed = 1; seed <= 400; seed++) {
      const next = numbers(seed), desktops = 1 + (seed % 3);
      let world = worldOf(next, 1 + Math.floor(next() * 16), desktops);
      world = { ...world, desktops };
      const window = { ...newWindow(next, 99, desktops) };
      const steps = layout === "places" ? APP_STEPS : COLUMN_STEPS;
      const after = withWindow(world, window);
      const { moved } = compared(placed(layout, world), placed(layout, after));
      opened++;
      if (appStep(after, steps) !== appStep(world, steps)) {
        grew++;
        continue;
      }
      const others = moved.filter(id => world.windows.find(w => w.id === id).app !== window.app);
      assert.deepEqual(others, [], `seed ${seed}`);
    }
    console.log(`# ${layout}: the grid of apps grew in ${grew} of ${opened}`);
    assert.ok(grew < opened / 4);
  });

  test(`${layout}: closing windows moves nobody, however many close; going to one moves nobody`, () => {
    for (let seed = 1; seed <= 400; seed++) {
      const next = numbers(seed), desktops = 1 + (seed % 3);
      let world = worldOf(next, 2 + Math.floor(next() * 16), desktops);
      const first = placed(layout, world);
      while (world.windows.length > 1) {
        world = withoutWindow(world, world.windows[Math.floor(next() * world.windows.length)].id);
        assert.deepEqual(compared(first, placed(layout, world)).moved, [], `seed ${seed}, ${world.windows.length} left`);
      }
    }
    const next = numbers(7);
    const world = worldOf(next, 9);
    assert.deepEqual(compared(placed(layout, world), placed(layout, inFront(world, world.windows[2].id))).moved, []);
  });

  test(`${layout}: opened again with nothing changed, all are where they were; pictures never overlap or leave the screen`, () => {
    for (let seed = 1; seed <= 200; seed++) {
      const next = numbers(seed), desktops = 1 + (seed % 3);
      const world = reopened(worldOf(next, 1 + Math.floor(next() * 18), desktops));
      const at = placed(layout, world);
      assert.deepEqual(compared(at, placed(layout, reopened(world))).moved, []);
      const all = Object.values(at.pictures);
      for (const [i, a] of all.entries()) {
        assert.ok(a[0] >= 24 && a[1] >= 28 && a[0] + a[2] <= 1416 && a[1] + a[3] <= 806, `seed ${seed}: ${a}`);
        for (const b of all.slice(i + 1)) {
          assert.ok(a[0] + a[2] <= b[0] || b[0] + b[2] <= a[0] || a[1] + a[3] <= b[1] || b[1] + b[3] <= a[1], `seed ${seed}: ${a} over ${b}`);
        }
      }
    }
  });
}

test("the same changes in the three layouts, measured", () => {
  const all = {};
  for (const layout of ["places", "columns", "anew"]) {
    for (const count of [4, 8, 14]) {
      for (const change of ["open", "close", "moved on the desktop"]) {
        let others = 0, moved = 0, far = 0, share = 0;
        for (let seed = 1; seed <= 500; seed++) {
          const next = numbers(seed * 31 + count);
          const world = worldOf(next, count);
          const one = world.windows[Math.floor(next() * count)];
          const after = change === "open" ? withWindow(world, newWindow(next, 99))
            : change === "close" ? reopened(withoutWindow(world, one.id))
              : { ...world, windows: world.windows.map(w => (w === one ? { ...w, rect: [Math.round(next() * (1440 - w.rect[2])), 28 + Math.round(next() * Math.max(0, 780 - w.rect[3])), w.rect[2], w.rect[3]] } : w)) };
          const a = placed(layout, world), b = placed(layout, after);
          const c = compared(a, b);
          others += c.others;
          moved += c.moved.length;
          const middle = r => [r[0] + r[2] / 2, r[1] + r[3] / 2];
          far += c.moved.filter(id => Math.hypot(...middle(a.pictures[id]).map((v, i) => v - middle(b.pictures[id])[i])) > 100).length;
          share += Object.values(a.pictures).reduce((sum, r) => sum + r[2] * r[3], 0) / (1440 * 900) / 500;
        }
        (all[layout] ??= {})[`${count} ${change}`] = moved / others;
        console.log(`# ${layout}, ${count} windows, ${change}: ${(100 * moved / others).toFixed(0)}% of the others changed, ${(100 * far / others).toFixed(0)}% by more than 100 pt; pictures cover ${(100 * share).toFixed(0)}% of the screen`);
      }
    }
  }
  for (const [change, share] of Object.entries(all.anew)) {
    assert.ok(all.places[change] <= share && all.columns[change] <= share, change);
  }
  assert.equal(all.places["8 moved on the desktop"], 0);
  assert.equal(all.columns["8 moved on the desktop"], 0);
});
