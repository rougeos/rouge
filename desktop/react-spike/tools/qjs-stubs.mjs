// Stand-ins for the Node built-ins the app imports, for the QuickJS-ng bundle. They show what
// the app loses there: no filesystem, no sockets (so no agent socket), no module loader.
export const createRequire = () => () => {
  throw new Error("require() is not available in qjs-host");
};
export const existsSync = () => false;
export const unlinkSync = () => {};
export const readdirSync = () => [];
export const statSync = () => ({ mtimeMs: 0 });
export const fileURLToPath = (u) => String(u);
export const createServer = () => ({ listen() {}, unref() {}, on() {} });
export default {};
