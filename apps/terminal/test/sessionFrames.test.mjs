import assert from "node:assert/strict";
import { test } from "node:test";
import { detachFrame, inputFrames, resizeFrame, sessionReader } from "../src/sessionFrames.ts";

// Literal frames from the holder's protocol, independent of the window encoder.
const size = [5, 4, 0, 0, 0, 24, 0, 80, 0];
const replayed = [6, 0, 0, 0, 0];
const ended = [4, 4, 0, 0, 0, 0xcd, 0xab, 0x34, 0x92];

function receive(...chunks) {
  const events = [];
  const reader = sessionReader(event => events.push(event));
  for (const chunk of chunks) {
    reader.push(chunk);
  }
  reader.disconnect();
  return events;
}

test("an attachment reads the same at every split, including an empty frame at the end of a chunk", () => {
  const stream = Uint8Array.from([
    ...size, 1, 2, 0, 0, 0, 0xff, 0, ...replayed,
    5, 4, 0, 0, 0, 25, 1, 44, 2, 1, 1, 0, 0, 0, 65, ...ended,
  ]);
  const expected = [
    { kind: "size", rows: 24, columns: 80, isReplay: true },
    { kind: "output", bytes: Uint8Array.of(0xff, 0), isReplay: true },
    { kind: "replayed" },
    { kind: "size", rows: 281, columns: 556, isReplay: false },
    { kind: "output", bytes: Uint8Array.of(65), isReplay: false },
    { kind: "ended", waitStatus: 0x9234abcd },
  ];
  for (let at = 0; at <= stream.length; at++) {
    assert.deepEqual(receive(stream.subarray(0, at), stream.subarray(at)), expected);
  }
  assert.deepEqual(receive(...Array.from(stream, byte => Uint8Array.of(byte))), expected);
});

test("a clean or truncated stream without the full wait status leaves the session unknown", () => {
  for (let count = 0; count < ended.length; count++) {
    const events = receive(Uint8Array.from([...size, ...replayed, ...ended.slice(0, count)]));
    assert.deepEqual(events.map(event => event.kind), ["size", "replayed", "disconnected"]);
  }
});

test("each replayed size precedes its own bytes and the last size can have no output", () => {
  const stream = Uint8Array.from([
    5, 4, 0, 0, 0, 30, 0, 110, 0, 1, 1, 0, 0, 0, 65,
    5, 4, 0, 0, 0, 22, 0, 87, 0, 1, 1, 0, 0, 0, 66,
    ...size, ...replayed, ...ended,
  ]);
  const expected = [
    { kind: "size", rows: 30, columns: 110, isReplay: true },
    { kind: "output", bytes: Uint8Array.of(65), isReplay: true },
    { kind: "size", rows: 22, columns: 87, isReplay: true },
    { kind: "output", bytes: Uint8Array.of(66), isReplay: true },
    { kind: "size", rows: 24, columns: 80, isReplay: true },
    { kind: "replayed" },
    { kind: "ended", waitStatus: 0x9234abcd },
  ];
  for (let at = 0; at <= stream.length; at++) {
    assert.deepEqual(receive(stream.subarray(0, at), stream.subarray(at)), expected);
  }
  assert.deepEqual(receive(...Array.from(stream, byte => Uint8Array.of(byte))), expected);
});

test("the largest replay chunk survives reuse of the transport buffer", () => {
  const events = [];
  const reader = sessionReader(event => events.push(event));
  const chunk = new Uint8Array(65536).fill(97);
  reader.push(Uint8Array.from([...size, 1, 0, 0, 1, 0]));
  reader.push(chunk);
  chunk.fill(0);
  reader.push(Uint8Array.from(replayed));
  assert.deepEqual(events[1], { kind: "output", bytes: new Uint8Array(65536).fill(97), isReplay: true });
  assert.equal(events.at(-1).kind, "replayed");
});

test("invalid lengths, sizes, directions and replay order close the stream before further data", () => {
  for (const bytes of [
    replayed, [1, 0, 0, 0, 0], [5, 3, 0, 0, 0], [5, 4, 0, 0, 0, 0, 0, 80, 0],
    [...size, 5, 3, 0, 0, 0], [...size, 5, 4, 0, 0, 0, 24, 0, 0, 0],
    [...size, ...size, ...ended], [...size, ...ended], [...size, 6, 1, 0, 0, 0],
    [...size, 1, 1, 0, 1, 0], [...size, 1, 255, 255, 255, 255],
    [...size, ...replayed, ...replayed], [...size, ...replayed, 4, 0, 0, 0, 0],
    [...size, ...replayed, 3, 0, 0, 0, 0], [...size, ...replayed, 9, 0, 0, 0, 0],
  ]) {
    const events = [];
    const reader = sessionReader(event => events.push(event));
    reader.push(Uint8Array.from(bytes));
    assert.deepEqual(events.at(-1), { kind: "disconnected" });
    const count = events.length;
    reader.push(Uint8Array.from([...size, ...replayed, ...ended]));
    reader.disconnect();
    assert.equal(events.length, count);
  }
});

test("resize and detach use the window's frame kinds and little-endian dimensions", () => {
  assert.deepEqual([...resizeFrame(281, 556)], [2, 4, 0, 0, 0, 25, 1, 44, 2]);
  assert.deepEqual([...detachFrame()], [3, 0, 0, 0, 0]);
  for (const invalid of [0, -1, 0.5, 65536, NaN, Infinity]) {
    assert.throws(() => resizeFrame(invalid, 80), RangeError);
    assert.throws(() => resizeFrame(24, invalid), RangeError);
  }
});

test("a paste splits at 1 MiB with neither lost nor repeated bytes", () => {
  const limit = 1 << 20;
  const input = new Uint8Array(limit + 2);
  input.set([65, 66, 67], limit - 1);
  const parts = [...inputFrames(input)];
  assert.equal(parts.length, 2);
  assert.deepEqual([...parts[0].subarray(0, 5)], [0, 0, 0, 16, 0]);
  assert.deepEqual(parts[0].subarray(5), input.subarray(0, limit));
  assert.deepEqual([...parts[1]], [0, 2, 0, 0, 0, 66, 67]);
  assert.deepEqual([...inputFrames(new Uint8Array())], []);
});

test("a single read pauses before each next frame, including the replay boundary", async () => {
  const events = [];
  const first = Promise.withResolvers();
  const second = Promise.withResolvers();
  const reader = sessionReader(event => {
    events.push(event.kind);
    if (event.kind === "output") return events.length === 2 ? first.promise : second.promise;
  });
  const output = [1, 1, 0, 0, 0, 65];
  const done = reader.push(Uint8Array.from([...size, ...output, ...output, ...replayed, ...ended]));
  assert.deepEqual(events, ["size", "output"]);
  first.resolve();
  await first.promise;
  assert.deepEqual(events, ["size", "output", "output"]);
  second.resolve();
  await done;
  assert.deepEqual(events, ["size", "output", "output", "replayed", "ended"]);
});
