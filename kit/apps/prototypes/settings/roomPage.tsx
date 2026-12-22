// An area's page: its tile and name at the top, then each thing it holds (whole, or its most used
// groups first), then the rows that go to the things it only links to. A thing opened from a room
// is drawn by the same page, as an area of that one thing.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { thingOf } from "./catalog.ts";
import type { Area } from "./structures.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { AreaTile } from "./areaTile.tsx";
import { FormGroup } from "./formGroup.tsx";
import { ItemRows } from "./itemRows.tsx";
import { ThingSection } from "./thingSection.tsx";

//
// Props.
//

interface RoomPageProps {
  readonly area: Area;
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
  gap-6
  w-full
  max-w-[620px]
  self-center
  px-6
  pt-5
  pb-8
`;

const Header = tiwi(Row)`
  items-center
  gap-3
`;

const Title = tiwi.text`
  text-xl
  font-semibold
  text-primary
`;

//
// Component.
//

export const RoomPage: FC<RoomPageProps> = props => {
  const { area, values, markedId, testID, onChange, onOpenThing, onOpenApp } = props;
  const shown = area.blocks.filter((b) => b.show !== "link");
  const links = area.blocks.filter((b) => b.show === "link");

  return (
    <Layout role="group" aria-label={area.title} testID={testID}>
      <Header role="none">
        <AreaTile icon={area.icon} hue={area.hue} size="large" />
        <Title role="heading">{area.title}</Title>
      </Header>
      {shown.map((block) => (
        <ThingSection
          key={block.thing}
          thing={thingOf(block.thing)}
          isWhole={block.show === "full"}
          hasHeading={shown.length > 1}
          values={values}
          markedId={markedId}
          testID={`${testID}-${block.thing}`}
          onChange={onChange}
          onOpenThing={onOpenThing}
          onOpenApp={onOpenApp}
        />
      ))}
      {links.length > 0 ? (
        <FormGroup title={undefined} footnote={undefined} testID={`${testID}-links`}>
          <ItemRows testID={`${testID}-links-list`} onOpen={onOpenThing} items={links.map((b) => {
            const t = thingOf(b.thing);
            return { id: t.id, title: b.title ?? t.title, detail: t.summary, tile: { icon: t.icon, hue: t.hue }, goesIn: true };
          })} />
        </FormGroup>
      ) : null}
    </Layout>
  );
};
