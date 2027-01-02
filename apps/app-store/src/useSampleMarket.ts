import { useEffect, useMemo, useState } from "react";
import { useCatalog } from "./useCatalog.ts";
import { sampleIcon } from "./sampleIcon.ts";

import type { Action, Examples, Listing, MarketController, MarketState } from "./useMarket.ts";

const stages = ["waiting", "preparing", "downloading", "installing"] as const;
// A simulated queue belongs to the sample window. Changing pages leaves it running.
export function useSampleMarket(sample?: Examples): MarketController {
  const local = useCatalog();
  const apps = useMemo(() => {
    if (!local.apps) return;
    const originals: Listing[] = local.apps.map(app => ({
      id: app.id,
      name: app.name,
      summary: app.summary ?? "",
      description: app.description,
      license: app.license,
      isSystem: app.source === "system",
      requests: app.source !== "system" ? app.requests : undefined,
      category: app.source === "system" ? 7 : 3,
      icon: sampleIcon(app.source === "system" ? 10 : 9),
    }));
    return [...(sample?.items ?? []), ...originals];
  }, [local.apps, sample]);
  // This example has one download left in an automatic group. A handoff
  // changes who controls the group, never the job or its download timer.
  const [market, setMarket] = useState<MarketState>(() => ({
    state: sample?.initial ?? {},
    recent: sample?.recent ?? [],
    jobs: sample?.automatic
      ? [{ id: sample.automatic.app, stage: "downloading", group: sample.automatic, downloadPercent: sample.automatic.downloadPercent }]
      : [],
  }));
  const [owner, setOwner] = useState<"automatic" | "requested" | "person">("automatic");
  const active = market.jobs[0];
  useEffect(() => {
    if (owner !== "requested") return;
    // Simulate the matching receipt followed by the same group becoming personal.
    const timer = setTimeout(() => setOwner("person"), 650);
    return () => clearTimeout(timer);
  }, [owner]);
  useEffect(() => {
    if (!active) {
      return;
    }
    // Allow time to take over the automatic job. A download started by hand
    // runs from zero in about five seconds, then installation has no total.
    const percent = active.stage === "downloading" ? active.downloadPercent : undefined;
    const delay = active.stage === "removing" ? 1400 : active.stage === "installing" ? 2200 : active.stage !== "downloading" ? 1100
      : percent === undefined ? 2600 : active.group ? 400 : 250;
    const timer = setTimeout(() => {
      setMarket(old => {
        if (old.jobs[0] !== active) {
          return old;
        }
        const remaining = old.jobs.slice(1);
        const failed = old.failed?.filter(id => id !== active.id);
        if (active.stage === "removing") {
          return {
            state: { ...old.state, [active.id]: "removed" },
            recent: old.recent.filter(update => update.app.id !== active.id),
            jobs: remaining,
            failed,
          };
        }
        // The first install of an app fails on the way, where the entry asks for it.
        if (sample?.failsOnce && percent !== undefined && percent >= 40 && !old.state[active.id] && !old.failed?.includes(active.id)) {
          return { ...old, jobs: remaining, failed: [...old.failed ?? [], active.id] };
        }
        if (percent !== undefined && percent < 100) {
          const downloadPercent = Math.min(100, percent + (active.group ? 2 : 5));
          return { ...old, jobs: [{ ...active, downloadPercent }, ...remaining] };
        }
        const next = stages[stages.findIndex(stage => stage === active.stage) + 1];
        const app = apps?.find(item => item.id === active.id);
        if (next) {
          const downloadPercent = next === "downloading" && app?.size ? 0 : undefined;
          return { ...old, jobs: [{ ...active, stage: next, downloadPercent }, ...remaining] };
        }
        // Only a completed update belongs in history. A retry after Cancel
        // can still leave the running copy waiting for its next launch.
        const isUpdate = old.state[active.id] === "new";
        const needsRestart = isUpdate && sample?.automatic?.app === active.id && sample.automatic.needsRestart;
        return {
          state: { ...old.state, [active.id]: needsRestart ? "ready" : "installed" },
          recent: isUpdate && app
            ? [{ app, daysAgo: 0 }, ...old.recent.filter(update => update.app.id !== active.id)]
            : old.recent,
          jobs: remaining,
          failed,
        };
      });
    }, delay);
    return () => clearTimeout(timer);
  }, [active, apps, sample]);
  function change(id: string, action: Action) {
    if (!sample) {
      return;
    }
    setMarket(old => {
      const job = old.jobs.find(item => item.id === id);
      if (job?.group || job?.stage === "installing" || job?.stage === "removing") {
        return old;
      }
      if (action === "start") {
        return job ? old : { ...old, jobs: [...old.jobs, { id, stage: "waiting" }] };
      }
      const jobs = old.jobs.filter(item => item.id !== id);
      if (action === "cancel") {
        return { ...old, jobs, failed: old.failed?.filter(item => item !== id) };
      }
      return { ...old, jobs: [...jobs, { id, stage: "removing" }] };
    });
  }
  const group = active?.group && active.stage === "downloading" ? {
    isAutomatic: owner !== "person",
    updateNow: owner === "automatic" ? () => setOwner("requested") : undefined,
    cancel: owner === "person" ? () => setMarket(old =>
      old.jobs[0]?.group === active.group && old.jobs[0]?.stage === "downloading"
        ? { ...old, jobs: old.jobs.slice(1) } : old) : undefined,
  } : undefined;
  return { apps, sample, ...market, isOffline: sample?.isOffline, group, change };
}
