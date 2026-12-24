
// Added by memory.py to the end of an app's bundle, for its --heap reading: V8's own count of the heap
// of the app's thread, written once a second to $KIT_HEAP_V8.PID.
import { writeFileSync as writeHeapCount } from "node:fs";
import { getHeapSpaceStatistics as heapSpaces } from "node:v8";
setInterval(() => {
  const spaces = heapSpaces().map((s) => [s.space_name, { used: s.space_used_size, held: s.physical_space_size }]);
  writeHeapCount(`${process.env.KIT_HEAP_V8}.${process.pid}`, JSON.stringify(Object.fromEntries(spaces)));
}, 1000).unref();
