import { realOf, fake, type Fake } from "@rouge-kit/react";
import { appsService, type AppsServiceError } from "@rouge-kit/system";
import { marketSession, useMarket } from "./useMarket.ts";

// A made-up apps service for the canvas: the page and its controllers are the app's own, over
// answers that go by like those of an install (T3094). Nothing of it is in the app.

export const EXAMPLE = "org.example.Maps";
const SOURCE = { name: "flatport", title: "Flatport", ours: true, state: "on", branch: "stable", mark: "first",
  catalogue: { path: "/generated/catalog", asked: 50, mark: "edition", source_mark: "first" } };
const OTHER_SOURCE = { ...SOURCE, name: "flathub", title: "Flathub", ours: false };
/** What a maps app of this kind asks for. */
const PERMISSIONS = {
  gets: [{ kind: "share", name: "network" }, { kind: "socket", name: "wayland" }, { kind: "device", name: "dri" }]
    .map(what => ({ what, from: "app", asked: true })),
  refused: [],
};
const OFFER = { id: EXAMPLE, source: "flatport", branch: "stable", commit: "c1", name: "Maps", version: "4.2",
  can: "yes", disk: 400_000_000, download: 120_000_000, brings: [], permissions: PERMISSIONS, asks: ["location"] };
const COPY = { id: EXAMPLE, name: "Maps", source: "flatport", branch: "stable", commit: "c1", place: "account",
  installation: "first", disk: 400_000_000, in_image: false, running: false, update: false, others: [] };

/** Apps that the person has besides, for Library to list them. */
export const OTHERS = ["Sketch", "Tally", "Tunes"].map(name => ({ ...COPY, id: `org.example.${name}`, name }));

export type ExampleStep =
  | { readonly step: "waiting" | "preparing" | "installing" }
  | { readonly step: "downloading"; readonly percent: number }
  | { readonly step: "failed"; readonly error: AppsServiceError };

/** What the usable entry plays: the first press fails on the way, the next ones succeed. */
const PLAYED: readonly (readonly [number, ExampleStep | { readonly step: "done" }])[] = [
  [600, { step: "waiting" }], [900, { step: "preparing" }],
  ...[0, 8, 17, 29, 41, 52].map(percent => [350, { step: "downloading", percent }] as const),
];
const FAILING = [...PLAYED, [500, { step: "failed", error: "Failed" }] as const];
const SUCCEEDING = [...PLAYED,
  ...[63, 78, 91, 100].map(percent => [350, { step: "downloading", percent }] as const),
  [1200, { step: "installing" }] as const, [1500, { step: "done" }] as const];

/** The copy that List has where the service refuses because the person has the app. */
function copyBehind(step: ExampleStep | undefined) {
  if (step?.step !== "failed") return undefined;
  if (step.error === "AlreadyInstalled") return COPY;
  if (step.error === "OtherSource") return { ...COPY, source: OTHER_SOURCE.name };
  if (step.error === "InImage") return { ...COPY, place: "image", in_image: true };
}

function services(start?: ExampleStep, others: readonly object[] = []) {
  const had = copyBehind(start);
  let jobs: object[] = [];
  let isInstalled = false;
  let presses = 0;
  let number = 0;
  let publish = () => {};
  const job = (state: object) => ({ job: `i${number}`, kind: "install", id: EXAMPLE, source: "flatport", by: "person",
    changed: false, restart: false, ...state });
  const call = (method: unknown, _: unknown, { signal }: { signal: AbortSignal }) => {
    const done = (fields: object) => Promise.resolve({ kind: "done" as const,
      value: (method as typeof appsService.list).read(fields as never) });
    if (method === appsService.list) {
      const copy = had ?? (isInstalled ? COPY : undefined);
      return done({ apps: copy ? [...others, copy] : others,
        sources: had?.source === OTHER_SOURCE.name ? [SOURCE, OTHER_SOURCE] : [SOURCE],
        image_apps: "known", sources_mark: "v1" });
    }
    if (method === appsService.access) {
      const { id, place, source, branch, commit } = had ?? COPY;
      return done({ id, place, source, branch, commit, access: PERMISSIONS, first_start: false, asks: [] });
    }
    if (method === appsService.look) return done(OFFER);
    if (method === appsService.install) {
      number += 1;
      let wait = 0;
      for (const [after, state] of presses++ ? SUCCEEDING : FAILING) {
        wait += after;
        setTimeout(() => {
          if (signal.aborted) return;
          isInstalled ||= state.step === "done";
          jobs = [job(state)];
          publish();
        }, wait);
      }
      return done({ job: `i${number}` });
    }
    // What the examples do not need stays unanswered.
    return new Promise<never>(() => {});
  };
  const follow = (method: unknown, _: unknown, { onProgress }: { onProgress: (value: never) => void }) => {
    if (method === appsService.watch) {
      publish = () => onProgress(appsService.watch.read({ jobs, updates: "on", sources_mark: "v1" } as never) as never);
      queueMicrotask(publish);
    }
    return new Promise<never>(() => {});
  };
  const read = async (_: unknown, arch: string) =>
    [{ bundle: `app/${EXAMPLE}/${arch}/stable`, name: "Maps", summary: "Find your way, also without a network" }];
  const market = marketSession("manage", call as never, follow as never, read as never);
  if (start) {
    number = 1;
    jobs = [job(start)];
    // As after the person's press.
    market.source.requests.put({
      kind: "install", build: { id: EXAMPLE, source: "flatport", commit: "c1" }, name: "Maps",
      selection: { id: EXAMPLE, offer: { source: "flatport", commit: "c1" }, sourceMark: "first" },
      reply: { kind: "done", value: { job: "i1" } }, isPending: true,
      failed: start.step === "failed" ? appsService.watch.read(
        { jobs, updates: "on", sources_mark: "v1" } as never).jobs[0] : undefined,
    });
  }
  return market;
}

/** The app over the made-up service. `isOnPage`: the example app's page is the one shown. */
export function installFakes(start?: ExampleStep, others?: readonly object[]): readonly Fake[] {
  let market: ReturnType<typeof services> | undefined;
  return [fake(useMarket, route => {
    market ??= services(start, others);
    const selection = route.section === "search" && !route.selection && route.query === "maps"
      ? { id: EXAMPLE, offer: { source: "flatport", commit: "c1" }, sourceMark: "first" } : route.selection;
    return realOf(useMarket)({ ...route, selection }, market);
  })];
}
