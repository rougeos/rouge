// Bound each direction before JSON decoding, including a peer that never sends a newline.
export function receive(stream, onMessage, onFailure) {
  let partial = Buffer.alloc(0);
  stream.on("error", onFailure);
  stream.on("data", chunk => {
    try {
      while (chunk.length) {
        const end = chunk.indexOf(10);
        const part = end < 0 ? chunk : chunk.subarray(0, end);
        if (partial.length + part.length > 1024) {
          throw new Error("Oversized message");
        }
        partial = Buffer.concat([partial, part]);
        if (end < 0) {
          return;
        }
        const message = JSON.parse(partial.toString());
        partial = Buffer.alloc(0);
        onMessage(message);
        chunk = chunk.subarray(end + 1);
      }
    } catch {
      stream.pause();
      onFailure();
    }
  });
}
