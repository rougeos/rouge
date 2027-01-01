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
  const { tabs } = useKnobs({ tabs: knob("left", ["left", "top"]) });

  return <Browser pages={PAGES} profiles={PROFILES} isOnLeft={tabs === "left"} />;
};

//
// Entries.
//

const WINDOW = { group: "Prototypes/Cosmos", size: [1128, 748] as [number, number], padding: 24, background: "sunken" } as const;

export const Try = entry("Cosmos: Try it", () => <TryIt />, WINDOW);

export const Left = entry("Cosmos: Tabs on the left", () => <Browser pages={PAGES} profiles={PROFILES} isOnLeft />, WINDOW);

export const Top = entry("Cosmos: Tabs on top", () => <Browser pages={PAGES} profiles={PROFILES} isOnLeft={false} />, WINDOW);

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
