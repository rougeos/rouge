// F14. Run beside the unmodified Kit reader and Store listings.ts, as the test user.
import { appsService } from "./appsService.ts";
import { callService } from "./serviceCall.ts";
import { catalogMarks, catalogSelection, resolveListings } from "./listings.ts";

const result = await callService(appsService.list, {}, { signal: AbortSignal.timeout(4000) });
if (result.kind !== "done") throw Error("List unavailable");
const cpu = { arm64: "aarch64", x64: "x86_64" }[process.arch];
if (!cpu) throw Error("Unexpected architecture");
console.log(JSON.stringify(["rouge-test", "rouge-test-two"].map(name => {
  const matches = result.value.sources.filter(s => s.name === name);
  const [source] = matches;
  if (matches.length !== 1 || !source.isOn || source.mark.kind !== "value" ||
      source.catalogue.kind !== "value" || source.catalogue.value.mark.kind !== "value")
    throw Error("Incomplete test fixture");
  // A candidate row, not a claim about the contents of the repository.
  const { rows } = resolveListings(source, cpu, [{ bundle: `app/org.rouge.Test/${cpu}/stable` }]);
  const usable = !!catalogMarks(source);
  if (rows.length !== Number(usable) || (usable && catalogSelection(rows[0])?.sourceMark !== source.mark.value))
    throw Error("Inconsistent Store selection");
  return usable;
})));
