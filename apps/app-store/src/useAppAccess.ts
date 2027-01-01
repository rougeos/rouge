import { useEffect, useMemo, useReducer, useState } from "react";
import { controller } from "@rouge-kit/react";
import {
  appsService, callService,
  type GivenPermission, type InstalledAccess, type InstalledApp, type OfferedApp, type ServiceResult,
} from "@rouge-kit/system";

export interface AccessSelection {
  readonly id: string;
  /** A catalogue may only know the source. Look then identifies the build. */
  readonly offer?: {
    readonly source: string;
    readonly commit?: string;
    /** Which catalogue of the source was there. Another one asks again. */
    readonly edition?: string;
  };
  /** The copy that runs, from List. It may come from a different source. */
  readonly installed?: Pick<InstalledApp, "id" | "place" | "source" | "commit">;
}

type Report<T> =
  | { readonly kind: "loading" }
  | { readonly kind: "changed" }
  | ServiceResult<T & {
    /** Requests in the package, including rights already given to every app.
     *  Undefined when the service has no answer. Says nothing about prompts at runtime. */
    readonly hasRequests: boolean | undefined;
    /** Grants except the image's shared GTK styles. Undefined without a report. */
    readonly summaryGrants: readonly GivenPermission[] | undefined;
  }>;

export interface AppAccessController {
  readonly offered: Report<OfferedApp> | undefined;
  readonly installed: Report<InstalledAccess> | undefined;
  readonly reload: () => void;
}

interface Request<T> {
  readonly id: string;
  readonly source: string;
  readonly commit?: string;
  readonly place?: InstalledApp["place"];
  readonly read: (signal: AbortSignal) => Promise<ServiceResult<T>>;
}

function useReport<T extends OfferedApp | InstalledAccess>(request: Request<T> | undefined): Report<T> | undefined {
  const [last, setLast] = useState<{ readonly request: Request<T>; readonly report: Report<T> }>();

  useEffect(() => {
    if (!request) return;
    const reading = new AbortController();
    void request.read(reading.signal).then(result => {
      if (reading.signal.aborted) return;
      if (result.kind !== "done") {
        setLast({ request, report: result });
        return;
      }
      let app = result.value;
      if (app.id !== request.id || app.source !== request.source || !app.commit ||
          (request.commit !== undefined && app.commit !== request.commit) ||
          ("place" in app && app.place !== request.place)) {
        setLast({ request, report: { kind: "changed" } });
        return;
      }
      // Software gets the defaults when the person's answers are withheld.
      // Keep the verified copy, but don't present defaults as current access.
      if ("access" in app && app.access.kind === "value" &&
          app.isFirstStart.kind === "missing" && app.isFirstStart.reason === "not-known") {
        app = { ...app, access: { kind: "missing", reason: "not-known" } };
      }
      // Keep the details even when the rules are unreadable. A refused
      // request can have a granted part. Both lists stay exactly as Kit read them.
      const rights = "permissions" in app ? app.permissions : app.access;
      const permissions = rights.kind === "value" ? rights.value : undefined;
      const hasRequests = permissions && (permissions.refused.length > 0 || permissions.gets.some(item => item.isAsked));
      const summaryGrants = permissions?.gets.filter(({ from, isAsked, what }) => !(
        from === "image" && isAsked === false && what.kind === "folder" && what.level === "read" &&
        what.onlyIf.length === 0 && (what.name === "xdg-config/gtk-3.0/gtk.css" || what.name === "xdg-config/gtk-4.0/gtk.css")
      ));
      setLast({ request, report: { kind: "done", value: { ...app, hasRequests, summaryGrants } } });
    });
    return () => reading.abort();
  }, [request]);

  // A changed selection must hide the old answer on this render, before
  // cleanup runs. Returning to the same build creates a fresh request too.
  if (!request) return undefined;
  return last?.request === request ? last.report : { kind: "loading" };
}

export const useAppAccess = controller(function useAppAccess(
  selection: AccessSelection | undefined,
  call: typeof callService = callService,
): AppAccessController {
  const [revision, reload] = useReducer((n: number) => n + 1, 0);
  const id = selection?.id;
  const source = selection?.offer?.source;
  const commit = selection?.offer?.commit;
  const edition = selection?.offer?.edition;
  const copy = selection?.installed;
  const offered = useMemo<Request<OfferedApp> | undefined>(() => {
    if (!id || !source) return undefined;
    return { id, source, commit, read: signal => call(appsService.look, { id, source }, { signal }) };
  }, [call, id, source, commit, edition, revision]);
  const installed = useMemo<Request<InstalledAccess> | undefined>(() => {
    if (!id || copy?.id !== id) return undefined;
    return {
      id, source: copy.source, commit: copy.commit, place: copy.place,
      read: signal => call(appsService.access, { id }, { signal }),
    };
  }, [call, id, copy?.id, copy?.source, copy?.commit, copy?.place, revision]);

  return { offered: useReport(offered), installed: useReport(installed), reload };
});
