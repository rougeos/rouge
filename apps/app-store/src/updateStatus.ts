// What Software can show from one List and one complete Watch answer (T851).
// A job can belong to any caller. Only the action controllers decide who may cancel it.
import { installationsOf, type AppJob } from "@rouge-kit/system";
import type { StoreInventoryController } from "./useStoreInventory.ts";
import type { StoreJobsController } from "./useStoreJobs.ts";

interface NamedJob {
  readonly job: string;
  readonly id: string;
  readonly source: string;
}

export interface ActiveJob extends NamedJob {
  readonly kind: "install" | "update" | "remove";
  readonly stage: "waiting" | "preparing" | "downloading" | "installing" | "removing";
  readonly isAutomatic: boolean;
  readonly downloadPercent?: number;
}

function isActive(row: AppJob): row is AppJob & { readonly step: ActiveJob["stage"] | "not-known" } {
  return row.step !== "done" && row.step !== "failed" && row.step !== "cancelled";
}

export function updateStatus(
  store: Pick<StoreInventoryController, "inventory" | "isStale">, snapshot: StoreJobsController["snapshot"],
) {
  const { inventory, isStale } = store;
  const watch = snapshot.kind === "value" ? snapshot.value : undefined;
  const rows = watch?.jobs ?? [];
  const ids = new Set<string>();
  const repeated = new Set<string>();
  for (const { job } of rows) {
    if (ids.has(job)) {
      repeated.add(job);
    }
    ids.add(job);
  }

  // A round has a separate row. Its percentage counts finished parts, not bytes,
  // and its presence says nothing about which app jobs belong to it.
  const active = rows.filter(isActive);
  const groups = active.filter(row => row.kind === "updateAll");
  const round = groups.length === 1 ? groups[0] : undefined;
  const group = round?.job && !repeated.has(round.job) && round.source === undefined &&
    round.appId.kind === "missing" && round.appId.reason === "many"
    ? { job: round.job, isAutomatic: round.by === "itself" } : undefined;
  const jobs = active.flatMap<ActiveJob>(row => {
    const { job, appId, source, kind, step } = row;
    if (!job || repeated.has(job) || appId.kind !== "value" || !source ||
        kind === "updateAll" || kind === "not-known" || step === "not-known") {
      return [];
    }
    // Only this step supplies a measured share. A download can restart at zero.
    const downloadPercent = step === "downloading" && row.percent >= 0 && row.percent <= 100 ? row.percent : undefined;
    return [{ job, id: appId.value, source, kind, stage: step, isAutomatic: row.by === "itself", downloadPercent }];
  });

  const installed = new Map(inventory?.apps.map(app => [app.id, app]));
  const enabled = new Set(inventory?.sources.filter(item => item.isOn).map(item => item.name));
  const isFresh = !!watch && !!inventory && !isStale && (watch.sourcesMark.kind === "missing" ||
    inventory.sourcesMark.kind === "missing" || watch.sourcesMark.value === inventory.sourcesMark.value);
  const knowsOpen = isFresh && watch.openMark.kind === "value" && inventory?.openMark.kind === "value" &&
    watch.openMark.value === inventory.openMark.value;

  function needsRestart(id: string, source: string | undefined) {
    const app = installed.get(id);
    return knowsOpen && source && app?.source === source && app.needsRestart.kind === "value"
      ? app.needsRestart.value : undefined;
  }

  function stateOf(id: string, source: string | undefined): "installed" | "ready" | "new" | undefined {
    const app = installed.get(id);
    if (!source || app?.source !== source) {
      return undefined;
    }
    // The same build can need a new language or an updated shared component.
    if (isFresh && inventory.imageApps === "known" && app.place === "account" && app.commit &&
        app.hasUpdate.kind === "value" && app.hasUpdate.value && installationsOf(app) && enabled.has(source) &&
        app.otherBranches.kind === "value" && app.otherBranches.value.every(branch => enabled.has(branch.source))) {
      return "new";
    }
    return needsRestart(id, source) ? "ready" : "installed";
  }

  // Watch gives newest jobs first, without completion dates or installation IDs.
  // Keep one result per app. Never carry a result across an observed removal
  // or reinstall, even if the new copy has the same source and build.
  const seen = new Set<string>();
  const recent = rows.flatMap<NamedJob>(row => {
    if (!isFresh || row.appId.kind !== "value" || row.step !== "done" ||
        (row.kind === "update" && !row.hasChanged)) {
      return [];
    }
    const id = row.appId.value;
    if (seen.has(id)) {
      return [];
    }
    seen.add(id);
    const app = installed.get(id);
    if (row.kind !== "update" || !row.job || repeated.has(row.job) || !row.source ||
        app?.source !== row.source || app.place !== "account" || !installationsOf(app)) {
      return [];
    }
    return [{ id, source: row.source, job: row.job }];
  });
  return { jobs, group, recent, stateOf, needsRestart };
}
