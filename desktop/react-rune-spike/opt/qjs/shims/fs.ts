// node:fs for the QuickJS-ng bundle: only what the app, the probe and the marks use.
const h = (globalThis as any).__host;

export const existsSync = (p: string) => h.exists(p);
export const unlinkSync = (p: string) => h.unlink(p);
export const writeSync = (fd: number, s: string) => h.write(fd, s);
export function readFileSync(p: string) {
  const s = h.readFile(p);
  if (s == null) throw new Error(`ENOENT: ${p}`);
  return s;
}
export function watch(dir: string, cb: (ev: string, f: string) => void) {
  const id = h.watch(dir);
  (globalThis as any).__qjs.onWatch.set(id, (f: string) => cb("change", f));
  return { close: () => (globalThis as any).__qjs.onWatch.delete(id) };
}
export default { existsSync, unlinkSync, writeSync, readFileSync, watch };
