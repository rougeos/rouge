import { useMemo } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { AppStore } from "./appStore.tsx";
import { useCatalog } from "./useCatalog.ts";
import { useSampleMarket } from "./useSampleMarket.ts";
import { useMarket } from "./useMarket.ts";
import { sampleMarket } from "./sampleMarket.ts";

//
// Constants.
//

const SETTINGS = { group: "Apps/Software", size: [1072, 772], padding: 24, background: "sunken" } as const;
const COMPACT = { ...SETTINGS, size: [688, 408] } as const;
const SAMPLE = fake(useMarket, () => useSampleMarket());
export const MANY: readonly Fake[] = [fake(useMarket, () => useSampleMarket(useMemo(sampleMarket, [])))];
const AUTOMATIC: readonly Fake[] = [fake(useMarket, () => useSampleMarket(useMemo(() => {
  const market = sampleMarket();
  const app = "org.example.Tally";
  market.initial["org.example.Paperplane"] = "installed";
  market.initial[app] = "new";
  return { ...market, automatic: { app, downloadPercent: 42, needsRestart: true } };
}, [])))];
const FIRST: readonly Fake[] = [SAMPLE, fake(useCatalog, () => ({ apps: undefined }))];
const EMPTY: readonly Fake[] = [SAMPLE, fake(useCatalog, () => ({ apps: [] }))];

const TERMINAL = "org.example.Shellfold";

// The sample with an app that needs to run commands (T3201), and knobs for what decides it.
function commandsFake(defaults: { developerMode: boolean; shellfold: string }): readonly Fake[] {
  return [fake(useMarket, () => {
    const { developerMode, administrator, shellfold } = useKnobs({
      developerMode: defaults.developerMode,
      administrator: true,
      shellfold: knob(defaults.shellfold, ["not installed", "installed", "linked"]),
    });
    const market = useSampleMarket(useMemo(sampleMarket, []));
    return {
      ...market,
      state: shellfold === "not installed" ? market.state : { [TERMINAL]: "installed" as const, ...market.state },
      commands: {
        isModeOn: developerMode,
        isAdministrator: administrator,
        linked: shellfold === "linked" ? [TERMINAL] : [],
        openSettings: () => {},
      },
    };
  })];
}

const WALK = commandsFake({ developerMode: false, shellfold: "not installed" });
const OFF = commandsFake({ developerMode: false, shellfold: "not installed" });
const ON = commandsFake({ developerMode: true, shellfold: "not installed" });

//
// Entries.
//

export const Catalog = entry("App catalog", () => (
  <Fakes fakes={MANY}><AppStore testID="appStore" /></Fakes>
), SETTINGS);

export const Narrow = entry("Narrow app catalog", () => (
  <Fakes fakes={MANY}><AppStore width={640} height={360} testID="appStore-narrow" /></Fakes>
), COMPACT);

export const Product = entry("Featured app", () => (
  <Fakes fakes={MANY}><AppStore defaultItem="org.example.StarAtlas" testID="appStore-product" /></Fakes>
), SETTINGS);

export const Small = entry("Narrow featured app", () => (
  <Fakes fakes={MANY}><AppStore width={640} height={360} defaultItem="org.example.StarAtlas" testID="appStore-small" /></Fakes>
), COMPACT);

export const Large = entry("Large app catalog", () => (
  <Fakes fakes={MANY}><AppStore defaultQuery="audio" testID="appStore-many" /></Fakes>
), SETTINGS);

export const Library = entry("Library", () => (
  <Fakes fakes={MANY}><AppStore defaultSection="library" testID="appStore-library" /></Fakes>
), SETTINGS);

export const Updates = entry("Updates", () => (
  <Fakes fakes={MANY}><AppStore defaultSection="updates" testID="appStore-updates" /></Fakes>
), SETTINGS);

export const Automatic = entry("Automatic update", () => (
  <Fakes fakes={AUTOMATIC}><AppStore defaultSection="updates" testID="appStore-automatic" /></Fakes>
), { ...SETTINGS, moving: true });

export const Refused = entry("Install refused", () => (
  <Fakes fakes={MANY}><AppStore defaultItem="org.example.Flicker" testID="appStore-refused" /></Fakes>
), SETTINGS);

export const Education = entry("Education", () => (
  <Fakes fakes={MANY}><AppStore defaultSection="learn" testID="appStore-education" /></Fakes>
), SETTINGS);

export const Audio = entry("Staged update", () => (
  <Fakes fakes={MANY}><AppStore defaultItem="org.example.Waveform" testID="appStore-ready" /></Fakes>
), SETTINGS);

export const Collection = entry("Music collection", () => (
  <Fakes fakes={MANY}><AppStore defaultSection="sound" testID="appStore-collection" /></Fakes>
), SETTINGS);

export const FirstRun = entry("Waiting for the first catalog", () => (
  <Fakes fakes={FIRST}><AppStore testID="appStore-first" /></Fakes>
), { ...SETTINGS, moving: true });

export const NoMatches = entry("No matches", () => (
  <Fakes fakes={MANY}><AppStore defaultQuery="abcdef" testID="appStore-nothing" /></Fakes>
), SETTINGS);

export const Empty = entry("Empty app catalog", () => (
  <Fakes fakes={EMPTY}><AppStore testID="appStore-empty" /></Fakes>
), SETTINGS);

const NEEDS = { ...SETTINGS, group: "Apps/Software/Developer Mode" } as const;

export const CommandsWalk = entry("From a search to the page", () => (
  <Fakes fakes={WALK}><AppStore defaultQuery="shell" testID="appStore-commands" /></Fakes>
), NEEDS);

export const CommandsOff = entry("An app that needs it, mode off", () => (
  <Fakes fakes={OFF}><AppStore defaultItem={TERMINAL} testID="appStore-commands-off" /></Fakes>
), NEEDS);

export const CommandsOn = entry("The same app, mode on", () => (
  <Fakes fakes={ON}><AppStore defaultItem={TERMINAL} testID="appStore-commands-on" /></Fakes>
), NEEDS);

export const CommandsOptional = entry("An app that works without it", () => (
  <Fakes fakes={OFF}><AppStore defaultItem="org.example.Lathe" testID="appStore-commands-optional" /></Fakes>
), NEEDS);
