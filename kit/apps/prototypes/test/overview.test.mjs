// The overview of every window (T801): who moves when a window opens or closes. The two layouts where
// things keep their place are held to it over random sessions; the third, laid out anew each time as
// other systems do, is measured beside them.
import { test } from "node:test";
import assert from "node:assert/strict";
import { cellOf, freeSeat, gridAt, settled, stepFor } from "../overview/seats.ts";
import { APP_STEPS, COLUMN_STEPS, EMPTY, PLACE_STEPS, TALL_STEPS, appStep, inFront, reopened, takenSeats, withWindow, withoutWindow } from "../overview/world.ts";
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

/** `lean` is the share of all windows that are of the first two apps, as a browser and a file manager
 *  have several. */
const newWindow = (next, id, desktops = 1, lean = 0.5) => {
  const w = 480 + Math.round(next() * 700), h = 320 + Math.round(next() * 420);
  const app = next() < lean ? APPS[Math.floor(next() * 2)] : APPS[Math.floor(next() * APPS.length)];
  return { id: `w${id}`, app, title: `Window ${id}`, desktop: Math.floor(next() * desktops), variant: id, rect: [Math.round(next() * (1440 - w)), 28 + Math.round(next() * Math.max(0, 780 - h)), w, h] };
};

/** A window of a named app, on the first desktop. */
const at = (app, id) => ({ id, app, title: id, desktop: 0, variant: 0, rect: [0, 28, 600, 400] });

const worldOf = (next, count, desktops, lean) => Array.from({ length: count }, (_, i) => newWindow(next, i, desktops, lean)).reduce(withWindow, EMPTY);

test("a seat has the same column and row in every grid that has it, and no two share one", () => {
  for (const steps of [APP_STEPS, PLACE_STEPS, TALL_STEPS, COLUMN_STEPS, [[1, 4], [2, 4], [2, 5]]]) {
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
  let world = [at("files", "f"), at("browser", "b"), at("mail", "m")].reduce(withWindow, EMPTY);
  world = withoutWindow(world, "b");
  assert.equal(withWindow(world, at("browser", "b2")).seats.places.browser, 1);
  const taken = withWindow(world, at("notes", "n"));
  assert.equal(taken.seats.places.notes, 1);
  assert.equal(withWindow(taken, at("browser", "b2")).seats.places.browser, 3);
});

test("an app's fifth window takes the free place under it, and gives it back only when the grid is full", () => {
  let world = [at("browser", "b0"), at("files", "f"), ...[1, 2, 3].map(n => at("browser", `b${n}`))].reduce(withWindow, EMPTY);
  assert.deepEqual(world.tall, [], "four fit in one place");
  const four = placed("places", world);
  world = withWindow(world, at("browser", "b4"));
  assert.deepEqual(world.tall, ["browser/0"]);
  const five = placed("places", world);
  assert.deepEqual(compared(four, five).moved.filter(id => id === "f"), [], "Files stays");
  assert.ok(five.groups.find(g => g.app === "browser").rect[3] > 2 * five.groups.find(g => g.app === "files").rect[3]);
  for (const app of ["mail", "notes", "music"]) {
    const next = withWindow(world, at(app, app));
    assert.deepEqual(compared(placed("places", world), placed("places", next)).moved, [], `${app} takes a place that nobody reaches over`);
    world = next;
  }
  assert.deepEqual(takenSeats(world, "places"), { browser: 0, files: 1, mail: 2, notes: 4, music: 5 });
  const full = withWindow(world, at("calendar", "c"));
  assert.equal(full.seats.places.calendar, 3);
  assert.deepEqual(full.tall, []);
  assert.deepEqual(compared(placed("places", world), placed("places", full)).moved.filter(id => !id.startsWith("b")), [], "only the browser's own move");
  // The app under it closes: the place is not taken at once, but at the next opening.
  const closed = withoutWindow(full, "c");
  assert.deepEqual(compared(placed("places", full), placed("places", closed)).moved, []);
  assert.deepEqual(reopened(closed).tall, ["browser/0"]);
});

for (const layout of ["places", "columns"]) {
  test(`${layout}: opening a window moves no other app's, unless the grid of apps grows or a place is given back`, () => {
    let grew = 0, gave = 0, reach = 0;
    const SESSIONS = 2000;
    for (let seed = 1; seed <= SESSIONS; seed++) {
      // From a few windows to many, of many apps or mostly of two, on one to three desktops.
      const next = numbers(seed), desktops = 1 + (seed % 3), lean = (seed % 7) / 8;
      let world = worldOf(next, 1 + Math.floor(next() * 24), desktops, lean);
      world = { ...world, desktops, desktop: seed % desktops };
      const window = newWindow(next, 99, desktops, lean);
      const after = withWindow(world, window);
      const { moved } = compared(placed(layout, world), placed(layout, after));
      reach += world.tall.length > 0 ? 1 : 0;
      if (appStep(after, layout) !== appStep(world, layout)) {
        grew++;
        continue;
      }
      const others = moved.map(id => world.windows.find(w => w.id === id).app).filter(app => app !== window.app);
      const givers = layout === "places" ? world.tall.filter(room => !after.tall.includes(room)).map(room => room.split("/")[0]) : [];
      gave += givers.length > 0 ? 1 : 0;
      assert.deepEqual(others.filter(app => !givers.includes(app)), [], `seed ${seed}`);
    }
    console.log(`# ${layout}: of ${SESSIONS} sessions a plate reached down in ${reach}; one more window made the grid of apps grow in ${grew} and a place be given back in ${gave}`);
    assert.ok(grew > 0 && (layout === "columns" || (reach > 0 && gave > 0)), "each of the rules was tried");
    assert.ok(grew + gave < SESSIONS / 10);
  });

  test(`${layout}: closing windows moves nobody, however many close; going to one moves nobody`, () => {
    for (let seed = 1; seed <= 400; seed++) {
      const next = numbers(seed), desktops = 1 + (seed % 3);
      let world = worldOf(next, 2 + Math.floor(next() * 22), desktops, (seed % 7) / 8);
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
      const world = reopened(worldOf(next, 1 + Math.floor(next() * 24), desktops, (seed % 7) / 8));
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
