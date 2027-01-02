// Cosmos, second design (T2058): the tabs on the left with a palette, or across the top with an
// address bar. The pages are made up.
import type { FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { Column, Preview } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { Browser } from "./browser.tsx";
import { MANY_PROFILES, PAGES, PROFILES } from "./sample.ts";

//
// Style.
//

const Both = tiwi(Column)`
  gap-6
`;

//
// Component.
//

const TryIt: FC = () => {
  const { tabs, profiles, isFullScreen } = useKnobs({
    tabs: knob("top", ["top", "left"]), profiles: knob("two", ["two", "one"]), isFullScreen: false,
  });

  // (Another number of profiles starts the example again.)
  return (
    <Browser
      key={profiles}
      pages={PAGES}
      profiles={profiles === "two" ? PROFILES : ONE_PROFILE}
      isOnLeft={tabs === "left"}
      isFullScreen={isFullScreen}
    />
  );
};

//
// Entries.
//

const ONE_PROFILE = PROFILES.slice(0, 1);

const LOADS = Object.fromEntries(PROFILES[0]!.tabs.filter((tab, at) => tab.id === PROFILES[0]!.current || at === 2).map(tab => [tab.id, 0.65]));

const WINDOW = { group: "Prototypes/Cosmos", size: [1128, 748] as [number, number], padding: 24, background: "sunken" } as const;

export const Try = entry("Cosmos: Try it", () => <TryIt />, WINDOW);

export const Left = entry("Cosmos: Tabs on the left", () => <Browser pages={PAGES} profiles={PROFILES} isOnLeft />, WINDOW);

export const Top = entry("Cosmos: Tabs on top", () => <Browser pages={PAGES} profiles={PROFILES} isOnLeft={false} />, WINDOW);

export const OneProfile = entry(
  "Cosmos: One profile",
  () => (
    <Both>
      <Browser pages={PAGES} profiles={ONE_PROFILE} isOnLeft={false} />
      <Browser pages={PAGES} profiles={ONE_PROFILE} isOnLeft />
    </Both>
  ),
  { ...WINDOW, size: [1128, 1472] },
);

export const Bookmarks = entry(
  "Cosmos: The bookmarks menu",
  () => <Preview><Browser pages={PAGES} profiles={PROFILES} isOnLeft={false} previewFolder="trip" /></Preview>,
  // (Room at the side for the folder's own menu.)
  { ...WINDOW, size: [1328, 748] },
);

export const Hidden = entry(
  "Cosmos: The sidebar hidden",
  () => (
    <Both>
      <Browser pages={PAGES} profiles={PROFILES} isOnLeft previewSidebar="hidden" />
      <Browser pages={PAGES} profiles={PROFILES} isOnLeft previewSidebar="peeking" />
    </Both>
  ),
  { ...WINDOW, size: [1128, 1472] },
);

export const FullScreen = entry(
  "Cosmos: Full screen, the sidebar hidden",
  () => <Browser pages={PAGES} profiles={PROFILES} isOnLeft isFullScreen previewSidebar="hidden" />,
  { ...WINDOW, size: [1080, 700], padding: 0 },
);

export const Loading = entry(
  "Cosmos: Loading",
  () => (
    <Both>
      <Browser pages={PAGES} profiles={PROFILES} isOnLeft={false} previewLoads={LOADS} />
      <Browser pages={PAGES} profiles={PROFILES} isOnLeft previewLoads={LOADS} />
    </Both>
  ),
  { ...WINDOW, size: [1128, 1472] },
);

// In a preview the palette is not modal: a still has no keyboard to give it.
export const Palette = entry(
  "Cosmos: The palette",
  () => <Preview><Browser pages={PAGES} profiles={PROFILES} isOnLeft isPaletteInitiallyOpen /></Preview>,
  WINDOW,
);

export const Many = entry(
  "Cosmos: Many tabs",
  () => (
    <Both>
      <Browser pages={PAGES} profiles={MANY_PROFILES} isOnLeft />
      <Browser pages={PAGES} profiles={MANY_PROFILES} isOnLeft={false} />
    </Both>
  ),
  { ...WINDOW, size: [1128, 1472] },
);
