// node:url for the QuickJS-ng bundle.
export const fileURLToPath = (u: string | { href: string }) => String(typeof u === "string" ? u : u.href).replace(/^file:\/\//, "");
export const pathToFileURL = (p: string) => ({ href: "file://" + p, toString: () => "file://" + p });
export default { fileURLToPath, pathToFileURL };
