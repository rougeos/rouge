// For compositor_gone.py (`early`), loaded with NODE_OPTIONS=--require: the app's JavaScript thread
// keeps starting threads of its own, so that it is at work in Node when the app ends. It says once
// that it has begun.
const { writeSync } = require("node:fs");
const { Worker, workerData } = require("node:worker_threads");

if (workerData?.bundle) {
  const again = () => new Worker("", { eval: true }).on("exit", again);
  for (let i = 0; i < 4; i++) again();
  writeSync(2, "busy threads started\n");
}
