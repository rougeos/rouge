import { controller } from "@rouge-kit/react";
import { appsService, followService, useSystemValue, type AppJob, type AppJobs, type OwnSource, type SystemValue } from "@rouge-kit/system";
import { storeRequests } from "./useStoreActions.ts";

export interface StoreJobsController {
  /** One reply for jobs and automatic updates. Only on or off confirms
   *  the setting. "not-readable" means updates pause until it is set again. */
  readonly snapshot: SystemValue<AppJobs>;
  /** Every retained job for this app. A specific source requires an exact match. */
  readonly page: readonly AppJob[] | undefined;
}

export interface StoreJobsSource extends OwnSource<AppJobs> {
  readonly requests: ReturnType<typeof storeRequests>;
  /** An unanswered first Watch and a dropped one both read as unknown. */
  readonly interruptions: number;
}

/** Create once per Store process and pass the same instance to every window.
 *  Kit shares the Watch by family and name, but only this instance owns the
 *  app requests and their cleanup when the last reader leaves. Reconnecting
 *  repeats only the read. */
export function storeJobs(follow = followService): StoreJobsSource {
  let interruptions = 0;
  const requests = storeRequests();
  return {
    requests,
    family: "store.jobs",
    name: "store.jobs",
    get interruptions() { return interruptions; },
    observe(onValue, onNoService, onUnknown) {
      interruptions = 0;
      let current: AbortController;
      let retry: ReturnType<typeof setTimeout>;
      let delay = 1_000;

      async function connect() {
        current = new AbortController();
        const { signal } = current;
        let previous: string | undefined;
        const end = await follow(appsService.watch, {}, {
          signal,
          onProgress: snapshot => {
            if (signal.aborted) return;
            delay = 1_000;
            // Ignore heartbeats, but never merge rows or keep a high-water
            // mark. A background download can start over between answers.
            const text = JSON.stringify(snapshot);
            if (text === previous) return;
            previous = text;
            onValue(snapshot);
          },
        });
        if (signal.aborted) return;
        current.abort();
        interruptions++;
        retry = setTimeout(connect, delay);
        delay = Math.min(delay * 2, 30_000);
        if (end.kind === "notSent" && end.reason === "noService") onNoService();
        else onUnknown();
      }

      void connect();
      return () => {
        requests.close();
        clearTimeout(retry);
        current.abort();
      };
    },
  };
}

export const useStoreJobs = controller(function useStoreJobs(
  source: OwnSource<AppJobs>, page?: { readonly id: string; readonly source?: string },
): StoreJobsController {
  const snapshot = useSystemValue(source);
  const matches = snapshot.kind === "value" && page ? snapshot.value.jobs.filter(job =>
    job.appId.kind === "value" && job.appId.value === page.id &&
    (page.source === undefined || job.source === page.source),
  ) : undefined;
  return { snapshot, page: matches };
});
