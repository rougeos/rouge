// Prints what tailwind-rune emits for a source file:  node dev/show-compiled.mjs app/src/Tasks.tsx
import { readFileSync } from "node:fs";
import { createResolver } from "tailwind-rune/resolve";
import { transformSource, formatDiagnostic } from "tailwind-rune/transform";

const file = process.argv[2] ?? "app/src/Tasks.tsx";
const resolver = await createResolver({ cssFile: new URL("../app/src/app.css", import.meta.url).pathname });
const t0 = performance.now();
const out = transformSource(readFileSync(file, "utf8"), file, resolver, { verbose: true });
const ms = performance.now() - t0;
console.log(out.code);
for (const d of out.diagnostics) console.log("// " + formatDiagnostic(d));
console.log(`// transform: ${ms.toFixed(1)} ms (first file pays the design system's warm-up)`);
