// A page of settings (its name is in the window's header): each thing it holds (whole, or its most
// used groups first), then the rows that go to the things it only links to. One part of an area
// (a tab), a thing opened from another, and an area's parts as rows are all drawn by this page.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Section } from "@rouge-kit/components";
import { thingOf } from "./catalog.ts";
import type { Area, Block } from "./structures.ts";
import { summaryOf, titleOf } from "./shown.ts";
import { useBatteryStatus } from "./useBatteryStatus.ts";
import { useSystem } from "./useSystem.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { ItemRows } from "./itemRows.tsx";
import { strings } from "./strings.ts";
import { ThingSection } from "./thingSection.tsx";

//
// Props.
//

interface RoomPageProps {
  readonly area: Area;
  readonly values: ReadonlyMap<string, SettingValue>;
  readonly markedId: string | undefined;
  /** The area that something looked for here lives in: a marked link to it, under its own name. */
  readonly elsewhere: { readonly area: Area; readonly what: string } | undefined;
  readonly testID: string;
  readonly onChange: (id: string, value: SettingValue) => void;
  readonly onOpenThing: (id: string) => void;
  readonly onOpenApp: (id: string) => void;
  readonly onOpenArea: (id: string) => void;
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
  pt-2
  pb-8
`;

//
// Component.
//

export const RoomPage: FC<RoomPageProps> = props => {
  const { area, values, markedId, elsewhere, testID, onChange, onOpenThing, onOpenApp, onOpenArea } = props;
  const battery = useBatteryStatus();
  const system = useSystem();
  const shown = area.blocks.filter((b) => b.show !== "link");
  const links = area.blocks.filter((b) => b.show === "link");
  // A page of several things names each, but not the one the page itself is named for.
  const headingOf = (block: Block) => {
    const title = titleOf(block, battery);
    return shown.length > 1 && title !== area.title ? title : undefined;
  };

  return (
    <Layout role="group" aria-label={area.title} testID={testID}>
      {shown.map((block) => (
        <ThingSection
          key={block.thing}
          thing={thingOf(block.thing)}
          isWhole={block.show === "full"}
          heading={headingOf(block)}
          values={values}
          markedId={markedId}
          testID={`${testID}-${block.thing}`}
          onChange={onChange}
          onOpenThing={onOpenThing}
          onOpenApp={onOpenApp}
        />
      ))}
      {links.length > 0 ? (
        <Section testID={`${testID}-links`}>
          <ItemRows testID={`${testID}-links-list`} onOpen={onOpenThing} items={links.map((b) => {
            const t = thingOf(b.thing);
            return { id: t.id, title: titleOf(b, battery), detail: summaryOf(t, battery, system), tile: { icon: t.icon, hue: t.hue }, goesIn: true };
          })} />
        </Section>
      ) : null}
      {elsewhere != null ? (
        <Section title={strings.elsewhere} testID={`${testID}-elsewhere`}>
          <ItemRows testID={`${testID}-elsewhere-list`} onOpen={onOpenArea}
            items={[{ id: elsewhere.area.id, title: elsewhere.area.title, detail: elsewhere.what, tile: { icon: elsewhere.area.icon, hue: elsewhere.area.hue }, goesIn: true }]} />
        </Section>
      ) : null}
    </Layout>
  );
};
