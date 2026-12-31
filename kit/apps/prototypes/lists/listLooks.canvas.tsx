// T2720, a design round: four looks for a list, on real content. Nothing here is the library's.
import { useState, type FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { Column, Icon, Row, SearchField, SelectionLookContext } from "@rouge-kit/components";
import { wifi, lock, globe, check, search } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import type { ListItem } from "../../../packages/components/src/list.tsx";
import { List, type ListShape } from "./lookList.tsx";

//
// Types.
//

type Kind = "cities" | "languages" | "networks" | "settings" | "dialog" | "long" | "wifi";

//
// Constants.
//

const NAMES: Record<ListShape, string> = { well: "A · Quiet well", well6: "A2 · 6 pt around", well8: "A3 · 8 pt around", card: "B · Settings card, 40 pt rows", row: "B2 · Rows as high as the field", open: "C · No box", piece: "D · One piece", today: "Today" };
const SHAPES: readonly ListShape[] = ["well", "card", "open", "piece"];
// A, whose rows stand 4 pt in from the box, and two with more. The box's corner grows with it, so that it stays around the selection's.
// B, and B with the large field's height for its rows and the field's corner for its box.
const CARDS: readonly ListShape[] = ["row", "card"];
const PADDED: readonly ListShape[] = ["well", "well6", "well8"];
const MORE: Partial<Record<ListShape, number>> = { well6: 4, well8: 8 };
const ZONES = ["Los Angeles", "Amsterdam", "Anchorage", "Athens", "Auckland", "Austin", "Bangkok", "Barcelona", "Beijing", "Berlin", "Bogota", "Boston", "Brisbane", "Brussels", "Cairo"];
const cities: ListItem[] = ZONES.map((city, i) => ({ id: city, title: city, accessory: i === 0 ? "Suggested" : ["America", "Europe", "America", "Europe", "Pacific", "America", "Asia", "Europe", "Asia", "Europe"][i % 10] }));
const languages: ListItem[] = [
  ["English", "United States"], ["Français", "French"], ["Deutsch", "German"], ["Español", "Spanish"], ["日本語", "Japanese"], ["Português", "Portuguese"], ["Italiano", "Italian"],
].map(([title, subtitle]) => ({ id: title!, title: title!, subtitle }));
const networks: ListItem[] = [
  { id: "Home", title: "Home", icon: wifi, subtitle: "Connected", accessory: "Secured" },
  { id: "Studio", title: "Studio 5G", icon: wifi, accessory: "Secured" },
  { id: "Cafe", title: "Café Lumen", icon: wifi, iconTone: "secondary", accessory: "Open" },
  { id: "Neighbor", title: "Neighbor", icon: wifi, iconTone: "secondary", accessory: "Secured" },
  { id: "Printer", title: "Printer setup", icon: lock, iconTone: "secondary", accessory: "Out of range", isDisabled: true },
];
// The same with nothing under a name, so that every row is one line.
const wifiLines: ListItem[] = networks.map(({ subtitle, ...item }) => subtitle ? { ...item, accessory: "Connected" } : item);
const settings: ListItem[] = [
  { id: "a", title: "English (United States)", icon: globe, accessory: "Primary" },
  { id: "b", title: "Français (France)", icon: globe },
  { id: "c", title: "日本語", icon: globe },
  { id: "d", title: "Deutsch (Schweiz)", icon: globe },
];
const dialog: ListItem[] = [
  { id: "a", title: "Macintosh disk", accessory: "512 GB" },
  { id: "b", title: "Backup drive", accessory: "2 TB" },
  { id: "c", title: "Camera card", accessory: "64 GB" },
];
const long: ListItem[] = Array.from({ length: 200 }, (_, i) => ({ id: `n${i}`, title: `Recording ${i + 1}`, icon: check, iconTone: "secondary", accessory: `${(i % 9) + 1} min` }));
const CONTENT: Record<Kind, { items: ListItem[]; chosen: string; search?: string; row?: number; height: number }> = {
  cities: { items: cities, chosen: "Los Angeles", search: "Search cities", row: 32, height: 232 },
  languages: { items: languages, chosen: "English", row: 44, height: 232 },
  networks: { items: networks, chosen: "Home", row: 44, height: 228 },
  wifi: { items: wifiLines, chosen: "Home", row: 40, height: 200 },
  settings: { items: settings, chosen: "a", row: 40, height: 160 },
  dialog: { items: dialog, chosen: "b", row: 32, height: 156 },
  long: { items: long, chosen: "n3", row: 32, height: 260 },
};

//
// Props.
//

interface SampleProps {
  readonly shape: ListShape;
  readonly kind: Kind;
  readonly isFocused?: boolean;
  readonly isEmpty?: boolean;
}

interface BoardProps {
  readonly kinds: readonly Kind[];
}

interface LooksProps extends BoardProps {
  readonly shapes: readonly ListShape[];
}

//
// Style.
//

const Box = tiwi(Column)`
  overflow-hidden
  corner-continuous

  ${{
    shape: {
      well: "rounded-xl bg-fill-1",
      well6: "rounded-2xl bg-fill-1",
      well8: "rounded-3xl bg-fill-1",
      card: "rounded-lg bg-fill-1",
      row: "rounded-[10px] bg-fill-1",
      open: "",
      piece: "rounded-xl border-hairline border-line-2",
      today: "rounded-xl bg-fill-1 p-2",
    },
  }}
`;

const Stack = tiwi(Column)`
  gap-2
`;

const Divider = tiwi.view`
  h-px
  w-full
  bg-line-1
`;

// D's search field has no edge of its own: the piece's edge is its edge.
const Head = tiwi(Row)`
  h-9
  px-2.5
  gap-1.5
  items-center
`;

const Glass = tiwi.icon`
  w-4
  h-4
  shrink-0
  text-secondary
`;

const Query = tiwi.input`
  grow
  w-0
  h-4
  text-[13px]
  leading-[16px]
  text-primary
  placeholder:text-secondary
`;

const Panel = tiwi(Column)`
  w-[376px]
  p-6
  gap-3
  rounded-3xl
  corner-continuous
  bg-surface-1
  shadow-2xl
`;

const Name = tiwi.text`
  text-base
  font-semibold
  text-primary
`;

const Heading = tiwi.text`
  text-sm
  text-secondary
`;

const Board = tiwi(Row)`
  items-start
  gap-6
`;

const Lane = tiwi(Column)`
  gap-3
`;

//
// Component.
//

const Sample: FC<SampleProps> = props => {
  const { shape, kind, isFocused, isEmpty } = props;
  const content = CONTENT[kind];
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState([content.chosen]);
  const items = (isEmpty ? [] : content.items).filter(item => String(item.title).toLowerCase().includes(query.toLowerCase()));
  const isPiece = shape === "piece";
  const isTwoLine = items.some(item => item.subtitle);
  const rows = shape === "row" ? (isTwoLine ? 40 : 28) : shape === "today" ? 34 : shape === "card" ? Math.max(content.row ?? 40, 40) : content.row ?? 32;
  const list = (
    <List shape={shape} label={String(content.search ?? kind)} items={items} size="large" rowHeight={rows} selected={selected}
      emptyText={content.search ? "No cities found" : "Nothing here"} onSelectionChange={setSelected} />
  );
  const field = content.search ? (
    <SearchField value={query} label={content.search} placeholder={content.search} size="large" onChange={setQuery} />
  ) : undefined;
  return (
    <Stack>
      {isPiece ? undefined : field}
      <Box $shape={shape}>
        {isPiece && field ? (
          <Head>
            <Glass glyph={search} />
            <Query aria-label={content.search} placeholder={content.search} value={query} onChangeText={setQuery} />
          </Head>
        ) : undefined}
        {isPiece && field ? <Divider /> : undefined}
        <Column style={{ h: CARDS.includes(shape) ? rows * Math.min(items.length || 5, shape === "row" && !isTwoLine ? 8 : 5) : content.height + (MORE[shape] ?? 0) + (kind === "settings" && PADDED.includes(shape) ? 8 : 0) }}>
          {isFocused ? <SelectionLookContext.Provider value={{ focus: true }}>{list}</SelectionLookContext.Provider> : list}
        </Column>
      </Box>
    </Stack>
  );
};

const Looks: FC<LooksProps> = props => {
  const { kinds, shapes } = props;
  return (
    <Board>
      {shapes.map(shape => (
        <Lane key={shape}>
          <Name>{NAMES[shape]}</Name>
          {kinds.map((kind, i) => (
            <Panel key={kind}>
              <Sample shape={shape} kind={kind} isFocused={i === 0} />
            </Panel>
          ))}
        </Lane>
      ))}
    </Board>
  );
};

const One: FC<BoardProps> = props => {
  const { kinds } = props;
  const knobs = useKnobs({ look: knob<ListShape>("row", [...PADDED, "row", "card", "open", "piece"]), isFocused: true, isEmpty: false });
  return (
    <Panel>
      <Heading>{NAMES[knobs.look]}</Heading>
      {kinds.map(kind => <Sample key={`${kind}-${knobs.look}`} shape={knobs.look} kind={kind} isFocused={knobs.isFocused} isEmpty={knobs.isEmpty} />)}
    </Panel>
  );
};

//
// Entries.
//

const STAGE = { group: "Prototypes/Lists", size: "content", padding: 24, background: "window" } as const;

export const Cards = entry("Lists: B with rows as high as the field", () => <Looks shapes={CARDS} kinds={["cities", "wifi", "dialog"]} />, STAGE);
export const CardsRest = entry("Lists: B with rows as high as the field, other lists", () => <Looks shapes={CARDS} kinds={["settings", "languages", "long"]} />, STAGE);
export const Padded = entry("Lists: A with more padding", () => <Looks shapes={PADDED} kinds={["cities", "networks", "dialog"]} />, STAGE);
export const PaddedRest = entry("Lists: A with more padding, other lists", () => <Looks shapes={PADDED} kinds={["languages", "settings", "long"]} />, STAGE);
export const Today = entry("Lists: as setup has it today", () => <Panel><Sample shape="today" kind="cities" /><Sample shape="today" kind="networks" isFocused /></Panel>, STAGE);
export const SideBySide = entry("Lists: the looks side by side", () => <Looks shapes={SHAPES} kinds={["cities", "networks", "dialog"]} />, STAGE);
export const Rest = entry("Lists: languages, Settings and a long list", () => <Looks shapes={SHAPES} kinds={["languages", "settings", "long"]} />, STAGE);
export const Cities = entry("Lists: time zone", () => <One kinds={["cities"]} />, STAGE);
export const Languages = entry("Lists: languages", () => <One kinds={["languages"]} />, STAGE);
export const Networks = entry("Lists: Wi-Fi", () => <One kinds={["networks"]} />, STAGE);
export const Settings = entry("Lists: in Settings", () => <One kinds={["settings"]} />, STAGE);
export const InDialog = entry("Lists: three rows in a dialog", () => <One kinds={["dialog"]} />, STAGE);
export const Long = entry("Lists: a long one", () => <One kinds={["long"]} />, STAGE);
