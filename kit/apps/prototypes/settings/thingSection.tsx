// One thing's settings on a page (Wi-Fi, Display, Backup...): its groups in order, all of them or
// only its most used ones followed by a row into the rest. On a room's page that holds several
// things, each starts under its own heading (its tile and name); alone on a page it needs none.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, Section } from "@rouge-kit/components";
import type { Setting, SettingGroup, Thing } from "./catalog.ts";
import { isShown } from "./shown.ts";
import { useBatteryStatus } from "./useBatteryStatus.ts";
import { useSystem } from "./useSystem.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { ItemRows } from "./itemRows.tsx";
import { SettingRow } from "./settingRow.tsx";
import { strings } from "./strings.ts";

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

// A section's name alone: the area's tile is in the sidebar already, and a tile on every section
// made the page busy. It starts where the rows' text does, as the sections' titles do.
const Heading = tiwi(Row)`
  items-center
  px-3
  pt-2
`;

const HeadingText = tiwi.text`
  text-base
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
  const footnoteOf = (g: SettingGroup) => (g.footnoteFor == null || g.items.some((s) => s.id === g.footnoteFor && shows(s)) ? g.footnote : undefined);
  const groups = (isWhole ? thing.groups : thing.groups.slice(0, thing.essentials)).filter((g) => g.items.some(shows));
  const title = thing.id === "battery" && !hasBattery ? strings.noBattery : thing.title;
  const hasMore = !isWhole && thing.groups.length > thing.essentials;

  return (
    <Layout role="group" aria-label={title} testID={testID}>
      {heading != null ? (
        <Heading role="none">
          <HeadingText role="heading">{heading}</HeadingText>
        </Heading>
      ) : null}
      {groups.map((group, g) => (
        <Section key={g} title={group.title} note={footnoteOf(group)} testID={`${testID}-g${g}`}>
          {group.items.filter(shows).map((setting) => (
            <SettingRow
              key={setting.id}
              setting={setting}
              values={values}
              isMarked={setting.id === markedId}
              testID={`${testID}-${setting.id}`}
              onChange={onChange}
              onOpenApp={onOpenApp}
            />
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
