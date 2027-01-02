// One thing's settings on a page (Wi-Fi, Display, Backup...): its groups in order, all of them or
// only its most used ones followed by a row into the rest. On a room's page that holds several
// things, each starts under its own heading (its tile and name); alone on a page it needs none.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, Section } from "@rouge-kit/components";
import type { Setting, Thing } from "./catalog.ts";
import { accentOf, isDarkIn, isShown } from "./shown.ts";
import { useBatteryStatus } from "./useBatteryStatus.ts";
import { useSystem } from "./useSystem.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { ItemRows } from "./itemRows.tsx";
import { MarkedSpot } from "./markedSpot.tsx";
import { ScreenPage } from "./screenPage.tsx";
import { SettingRow } from "./settingRow.tsx";
import { strings } from "./strings.ts";
import { WallpaperCollections } from "./wallpaperCollections.tsx";
import { FIRST_WALLPAPER } from "./wallpapers.ts";

//
// Props.
//

interface ThingSectionProps {
  readonly thing: Thing;
  readonly isWhole: boolean;
  /** The heading over the thing; none where the page's name says it already. */
  readonly heading: string | undefined;
  readonly values: ReadonlyMap<string, SettingValue>;
  readonly markedId: string | undefined;
  readonly testID: string;
  readonly onChange: (id: string, value: SettingValue) => void;
  readonly onOpenThing: (id: string) => void;
  readonly onOpenApp: (id: string) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-4
  w-full
`;

// A thing's name alone: the area's tile is in the sidebar already, and a tile on every thing made
// the page busy. It starts where the rows' text does, as the sections' titles do, and is half as
// large again as those, with more room over it (owner, T372: "Maybe the big titles need to be
// bigger?").
const Heading = tiwi(Row)`
  items-center
  px-3
  pt-4
`;

const HeadingText = tiwi.text`
  text-xl
  font-semibold
  text-primary
`;

//
// Component.
//

export const ThingSection: FC<ThingSectionProps> = props => {
  const { thing, isWhole, heading, values, markedId, testID, onChange, onOpenThing, onOpenApp } = props;
  // What the computer has not, or cannot say, is not shown, and a group left empty goes with it.
  const system = useSystem();
  const battery = useBatteryStatus();
  const hasBattery = battery.status !== "noBattery";
  const shows = (s: Setting) => !s.isDeeper && isShown(s, battery, system);
  const groups = (isWhole ? thing.groups : thing.groups.slice(0, thing.essentials)).filter((g) => g.items.some(shows));
  const title = thing.id === "battery" && !hasBattery ? strings.noBattery : thing.title;
  // The collections set the desktop's picture, or the lock screen's where that one is its own.
  const pictureKey = values.get("wallpaper.lock") === false && values.get("wallpaper.place") !== "desktop" ? "wallpaper.lockPicker" : "wallpaper.picker";
  const hasMore = !isWhole && thing.groups.length > thing.essentials;

  return (
    <Layout role="group" aria-label={title} testID={testID}>
      {heading != null ? (
        <Heading role="none">
          <HeadingText role="heading">{heading}</HeadingText>
        </Heading>
      ) : null}
      {thing.id === "display" ? (
        <ScreenPage wallpaper={String(values.get("wallpaper.picker") ?? FIRST_WALLPAPER)} accent={accentOf(values)} isDark={isDarkIn(values)} values={values} markedId={markedId} testID={testID} onChange={onChange} />
      ) : groups.map((group, g) => group.items[0]!.id === "wallpaper.collections" ? (
        <WallpaperCollections key={g} chosen={String(values.get(pictureKey) ?? values.get("wallpaper.picker") ?? FIRST_WALLPAPER)} testID={testID} onChoose={(id) => onChange(pictureKey, id)} />
      ) : (
        <Section key={g} title={hasBattery ? group.title : group.titleWithoutBattery ?? group.title} note={group.footnote} testID={`${testID}-g${g}`}>
          {group.items.filter(shows).map((setting) => (
            <MarkedSpot key={setting.id} isMarked={setting.id === markedId}>
              <SettingRow
                setting={setting}
                values={values}
                isMarked={setting.id === markedId}
                testID={`${testID}-${setting.id}`}
                onChange={onChange}
                onOpenApp={onOpenApp}
              />
            </MarkedSpot>
          ))}
        </Section>
      ))}
      {hasMore ? (
        <Section testID={`${testID}-more`}>
          <ItemRows testID={`${testID}-more-row`} onOpen={() => onOpenThing(thing.id)}
            items={[{ id: thing.id, title: strings.allOf(title), detail: thing.groups.slice(thing.essentials).map((g) => g.title ?? g.items[0]!.title).join(", "), goesIn: true }]} />
        </Section>
      ) : null}
    </Layout>
  );
};
