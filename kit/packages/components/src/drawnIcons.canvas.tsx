// The icons of the kinds of file (drawn-icons.ts), beside a folder, in light and dark: at the sizes that
// Files draws them, and on a selected row. And as a table, a list and the icon grid show them (T2386).
import { useMemo, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { fileText } from "@rouge-kit/icons";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { drawnIcons } from "./drawn-icons.ts";
import { PICTURE, SMALL_TILE } from "./folder-drawing.ts";
import { IconGrid } from "./iconGrid.tsx";
import { List } from "./list.tsx";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";
import { SelectionLookContext } from "./selection-look.ts";
import { Table, type TableColumn } from "./table.tsx";
import { useIconAccent } from "./useIconAccent.ts";

//
// Types.
//

type IconName = keyof typeof drawnIcons;

interface Item {
  readonly id: IconName;
  readonly name: string;
}

//
// Constants.
//

const ICONS: readonly IconName[] = ["folder", "file", "text", "pdf", "image", "video", "audio", "sheet", "slides", "code", "archive"];

/** The sides of the tiles that they stand in. */
const TILES: readonly number[] = [96, 64, 48, 40, 16];

const ITEMS: readonly Item[] = [
  { id: "documents", name: "Documents" },
  { id: "downloads", name: "Downloads" },
  { id: "folder", name: "Harbor" },
  { id: "pdf", name: "Annual Report.pdf" },
  { id: "image", name: "Coast.png" },
  { id: "sheet", name: "Figures.xlsx" },
];
/** As many as one line of the grid holds. */
const LINE = ITEMS.slice(0, 4);
const COLUMNS: readonly TableColumn<Item>[] = [{ id: "name", title: "Name", value: item => item.name, icon: item => drawnIcons[item.id] }];
const PLACES = ITEMS.map(({ id, name }) => ({ id, title: name, icon: drawnIcons[id] }));
/** Rows that stand back: two whose item is not there now, one of them selected, and a disabled one. */
const AWAY = new Set<IconName>(["downloads", "folder"]);
const SHUT: IconName = "pdf";
/** With one ordinary icon among the drawn ones, to see the two beside each other. */
const BACK_ITEMS: readonly Item[] = [...ITEMS.slice(0, -1), { id: "text", name: "Read Me.txt" }];
const BACK_COLUMNS: readonly TableColumn<Item>[] = [{ id: "name", title: "Name", value: item => item.name, icon: item => (item.id === "text" ? fileText : drawnIcons[item.id]) }];
const FOCUSED = { focus: true };
const UNFOCUSED = {};

//
// Props.
//

interface DrawnTileProps {
  readonly name: IconName;
  readonly tile: number;
  readonly isSelected?: boolean;
}

interface AppearanceSheetProps {
  readonly appearance: "light" | "dark";
}

//
// Style.
//

const Appearances = tiwi(Column)`
  gap-4
`;

const Sheet = tiwi(Column)`
  gap-3
  p-4
  rounded-xl
  corner-continuous
  bg-surface-1
`;

const Line = tiwi(Row)`
  gap-3
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

const Tile = tiwi.view`
  relative
  shrink-0
`;

const Picture = tiwi(Image)`
  absolute
`;

const Selected = tiwi(Row)`
  items-center
  h-6
  px-2
  gap-3
  rounded-md
  corner-continuous
  bg-accent
`;

const Pane = tiwi(Column)`
  w-[200px]
  h-[180px]
`;

const GridPane = tiwi(Column)`
  w-[624px]
  h-[140px]
`;

//
// Component.
//

const DrawnTile: FC<DrawnTileProps> = props => {
  const { name, tile, isSelected = false } = props;
  const accent = useIconAccent();
  const bytes = useMemo(() => new TextEncoder().encode(drawnIcons[name].svg({ isSmall: tile <= SMALL_TILE, isOnAccent: isSelected, accent })), [name, tile, isSelected, accent]);
  const side = tile * PICTURE;

  return (
    <Tile role="none" style={{ w: tile, h: tile }}>
      <Picture source={{ bytes }} isDecorative style={{ abs: [(tile - side) / 2, (tile - side) / 2], w: side, h: side }} />
    </Tile>
  );
};

const AppearanceSheet: FC<AppearanceSheetProps> = props => {
  const { appearance } = props;

  return (
    <Sheet appearance={appearance}>
      <Label>A folder, any file, text, PDF, image, video, audio, sheet, slides, code, archive</Label>
      {TILES.map(tile => <Line key={tile}>{ICONS.map(name => <DrawnTile key={name} name={name} tile={tile} />)}</Line>)}
      <Label>On a selected row</Label>
      <Selected>{ICONS.map(name => <DrawnTile key={name} name={name} tile={16} isSelected />)}</Selected>
    </Sheet>
  );
};

const ControlsSheet: FC<AppearanceSheetProps> = props => {
  const { appearance } = props;

  return (
    <Sheet appearance={appearance}>
      <Label>A table and a list with the focus, and the table without it</Label>
      <Line>
        <SelectionLookContext.Provider value={FOCUSED}>
          <Pane><Table label="Files" rows={ITEMS} rowKey={item => item.id} columns={COLUMNS} defaultSelected={["documents"]} className="grow" /></Pane>
          <Pane><List label="Files" items={PLACES} defaultSelected={["documents"]} className="grow" /></Pane>
        </SelectionLookContext.Provider>
        <SelectionLookContext.Provider value={UNFOCUSED}>
          <Pane><Table label="Files" rows={ITEMS} rowKey={item => item.id} columns={COLUMNS} defaultSelected={["documents"]} className="grow" /></Pane>
        </SelectionLookContext.Provider>
      </Line>
      <Label>The icon grid</Label>
      <GridPane>
        <IconGrid label="Files" items={LINE} itemKey={item => item.id} title={item => item.name} icon={item => drawnIcons[item.id]} defaultSelected={["documents"]} testID={`drawn-grid-${appearance}`} />
      </GridPane>
    </Sheet>
  );
};

const StandingBackSheet: FC<AppearanceSheetProps> = props => {
  const { appearance } = props;

  return (
    <Sheet appearance={appearance}>
      <Label>Downloads and Harbor are not there now, the PDF is disabled: with the focus, and without it</Label>
      <Line>
        {[FOCUSED, UNFOCUSED].map((look, at) => (
          <SelectionLookContext.Provider key={at} value={look}>
            <Pane>
              <Table label="Files" rows={BACK_ITEMS} rowKey={item => item.id} columns={BACK_COLUMNS} isAbsent={item => AWAY.has(item.id)}
                isDisabled={item => item.id === SHUT} defaultSelected={["documents", "downloads"]} className="grow"
                testID={`${appearance}-back-${at}`} />
            </Pane>
          </SelectionLookContext.Provider>
        ))}
      </Line>
    </Sheet>
  );
};

//
// Entries.
//

export const Files = entry("Kinds of file", () => (
  <Preview>
    <Appearances>
      <AppearanceSheet appearance="light" />
      <AppearanceSheet appearance="dark" />
    </Appearances>
  </Preview>
), { group: "Components/Drawn Icons", size: "content" });

// The grids are declared as moving, as on the grid's own pages (IconGrid.canvas.tsx): a grid is empty
// for one frame, until it knows its width (T2395).
export const Controls = entry("Rows and tiles", () => (
  <Preview>
    <Appearances>
      <ControlsSheet appearance="light" />
      <ControlsSheet appearance="dark" />
    </Appearances>
  </Preview>
), { group: "Components/Drawn Icons", size: "content", moving: ["drawn-grid-light", "drawn-grid-dark"] });

export const StandingBack = entry("Rows that stand back", () => (
  <Preview>
    <Appearances>
      <StandingBackSheet appearance="light" />
      <StandingBackSheet appearance="dark" />
    </Appearances>
  </Preview>
), { group: "Components/Drawn Icons", size: "content" });
