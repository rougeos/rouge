import { loadHost } from "@rouge-kit/react/platform";
import { kindApps, type KindsResult } from "./results.ts";

/** For Settings: every kind of file that an app opens, or that the person chose an app for, with its apps and
 *  its default. The web and mail are always there, first; then the kinds of file, folders among them. Read again
 *  at each call. Up to about 20 seconds, for a disk that does not answer. */
export function openableKinds(): Promise<KindsResult> {
  return askKinds(null);
}

/** One kind, in a list that is empty when the system has no such kind, or all of them. */
export async function askKinds(kind: string | null): Promise<KindsResult> {
  const host = loadHost();
  if (!host.appsForKinds) {
    throw new Error("the apps for kinds: the native module is older than @rouge-kit/apps; build it again");
  }
  const { unavailable, kinds } = await host.appsForKinds(kind);
  if (unavailable) return { kind: "unavailable", reason: unavailable };
  return { kind: "kinds", kinds: kinds.map(kindApps) };
}
