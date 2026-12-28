// Permission requests come from package metadata. Only the OS can report grants (T508).
import { controller } from "@rouge-kit/react";
import { CATALOG } from "./catalog.generated.ts";
import { permissionRequests } from "./permissionRequests.ts";

interface AppMetadata {
  readonly id: string;
  readonly name: string;
  readonly summary?: string;
  readonly description?: string;
  readonly license?: string;
}

export type CatalogApp = AppMetadata & (
  | {
      readonly source: "flatpak" | "example";
      /** Absent metadata is different from a manifest with no requests. */
      readonly requests: readonly string[] | undefined;
    }
  | {
      readonly source: "system";
      readonly opens: readonly string[];
      readonly opensWithin: string | undefined;
      readonly runsWithoutWindow: boolean;
    }
);

export interface CatalogController {
  /** Before the first catalog is available, there is no list to search. */
  readonly apps: readonly CatalogApp[] | undefined;
}

// Read each manifest once. Typing and changing selection keep the same app objects.
const APPS: readonly CatalogApp[] = CATALOG.map(app => {
  if (app.source === "system") {
    return app;
  }
  const { requestGroups, ...metadata } = app;
  return { ...metadata, requests: permissionRequests(requestGroups) };
});

export const useCatalog = controller(function useCatalog(): CatalogController {
  return { apps: APPS };
});
