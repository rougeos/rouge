// Layer 0: the bare runtime. Prints the same "first-frame" line as the apps (here: script running)
// and stays alive idle, so tools/measure.sh can take its start-up time and memory.
const startAt = Number(process.env.START_AT ?? NaN);
console.log(JSON.stringify({ event: "first-frame", layer: "bare", sinceExternalStartMs: Number.isFinite(startAt) ? Date.now() - startAt : null }));
setInterval(() => {}, 1 << 30);
