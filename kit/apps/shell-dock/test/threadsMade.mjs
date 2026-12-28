/** The threads that are made from here on, for a test that ends one as if by itself. */
export function threadsMade(t) {
  const threads = process.getBuiltinModule("node:worker_threads"), { Worker } = threads, made = [];
  threads.Worker = class extends Worker {
    constructor(...given) {
      super(...given);
      made.push(this);
    }
  };
  t.after(() => {
    threads.Worker = Worker;
  });
  return made;
}
