import { useMemo } from "react";
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { appsService, type callService } from "@rouge-kit/system";
import { AppStore } from "./appStore.tsx";
import { useAppAccess } from "./useAppAccess.ts";
import { useMarket, type MarketController } from "./useMarket.ts";

//
// Constants.
//

const SETTINGS = { group: "Apps/Software", size: [1072, 872], padding: 24, background: "sunken" } as const;

/** An installed app's page over what the apps service answers Software: what the build asks for
 *  (T3053). Software is not told what the person answered. */
function installedPage(name: string, answer: object): Fake {
  const id = `org.example.${name.replaceAll(" ", "")}`;
  const build = { id, source: "flathub", branch: "stable", commit: "c1", place: "account" };
  const installed = appsService.list.read({
    apps: [{ ...build, name, installation: "first", disk: 148, in_image: false, running: false, update: false, others: [] }],
    sources: [], image_apps: "known",
  }).apps[0]!;
  // The app's own reading of the answer, as on a computer.
  const call = (async () => ({
    kind: "done", value: appsService.access.read({ ...build, first_start_missing: "not-for-you", ...answer }),
  })) as unknown as typeof callService;
  return fake(useMarket, () => {
    const { installed: access } = useAppAccess(useMemo(() => ({ id, installed }), []), call);
    const selected = { id, name, source: "flathub", publisher: "Flathub", summary: "", category: -1 };
    return {
      apps: [selected], sample: undefined, state: {}, jobs: [], recent: [], group: undefined, change: () => undefined,
      live: {
        store: {
          canManage: true, failure: undefined, isLoading: false, refreshState: undefined, reload: () => undefined,
          inventory: { imageApps: "known" },
          page: { selection: { id }, installed, isLookDeferred: false, offered: undefined, access, isCurrent: () => true },
        },
        actions: { catalogs: { isStale: false, isCurrent: () => true }, remove: () => undefined },
        updates: {}, selected, selectionFor: () => undefined, stateOf: () => "installed",
        total: 1, isReading: false, hasMissing: false, isRemovedButOpen: false, canCheckUpdates: false,
        hasActiveUpdate: false,
      },
    } as unknown as MarketController;
  });
}

const share = { kind: "share", name: "network" };
const MUCH = installedPage("Video Room", {
  asks: ["files", "camera", "microphone", "notifications"],
  access: {
    gets: [
      { what: share, from: "app", asked: true },
      { what: { kind: "socket", name: "wayland" }, from: "app", asked: true },
      { what: { kind: "socket", name: "pulseaudio" }, from: "app", asked: true },
      { what: { kind: "device", name: "dri" }, from: "app", asked: true },
    ],
    refused: [
      { what: { kind: "folder", name: "home", level: "write" }, part: [] },
      { what: { kind: "device", name: "all" }, part: [{ kind: "device", name: "dri" }] },
    ],
  },
});
const NOTHING = installedPage("Paper Clock", { asks: [], access: { gets: [], refused: [] } });
const UNKNOWN = installedPage("Old Ledger", { asks_missing: "not-readable", access_missing: "not-readable" });

const page = (of: Fake, testID: string) => (
  <Fakes fakes={[of]}>
    <AppStore defaultSection="library" defaultItem="org.example.Page" testID={testID} />
  </Fakes>
);

//
// Entries.
//

export const Much = entry("Installed app that asks for much", () => page(MUCH, "appStore-asks-much"), SETTINGS);

export const Nothing = entry("Installed app that asks for nothing", () => page(NOTHING, "appStore-asks-nothing"), SETTINGS);

export const Unknown = entry("Installed app whose permissions can’t be read", () => page(UNKNOWN, "appStore-asks-unknown"), SETTINGS);
