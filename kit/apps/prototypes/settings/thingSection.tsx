// One thing's settings on a page (Wi-Fi, Display, Backup...): its groups in order, all of them or
// only its most used ones followed by a row into the rest. On a room's page that holds several
// things, each starts under its own heading (its tile and name); alone on a page it needs none.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import type { Setting, Thing } from "./catalog.ts";
import { useSystem } from "./useSystem.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { AreaTile } from "./areaTile.tsx";
import { FormGroup } from "./formGroup.tsx";
import { ItemRows } from "./itemRows.tsx";
import { SettingRow } from "./settingRow.tsx";
import { strings } from "./strings.ts";

//
// Props.
//

interface ThingSectionProps {
  readonly thing: Thing;
  readonly isWhole: boolean;
  readonly hasHeading: boolean;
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

const Heading = tiwi(Row)`
  items-center
  gap-2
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
  const { thing, isWhole, hasHeading, values, markedId, testID, onChange, onOpenThing, onOpenApp } = props;
  // On a computer without a battery, what is about the battery is not shown, and a group left
  // empty goes with it.
  const hasBattery = useSystem().battery != null;
  const shows = (s: Setting) => !s.isDeeper && (hasBattery || !s.needsBattery);
  const groups = (isWhole ? thing.groups : thing.groups.slice(0, thing.essentials)).filter((g) => g.items.some(shows));
  const title = thing.id === "battery" && !hasBattery ? strings.noBattery : thing.title;
  const hasMore = !isWhole && thing.groups.length > thing.essentials;

  return (
    <Layout role="group" aria-label={title} testID={testID}>
      {hasHeading ? (
        <Heading role="none">
          <AreaTile icon={thing.icon} hue={thing.hue} size="small" />
          <HeadingText role="heading">{title}</HeadingText>
        </Heading>
      ) : null}
      {groups.map((group, g) => (
        <FormGroup key={g} title={group.title} footnote={group.footnote} testID={`${testID}-g${g}`}>
          {group.items.filter(shows).map((setting, i) => (
            <SettingRow
              key={setting.id}
              setting={setting}
              values={values}
              isFirst={i === 0}
              isMarked={setting.id === markedId}
              testID={`${testID}-${setting.id}`}
              onChange={onChange}
              onOpenApp={onOpenApp}
            />
          ))}
        </FormGroup>
      ))}
      {hasMore ? (
        <FormGroup title={undefined} footnote={undefined} testID={`${testID}-more`}>
          <ItemRows testID={`${testID}-more-row`} onOpen={() => onOpenThing(thing.id)}
            items={[{ id: thing.id, title: strings.allOf(title), detail: thing.groups.slice(thing.essentials).map((g) => g.title ?? g.items[0]!.title).join(", "), goesIn: true }]} />
        </FormGroup>
      ) : null}
    </Layout>
  );
};
