import { askKinds } from "./openableKinds.ts";
import type { KindResult } from "./results.ts";

/**
 * For Settings: the apps for a kind, and the default among them, as `appsForFile` has them for a file of that
 * kind. `kind` is a MIME type by any of its names, `x-scheme-handler/https` for the web or
 * `x-scheme-handler/mailto` for mail. It may be text from a link: nothing of it comes back.
 */
export async function appsForKind(kind: string): Promise<KindResult> {
  const answer = await askKinds(kind);
  if (answer.kind === "unavailable") return answer;
  const [found] = answer.kinds;
  return found ? { kind: "apps", ...found } : { kind: "unknownKind" };
}
