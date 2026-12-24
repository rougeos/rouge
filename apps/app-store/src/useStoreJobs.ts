import { controller } from "@rouge-kit/react";
import { appsService, followService, useSystemValue, type AppJob, type OwnSource, type SystemValue } from "@rouge-kit/system";

export interface StoreJobsController {
  /** The latest complete list. Match a request by job ID, even after it ends. */
  readonly jobs: SystemValue<readonly AppJob[]>;
  /** Every retained job for this app. A specific source requires an exact match. */
  readonly page: readonly AppJob[] | undefined;
}

// One source per Store process. Kit starts it for the first reader and stops it
// after the last. Only the read is repeated when the connection is lost.
export function storeJobs(follow = followService): OwnSource<readonly AppJob[]> {
  return {
    family: "store.jobs",
    name: "store.jobs",
    observe(onValue, onNoService, onUnknown) {
      let current: AbortController;
      let retry: ReturnType<typeof setTimeout>;
      let delay = 1_000;

      async function connect() {
        current = new AbortController();
        const { signal } = current;
        let previous: string | undefined;
        const end = await follow(appsService.watch, {}, {
          signal,
          onProgress: ({ jobs }) => {
            if (signal.aborted) return;
            delay = 1_000;
            // Ignore heartbeats, but never merge rows or keep a high-water
            // mark. A background download can start over between answers.
            const text = JSON.stringify(jobs);
            if (text === previous) return;
            previous = text;
            onValue(jobs);
          },
        });
        if (signal.aborted) return;
        current.abort();
        retry = setTimeout(connect, delay);
        delay = Math.min(delay * 2, 30_000);
        if (end.kind === "notSent" && end.reason === "noService") onNoService();
        else onUnknown();
      }

      void connect();
      return () => {
        clearTimeout(retry);
        current.abort();
      };
    },
  };
}

export const useStoreJobs = controller(function useStoreJobs(
  source: OwnSource<readonly AppJob[]>, page?: { readonly id: string; readonly source?: string },
): StoreJobsController {
  const jobs = useSystemValue(source);
  const matches = jobs.kind === "value" && page ? jobs.value.filter(job =>
    job.appId.kind === "value" && job.appId.value === page.id &&
    (page.source === undefined || job.source === page.source),
  ) : undefined;
  return { jobs, page: matches };
});
