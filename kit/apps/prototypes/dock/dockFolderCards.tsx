// The folder card in its states (T780), each beside itself: over the brightest and the darkest wallpaper,
// or in two widths. Drawn in the page, so that several are open at once.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, type Text } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { STRENGTH, WALLPAPERS, chromeStyle, windowSample, type WallpaperId } from "../materials/wallpaper-tint.ts";
import { FOLDERS, type PinnedFolder } from "./dock-apps.ts";
import { DockFolderPanel } from "./dockFolderPanel.tsx";

//
// Constants.
//

const FIELD_W = 530;
const LOW = 200, HIGH = 480;

const [DOWNLOADS, INVOICES] = FOLDERS as [PinnedFolder, PinnedFolder];

export interface CardState {
  readonly id: string;
  readonly title: Text;
  readonly folder: PinnedFolder;
  readonly height: number;
  readonly isAtEnd?: boolean;
}

/** What a folder looks like most days. */
export const EVERYDAY: CardState[] = [
  { id: "many", title: t`Many items, a download first`, folder: DOWNLOADS, height: HIGH },
  { id: "row", title: t`One line, a download first`, folder: { ...DOWNLOADS, items: DOWNLOADS.items.slice(0, 2) }, height: LOW },
  { id: "long", title: t`A long name`, folder: { ...INVOICES, name: t`Rental agreements, inspections and correspondence, 2019 to 2026`, items: INVOICES.items.slice(0, 4) }, height: LOW },
];

export const SCROLLED: CardState[] = [
  { id: "end", title: t`Many items, scrolled to the end`, folder: DOWNLOADS, height: HIGH, isAtEnd: true },
];

export const FEW: CardState[] = [
  { id: "one", title: t`One file`, folder: { ...INVOICES, items: INVOICES.items.slice(0, 1) }, height: LOW },
  { id: "two", title: t`Two files`, folder: { ...INVOICES, items: INVOICES.items.slice(0, 2) }, height: LOW },
  { id: "empty", title: t`An empty folder`, folder: { ...INVOICES, items: [] }, height: LOW },
];

/** One of the two pictures of each state. */
export interface CardColumn {
  readonly id: string;
  readonly title: Text;
  readonly wallpaper: WallpaperId;
  readonly isAsWideAsItems: boolean;
}

export const WALLPAPER_COLUMNS: CardColumn[] = [
  { id: "bright", title: t`Over a light wallpaper`, wallpaper: "bright", isAsWideAsItems: false },
  { id: "night", title: t`Over a dark wallpaper`, wallpaper: "night", isAsWideAsItems: false },
];

export const WIDTH_COLUMNS: CardColumn[] = [
  { id: "always", title: t`Always the same width`, wallpaper: "warm", isAsWideAsItems: false },
  { id: "fitted", title: t`As wide as its files`, wallpaper: "warm", isAsWideAsItems: true },
];

/** An entry's size for its states, with its padding. */
export const cardsSize = (states: readonly CardState[]): [number, number] =>
  [2 * FIELD_W + 24 + 48, 24 + 16 + 24 + states.reduce((h, s) => h + 20 + s.height + 24, 0)];

//
// Props.
//

interface DockFolderCardsProps {
  readonly states: readonly CardState[];
  readonly columns: readonly CardColumn[];
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-6
`;

const Cell = tiwi(Column)`
  gap-1
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

const ColumnTitle = tiwi.text`
  text-xs
  font-semibold
  text-primary
`;

const Fields = tiwi(Row)`
  gap-6
`;

const Field = tiwi.view`
  relative
  flex
  flex-row
  items-center
  justify-center
  overflow-hidden
  rounded-xl
  corner-continuous
`;

const Under = tiwi.view`
  absolute
  left-0
  top-0
`;

//
// Component.
//

export const DockFolderCards: FC<DockFolderCardsProps> = props => {
  const { states, columns } = props;
  return (
    <Page style={{ w: 2 * FIELD_W + 24 }}>
      <Fields>
        {columns.map(({ id, title }) => <ColumnTitle key={id} style={{ w: FIELD_W }}>{title}</ColumnTitle>)}
      </Fields>
      {states.map(({ id, title, folder, height, isAtEnd }) => (
        <Cell key={id}>
          <Label>{title}</Label>
          <Fields>
            {columns.map(({ id: column, wallpaper, isAsWideAsItems }) => {
              const sample = windowSample(WALLPAPERS[wallpaper], [FIELD_W, height], "whole", [0, 0, FIELD_W, height]);
              return (
                <Field key={column} role="none" style={{ w: FIELD_W, h: height }}>
                  <Under role="none"><WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={FIELD_W} h={height} /></Under>
                  <DockFolderPanel folder={folder} anchor={undefined} isAsWideAsItems={isAsWideAsItems} material={chromeStyle("material", sample, STRENGTH.strong)} isAtEnd={isAtEnd} testID={`card-${id}-${column}`} onClose={() => {}} />
                </Field>
              );
            })}
          </Fields>
        </Cell>
      ))}
    </Page>
  );
};
