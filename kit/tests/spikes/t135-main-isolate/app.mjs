// Throwaway spike (T135): stands in for the app's React code in its worker, busy all the time,
// allocating as re-renders do and keeping some of it long enough to reach the old generation.
import { parentPort } from "node:worker_threads";

let kept = [];
let renders = 0;
function render() {
  const tree = [];
  for (let i = 0; i < 2000; i++) {
    tree.push({ id: i, props: { x: i * 2, y: i * 3, label: `row ${i}` }, children: [] });
  }
  kept.push(tree);
  if (kept.length > 40) {
    kept.shift();
  }
  renders += 1;
  setImmediate(render);
}
parentPort.on("message", (m) => {
  if (m === "count") {
    parentPort.postMessage(renders);
  }
});
parentPort.postMessage("ready");
render();
