import { useEffect, useReducer, useState } from "react";
import { controller } from "@rouge-kit/react";
import {
  appsService, callService, type AppSource, type InstalledApp, type InstalledApps, type ServiceResult,
} from "@rouge-kit/system";
import { useAppAccess, type AccessSelection, type AppAccessController } from "./useAppAccess.ts";

type Selection = Pick<AccessSelection, "id" | "offer">;
type Failure = Exclude<ServiceResult<InstalledApps>, { kind: "done" }>;

export interface StoreInventoryController {
  /** The last list can still be shown while stale, but only a fresh one supplies a page. */
  readonly inventory: InstalledApps | undefined;
  readonly isLoading: boolean;
  readonly isStale: boolean;
  readonly failure: Failure | undefined;
  readonly page: {
    readonly selection: Selection;
    /** The chosen source may be missing, turned off, or different from the installed one. */
    readonly source: AppSource | undefined;
    readonly installed: InstalledApp | undefined;
    readonly offered: AppAccessController["offered"];
    readonly access: AppAccessController["installed"];
  } | undefined;
  /** Read again after catalog, installation or grant changes, even for the same commit. */
  readonly reload: () => void;
}

interface Read {
  readonly revision: number;
  readonly call: typeof callService;
  readonly inventory: InstalledApps | undefined;
  readonly failure: Failure | undefined;
}

export const useStoreInventory = controller(function useStoreInventory(
  selection: Selection | undefined,
  call: typeof callService = callService,
): StoreInventoryController {
  const [revision, reload] = useReducer((n: number) => n + 1, 0);
  const [last, setLast] = useState<Read>();
  useEffect(() => {
    const reading = new AbortController();
    void call(appsService.list, {}, { signal: reading.signal }).then(result => {
      if (reading.signal.aborted) return;
      if (result.kind === "done") {
        setLast({ revision, call, inventory: result.value, failure: undefined });
      } else {
        setLast(previous => ({
          revision, call, inventory: previous?.call === call ? previous.inventory : undefined, failure: result,
        }));
      }
    });
    return () => reading.abort();
  }, [call, revision]);

  const inventory = last?.call === call ? last.inventory : undefined;
  const isLoading = last?.call !== call || last.revision !== revision;
  const failure = isLoading ? undefined : last.failure;
  const isStale = inventory !== undefined && (isLoading || failure !== undefined);

  // Withdraw both requests on the first render of a reload. Even when List
  // returns the same builds, the catalog or the person's grants may differ.
  const active = inventory && !isStale ? selection : undefined;
  const source = active && inventory?.sources.find(item => item.name === active.offer?.source);
  const installed = active && inventory?.apps.find(app => app.id === active.id);
  const { offered, installed: access } = useAppAccess(active && {
    id: active.id, offer: source?.isOn ? active.offer : undefined, installed,
  }, call);
  const page = active && { selection: active, source, installed, offered, access };
  return { inventory, isLoading, isStale, failure, page, reload };
});
