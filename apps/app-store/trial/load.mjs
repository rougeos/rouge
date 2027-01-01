// T3101: what loading and evaluating one bundle costs in a fresh Node: time, heap, resident memory.
const heap = process.memoryUsage().heapUsed;
const rss = process.memoryUsage.rss();
const start = performance.now();
await import(process.argv[2]);
const ms = performance.now() - start;
globalThis.gc();
console.log(JSON.stringify({ ms, heapKiB: (process.memoryUsage().heapUsed - heap) / 1024, rssKiB: (process.memoryUsage.rss() - rss) / 1024 }));
