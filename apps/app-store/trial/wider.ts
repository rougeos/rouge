// T3101, a trial that never lands: what a wider use of Effect would load, as an app whose services
// are written with it does. The measuring job imports it from main.tsx.
import * as Context from "effect/Context";
import * as Data from "effect/Data";
import * as Deferred from "effect/Deferred";
import * as Effect from "effect/Effect";
import * as Fiber from "effect/Fiber";
import * as Layer from "effect/Layer";
import * as ManagedRuntime from "effect/ManagedRuntime";
import * as Queue from "effect/Queue";
import * as Schedule from "effect/Schedule";
import * as Schema from "effect/Schema";
import * as Semaphore from "effect/Semaphore";
import * as Stream from "effect/Stream";

class Failed extends Data.TaggedError("Failed")<{ readonly why: string }> {}
const Row = Schema.Struct({ id: Schema.String, size: Schema.Number, tags: Schema.Array(Schema.String), note: Schema.optional(Schema.String) });
class Rows extends Context.Service<Rows, { readonly read: (v: unknown) => Effect.Effect<number, Failed> }>()("Rows") {}

const live = Layer.succeed(Rows, {
  read: v => Schema.decodeUnknownEffect(Row)(v).pipe(Effect.map(row => row.size), Effect.mapError(e => new Failed({ why: String(e) }))),
});
const runtime = ManagedRuntime.make(live);

export const wider = () => runtime.runFork(Effect.gen(function* () {
  const rows = yield* Rows;
  const done = yield* Deferred.make<number>();
  const queue = yield* Queue.unbounded<unknown>();
  const slot = yield* Semaphore.make(2);
  const reader = yield* Stream.fromQueue(queue).pipe(
    Stream.mapEffect(v => slot.withPermit(rows.read(v)).pipe(Effect.retry(Schedule.exponential("1 second")), Effect.timeout("5 seconds"))),
    Stream.runForEach(size => Deferred.succeed(done, size)),
    Effect.forkChild,
  );
  yield* Queue.offer(queue, { id: "a", size: 1, tags: [] });
  yield* Deferred.await(done);
  yield* Fiber.interrupt(reader);
}));
