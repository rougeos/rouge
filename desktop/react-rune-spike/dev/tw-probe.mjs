// Probe: what Tailwind v4's own engine emits for a list of classes (used while writing the mapper).
//   node dev/tw-probe.mjs px-4 bg-red-500/50 dark:hover:bg-[#f25966] ...
import { compile } from "tailwindcss";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";

const require = createRequire(import.meta.url);
const twDir = dirname(require.resolve("tailwindcss/package.json"));
const input = process.env.TW_INPUT ?? '@import "tailwindcss/theme" theme(inline); @import "tailwindcss/utilities";';
const c = await compile(input, {
  base: process.cwd(),
  async loadStylesheet(id, base) {
    const file = id.startsWith("tailwindcss/") ? join(twDir, id.slice(12) + ".css") : id;
    return { path: file, base: dirname(file), content: readFileSync(file, "utf8") };
  },
});
console.log(c.build(process.argv.slice(2)));
