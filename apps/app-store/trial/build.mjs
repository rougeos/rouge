// T3101: builds Software three ways, as `kit-react build` does, and leaves the sources as they were.
// base: as it is. ctrl: one controller written with Effect. wide: that, and what a wider use loads.
// barrel: ctrl with the imports from "effect" itself, for its size.
import { copyFileSync, readFileSync, writeFileSync } from "node:fs";
import { bundle } from "../../../kit/packages/cli/node/build.mjs";

const out = "../../build/t3101";
const controller = "src/useCatalogImport.ts";
const main = "src/main.tsx";
const originals = [controller, main].map(file => [file, readFileSync(file, "utf8")]);
const trial = readFileSync("trial/useCatalogImport.ts", "utf8");
try {
  for (const variant of ["base", "ctrl", "wide", "barrel"]) {
    for (const [file, text] of originals) writeFileSync(file, text);
    if (variant !== "base") writeFileSync(controller, trial);
    if (variant === "barrel") {
      writeFileSync(controller, trial.replace(/import \* as Effect from "effect\/Effect";\nimport \* as Semaphore from "effect\/Semaphore";/,
        'import { Effect, Semaphore } from "effect";'));
    }
    if (variant === "wide") {
      copyFileSync("trial/wider.ts", "src/wider.ts");
      writeFileSync(main, `import { wider } from "./wider.ts";\nwider();\n` + originals[1][1]);
    }
    await bundle({ entry: main, outfile: `${out}/${variant}/app.mjs`, css: "src/app.css" });
  }
} finally {
  for (const [file, text] of originals) writeFileSync(file, text);
}
