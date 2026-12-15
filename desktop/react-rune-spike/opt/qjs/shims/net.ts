// node:net for the QuickJS-ng bundle: a Unix-socket server with one line in, one line out per
// request (all the probe needs), over the host's `listen` and `sockWrite`.
const h = (globalThis as any).__host;

export function createServer(onConn: (sock: any) => void) {
  const conns = new Map<number, any>();
  return {
    listen(path: string) {
      (globalThis as any).__qjs.onLine.set("*", (id: number, line: string) => {
        let c = conns.get(id);
        if (!c) {
          const handlers: Record<string, (d: string) => void> = {};
          c = { on: (ev: string, fn: (d: string) => void) => { handlers[ev] = fn; }, write: (s: string) => h.sockWrite(id, s), handlers };
          conns.set(id, c);
          onConn(c);
        }
        c.handlers.data?.(line + "\n");
      });
      h.listen(path);
      return this;
    },
    unref() { return this; },
    on() { return this; },
  };
}
export default { createServer };
