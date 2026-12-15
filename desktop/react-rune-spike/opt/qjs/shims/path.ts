// node:path for the QuickJS-ng bundle: the POSIX subset the app uses.
const h = (globalThis as any).__host;

function normalize(p: string) {
  const abs = p.startsWith("/");
  const out: string[] = [];
  for (const s of p.split("/")) {
    if (!s || s === ".") continue;
    if (s === "..") { if (out.length && out[out.length - 1] !== "..") out.pop(); else if (!abs) out.push(".."); } else out.push(s);
  }
  return (abs ? "/" : "") + out.join("/") || (abs ? "/" : ".");
}
export const join = (...p: string[]) => normalize(p.filter(Boolean).join("/"));
export function resolve(...p: string[]) {
  let r = "";
  for (let i = p.length - 1; i >= 0 && !r.startsWith("/"); i--) r = p[i] + (r ? "/" + r : "");
  if (!r.startsWith("/")) r = h.cwd() + "/" + r;
  return normalize(r);
}
export const dirname = (p: string) => { const i = p.replace(/\/+$/, "").lastIndexOf("/"); return i < 0 ? "." : i === 0 ? "/" : p.slice(0, i); };
export const basename = (p: string) => p.replace(/\/+$/, "").split("/").pop() ?? "";
export default { join, resolve, dirname, basename };
