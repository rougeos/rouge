// node:module for the QuickJS-ng bundle: there is no module loader and no native addons.
export const createRequire = () => (id: string) => { throw new Error(`require(${id}) is not available on QuickJS-ng`); };
export default { createRequire };
