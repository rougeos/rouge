// Small helpers shared by the control server's sections (server.mjs).
import { statSync } from "node:fs";

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
export const r1 = (v) => Math.round(v * 10) / 10;
export const r2 = (v) => Math.round(v * 100) / 100;
export const r3 = (v) => Math.round(v * 1000) / 1000;
export const slug = (s) => String(s).replace(/[^a-zA-Z0-9]+/g, "-").replace(/^-|-$/g, "").slice(0, 60).toLowerCase() || "stage";

/** Files Vite compiles as modules when imported bare (a file of another kind is read with a query). */
export const MODULE_FILE = /\.(m?[jt]sx?|c[jt]s|json|css)$/;
/** Whether an edge or length in points falls on the device-pixel grid. */
export const onGrid = (v, s) => Math.abs(v * s - Math.round(v * s)) < 0.01;
export const mtime = (f) => { try { return statSync(f).mtimeMs; } catch { return -1; } };
