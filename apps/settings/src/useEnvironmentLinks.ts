// An installed app can have no answer yet. Only the environments service knows
// its links, in the order that decides where commands run (T2726, D457).
import { useContext, useLayoutEffect, useState } from "react";
import { addWindowSignalListener, controller, SurfaceContext } from "@rouge-kit/react";
import {
  apps,
  appsService,
  callService,
  cleaned,
  current,
  followAppChanges,
  foreignName,
  isolated,
  readApp,
  useSystemValue,
  watch,
  type InstalledApp,
  type SystemValue,
} from "@rouge-kit/system";
import {
  environmentLinks,
  type AppLink,
  environmentLinksService,
  type Environment,
  type EnvironmentLinksService,
  type LinkableAppsRead,
  type LinkRefusal,
  type LinksReadRefusal,
  type LinksState,
} from "@rouge-kit/system/environments";

//
// Types.
//

interface EnvironmentApp {
  readonly id: string;
  readonly name: string;
  /** As of the last inventory read. An unknown state cannot establish that the app closed. */
  readonly isRunning: boolean | undefined;
  /** Commands run in linked[0]. Never sort these by the environments' names or list order. */
  readonly linked: readonly string[];
  readonly hasRefused: boolean;
}

interface Change {
  readonly appId: string;
  readonly environmentId: string;
  readonly shouldLink: boolean;
}

export interface EnvironmentLinksController {
  readonly status: "loading" | "ready" | "refused" | "unsupported" | "unavailable" | "failed";
  readonly refusal: LinksReadRefusal | undefined;
  readonly environments: readonly Environment[];
  readonly apps: readonly EnvironmentApp[];
  readonly saving: Change | undefined;
  readonly problem: LinkRefusal | "changed" | "notKnown" | undefined;
  readonly changeLink: (appId: string, environmentId: string, shouldLink: boolean) => void;
  readonly refresh: () => void;
}

//
// Controller.
//

const readers = {
  links: environmentLinks,
  linkableApps: environmentLinksService.linkableApps,
  names: apps.names,
  list: (signal: AbortSignal) => callService(appsService.list, {}, { signal }),
  follow: followAppChanges,
  readApp,
};

const loading: EnvironmentLinksController = {
  status: "loading",
  refusal: undefined,
  environments: [],
  apps: [],
  saving: undefined,
  problem: undefined,
  changeLink: () => {},
  refresh: () => {},
};

// What the page takes from a reading of the links. A download's bytes make a new reading each
// second, with the same answer here: it must not start the page over.
function linksKey(reading: SystemValue<LinksState>) {
  if (reading.kind !== "value") {
    return reading.kind;
  }
  if (reading.value.kind === "refused") {
    return `refused ${reading.value.reason}`;
  }
  const { apps, environments } = reading.value;
  return JSON.stringify([apps, environments.map(({ id, name, color }) => [id, name, color])]);
}

function sameInstallation(before: InstalledApp, now: InstalledApp) {
  return (
    before.id === now.id &&
    before.place === now.place &&
    before.source === now.source &&
    before.commit === now.commit &&
    (before.place === "image" ||
      (before.installation.kind === "value" &&
        now.installation.kind === "value" &&
        before.installation.value === now.installation.value))
  );
}

export const useEnvironmentLinks = controller(function useEnvironmentLinks(
  writer: Record<"link" | "unlink", EnvironmentLinksService["link"]>,
  source: typeof readers = readers,
): EnvironmentLinksController {
  const surface = useContext(SurfaceContext);
  const names = useSystemValue(source.names);
  const [page, setPage] = useState(loading);

  useLayoutEffect(() => {
    let request = new AbortController();
    // Checking every package is expensive. Reuse even an in-flight read across
    // link updates and focus changes, until the installation changes or Retry.
    let eligibility:
      | {
          installed: ReadonlyMap<string, InstalledApp>;
          request: AbortController;
          answer: Promise<LinkableAppsRead>;
        }
      | undefined;
    let isRefreshing = false;
    let isSaving = false;
    let problem: EnvironmentLinksController["problem"];
    // Of the reading that the page was last made from. None while a new one is asked for.
    let shown: string | undefined;
    // The ready page that is on the screen, with what it answers. It stays there while things are
    // read again, and a reading with the same answer leaves it: no flicker, and an open question
    // and its press hold. What a press goes by is always the newest reading.
    let onScreen: { readonly page: EnvironmentLinksController; answer: string | undefined } | undefined;
    let facts:
      | {
          readonly installed: readonly InstalledApp[];
          readonly links: ReadonlyMap<string, AppLink>;
          readonly reading: SystemValue<LinksState>;
          readonly holds: (id: string) => boolean;
        }
      | undefined;
    let isClosed = false;

    function replace() {
      request.abort();
      request = new AbortController();
      return request.signal;
    }

    function forgetEligibility() {
      eligibility?.request.abort();
      eligibility = undefined;
    }

    function refresh() {
      if (!isSaving && !isRefreshing) {
        problem = undefined;
        void load(true);
      }
    }

    async function load(shouldRefresh: boolean) {
      const signal = replace();
      const retry = () => {
        if (!signal.aborted) {
          forgetEligibility();
          refresh();
        }
      };
      function fail(
        status: "refused" | "unsupported" | "unavailable" | "failed",
        refusal?: LinksReadRefusal,
      ) {
        onScreen = undefined;
        setPage({ ...loading, status, refusal, problem, refresh: retry });
      }

      if (!onScreen) {
        setPage({ ...loading, problem });
      }
      shown = undefined;
      isRefreshing = shouldRefresh;
      if (shouldRefresh) {
        const { isCurrent } = await source.links.refresh();
        if (signal.aborted) {
          return;
        }
        isRefreshing = false;
        if (!isCurrent) {
          return fail("failed");
        }
      }
      const reading = current(source.links.list);
      shown = linksKey(reading);
      if (reading.kind !== "value") {
        return fail(reading.kind === "noService" ? "unavailable" : "failed");
      }
      if (reading.value.kind === "refused") {
        return fail("refused", reading.value.reason);
      }

      const holds = changes.mark();
      const result = await source.list(signal);
      if (signal.aborted) {
        return;
      }
      if (result.kind === "notSent" && result.reason === "noService") {
        return fail("unavailable");
      }
      if (result.kind !== "done" || result.value.imageApps !== "known") {
        return fail("failed");
      }
      // A change made outside the apps service might have no notification.
      const inventory = result.value.apps;
      const previous = eligibility?.installed;
      if (
        !eligibility ||
        previous?.size !== inventory.length ||
        inventory.some((app) => {
          const before = previous.get(app.id);
          return !before || !sameInstallation(before, app);
        })
      ) {
        forgetEligibility();
        const scan = new AbortController();
        eligibility = {
          installed: new Map(inventory.map((app) => [app.id, app])),
          request: scan,
          answer: source.linkableApps({ signal: scan.signal }),
        };
      }
      const eligible = await eligibility.answer;
      if (signal.aborted) {
        return;
      }
      switch (eligible.kind) {
        case "unsupported":
          return fail("unsupported");
        case "noService":
          return fail("unavailable");
        case "refused":
          return fail("refused", eligible.reason);
        case "notRead":
          return fail("failed");
      }
      const allowed = new Set(eligible.apps);
      const installed = inventory.filter((app) => allowed.has(app.id));
      if (installed.some((app) => !holds(app.id))) {
        return fail("unavailable");
      }

      const links = new Map(reading.value.apps.map((app) => [app.id, app]));
      const environments = reading.value.environments.map(({ id, name, color }) => ({
        id,
        name: isolated(cleaned(name)),
        color,
      }));
      const shownApps = installed.map(({ id, isRunning }) => {
        const entry = links.get(id);
        return {
          id,
          name: id,
          isRunning,
          linked: entry?.environments.map((one) => one.id) ?? [],
          hasRefused: entry?.isRefused ?? false,
        };
      });
      facts = { installed, links, reading, holds };
      const answer = JSON.stringify([
        environments,
        shownApps,
        problem,
        installed.map((app) => [
          app.place,
          app.source,
          app.commit,
          app.place === "account" && app.installation,
        ]),
      ]);
      if (onScreen?.answer === answer) {
        return;
      }
      const ready: EnvironmentLinksController = {
        ...loading,
        status: "ready",
        problem,
        environments,
        apps: shownApps,
        refresh: () => {
          if (!isClosed && onScreen?.page === ready) {
            forgetEligibility();
            refresh();
          }
        },
        changeLink: (appId, environmentId, shouldLink) => {
          if (isClosed || isSaving || onScreen?.page !== ready || !facts) {
            return;
          }
          if (!appId || !environmentId || typeof shouldLink !== "boolean") {
            return;
          }
          if (!ready.environments.some((one) => one.id === environmentId)) {
            return;
          }
          const app = facts.installed.find((one) => one.id === appId);
          const isLinked =
            facts.links.get(appId)?.environments.some((one) => one.id === environmentId) ?? false;
          if (!app || isLinked === shouldLink) {
            return;
          }
          void save(app, { appId, environmentId, shouldLink }, facts);
        },
      };
      onScreen = { page: ready, answer };
      setPage(ready);

      async function save(
        app: InstalledApp,
        change: Change,
        { holds, reading }: NonNullable<typeof facts>,
      ) {
        const { appId, environmentId, shouldLink } = change;
        const saving = replace();
        isSaving = true;
        // The press may have cut a reading short.
        isRefreshing = false;
        problem = undefined;
        // Whatever is read next is shown, to take `saving` off the page.
        onScreen = { page: ready, answer: undefined };
        setPage({
          ...ready,
          saving: change,
          problem,
          changeLink: loading.changeLink,
          refresh: loading.refresh,
        });

        // A reinstall can leave both the app id and the build unchanged.
        const check = await source.readApp(appId, { signal: saving });
        if (saving.aborted) {
          return;
        }
        if (check.kind === "failed") {
          problem = "notSent";
        } else if (check.kind !== "installed" || !sameInstallation(app, check.app)) {
          forgetEligibility();
          problem = "changed";
        } else if (!holds(appId) || linksKey(current(source.links.list)) !== linksKey(reading)) {
          problem = "changed";
        } else {
          // An omitted environment would remove every link and forget a refusal.
          const answer = await (shouldLink
            ? writer.link(appId, environmentId)
            : writer.unlink(appId, environmentId));
          if (saving.aborted) {
            return;
          }
          if (answer.kind === "refused") {
            problem = answer.reason;
          }
          if (answer.kind === "notKnown") {
            problem = "notKnown";
          }
        }
        isSaving = false;
        // The writer asks for a reading but can time out waiting for it. Only
        // a current list can tell us the outcome. Never repeat the change.
        void load(true);
      }
    }

    const changes = source.follow(() => {
      forgetEligibility();
      if (!isSaving) {
        void load(true);
      }
    });
    const stop = watch(source.links.list, () => {
      if (!isRefreshing && !isSaving && linksKey(current(source.links.list)) !== shown) {
        void load(false);
      }
    });
    // The shared watch follows installation changes. Recheck which apps are
    // running when returning to this window, as well as after a link changes.
    const unfocus =
      surface &&
      addWindowSignalListener(({ kind }) => {
        if (kind === "focus") {
          refresh();
        }
      }, surface);
    refresh();
    return () => {
      isClosed = true;
      request.abort();
      forgetEligibility();
      unfocus?.();
      stop();
      changes.stop();
    };
  }, [writer, source, surface]);

  if (names.kind !== "value") {
    return page;
  }
  return {
    ...page,
    apps: page.apps.map((app) => ({
      ...app,
      name: foreignName(names.value.names.get(app.id)) ?? app.id,
    })),
  };
});
