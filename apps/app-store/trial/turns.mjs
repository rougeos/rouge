// T3101: does anything arrive a turn later than with promises? Each line is the order in which
// marks were reached. "microtask" and "immediate" are set at the moment the work is let go.
import * as Deferred from "effect/Deferred";
import * as Effect from "effect/Effect";
import * as Semaphore from "effect/Semaphore";

const tick = () => new Promise(resolve => setTimeout(resolve, 20));
async function order(name, run) {
  const said = [];
  const marks = () => {
    said.push("press");
    queueMicrotask(() => said.push("microtask-1"));
    queueMicrotask(() => queueMicrotask(() => queueMicrotask(() => said.push("microtask-3"))));
    setImmediate(() => said.push("immediate"));
  };
  await run(said, marks);
  await tick();
  console.log(name.padEnd(44), said.join(" > "));
}

await order("promise: a handler's steps without waiting", async (said, marks) => {
  marks();
  void (async () => said.push("done"))();
  said.push("returned");
});
await order("Effect: a handler's steps without waiting", async (said, marks) => {
  marks();
  Effect.runFork(Effect.gen(function* () { yield* Effect.void; said.push("done"); }));
  said.push("returned");
});
await order("promise: after an answer that is ready", async (said, marks) => {
  marks();
  void Promise.resolve(1).then(() => said.push("answer"));
});
await order("Effect: after an answer that is ready", async (said, marks) => {
  marks();
  Effect.runFork(Effect.gen(function* () { yield* Effect.tryPromise(() => Promise.resolve(1)); said.push("answer"); }));
});
await order("promise chain: the next one takes its turn", async (said, marks) => {
  let release;
  let previous = new Promise(resolve => { release = resolve; });
  previous = previous.then(() => said.push("next-starts"));
  marks();
  release();
});
await order("Effect semaphore: the next one takes its turn", async (said, marks) => {
  const lock = Semaphore.makeUnsafe(1);
  let release;
  Effect.runFork(lock.withPermit(Effect.callback(resume => { release = () => resume(Effect.void); })));
  Effect.runFork(lock.withPermit(Effect.sync(() => said.push("next-starts"))));
  marks();
  release();
});
await order("Effect: a forked child starts", async (said, marks) => {
  Effect.runFork(Effect.gen(function* () {
    marks();
    yield* Effect.forkChild(Effect.sync(() => said.push("child")));
    yield* Effect.never;
  }));
  said.push("returned");
});
await order("Effect: a waiter on a Deferred is woken", async (said, marks) => {
  const gate = Deferred.makeUnsafe();
  Effect.runFork(Deferred.await(gate).pipe(Effect.andThen(Effect.sync(() => said.push("woken")))));
  marks();
  Effect.runSync(Deferred.succeed(gate, 1));
  said.push("returned");
});
for (const steps of [100, 1000, 3000]) {
  await order(`Effect: ${steps} steps in one go`, async (said, marks) => {
    marks();
    Effect.runFork(Effect.gen(function* () {
      for (let i = 0; i < steps; i++) yield* Effect.sync(() => {});
      said.push("done");
    }));
    said.push("returned");
  });
}
await order("Effect: interrupting a tryPromise", async (said) => {
  let settle;
  const fiber = Effect.runFork(Effect.tryPromise(signal => new Promise(resolve => {
    signal.addEventListener("abort", () => said.push("aborted"));
    settle = resolve;
  })).pipe(Effect.ensuring(Effect.sync(() => said.push("cleanup-ran")))));
  fiber.interruptUnsafe();
  said.push("interrupt-returned");
  settle();
  said.push("promise-settled");
});
