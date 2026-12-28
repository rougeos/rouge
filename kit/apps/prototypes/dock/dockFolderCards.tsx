// The folder card in its states (T780), each beside itself: over the brightest and the darkest wallpaper,
// or with a single file held in three ways. Drawn in the page, so that several are open at once.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, type Text } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { STRENGTH, WALLPAPERS, chromeStyle, windowSample, type WallpaperId } from "../materials/wallpaper-tint.ts";
import { FOLDERS, INVOICE_FILES, type PinnedFolder } from "./dock-apps.ts";
import type { SingleFile } from "./dock-choices.ts";
import { DockFolderPanel } from "./dockFolderPanel.tsx";

//
// Constants.
//

const GAP = 24;
const LOW = 200, HIGH = 480;

const [DOWNLOADS, INVOICES] = FOLDERS as [PinnedFolder, PinnedFolder];
const SCANS: PinnedFolder = { id: "scans", name: t`Scans`, role: "folder", items: INVOICE_FILES };
const LONG_NAME = t`Rental agreements, inspections and correspondence, 2019 to 2026`;

interface CardState {
  readonly id: string;
  readonly title: Text;
  readonly folder: PinnedFolder;
  readonly height: number;
  readonly isAtEnd?: boolean;
}

/** One of the pictures of each state. */
interface CardColumn {
  readonly id: string;
  readonly title: Text;
  readonly wallpaper: WallpaperId;
  readonly single: SingleFile;
}

export interface CardPage {
  readonly states: readonly CardState[];
  readonly columns: readonly CardColumn[];
  /** The width of one picture. */
  readonly width: number;
}

const WALLPAPER_COLUMNS: CardColumn[] = [
  { id: "bright", title: t`Over a light wallpaper`, wallpaper: "bright", single: "center" },
  { id: "night", title: t`Over a dark wallpaper`, wallpaper: "night", single: "center" },
];

/** What a folder looks like most days. */
export const EVERYDAY: CardPage = {
  width: 530,
  columns: WALLPAPER_COLUMNS,
  states: [
    { id: "many", title: t`Many items, a download first`, folder: DOWNLOADS, height: HIGH },
    { id: "row", title: t`Three files, a download first`, folder: { ...DOWNLOADS, items: DOWNLOADS.items.slice(0, 2) }, height: LOW },
    { id: "long", title: t`A long name`, folder: { ...INVOICES, name: LONG_NAME, items: INVOICE_FILES.slice(0, 4) }, height: LOW },
  ],
};

export const SCROLLED: CardPage = {
  width: 530,
  columns: WALLPAPER_COLUMNS,
  states: [{ id: "end", title: t`Many items, scrolled to the end`, folder: DOWNLOADS, height: HIGH, isAtEnd: true }],
};

export const FEW: CardPage = {
  width: 530,
  columns: WALLPAPER_COLUMNS,
  states: [
    { id: "three", title: t`Three files`, folder: { ...INVOICES, items: INVOICE_FILES.slice(0, 3) }, height: LOW },
    { id: "two", title: t`Two files`, folder: { ...INVOICES, items: INVOICE_FILES.slice(0, 2) }, height: LOW },
    { id: "empty", title: t`An empty folder`, folder: { ...INVOICES, items: [] }, height: LOW },
  ],
};

/** The choice of the round's eighth iteration: a single file, held in three ways. */
export const SINGLE: CardPage = {
  width: 330,
  columns: [
    { id: "start", title: t`Two files wide, the file at the left`, wallpaper: "warm", single: "start" },
    { id: "center", title: t`1. Two files wide, the file in the middle`, wallpaper: "warm", single: "center" },
    { id: "narrow", title: t`2. One file wide, an icon button`, wallpaper: "warm", single: "narrow" },
  ],
  states: [
    { id: "one", title: t`One file`, folder: { ...SCANS, items: INVOICE_FILES.slice(0, 1) }, height: LOW },
    { id: "downloads", title: t`Downloads, with only the file that is arriving`, folder: { ...DOWNLOADS, items: [] }, height: LOW },
    { id: "long", title: t`A folder and a file with long names`, folder: { ...SCANS, name: LONG_NAME, items: DOWNLOADS.items.slice(2, 3) }, height: LOW },
  ],
};

const pageWidth = ({ columns, width }: CardPage): number => columns.length * width + (columns.length - 1) * GAP;

/** An entry's size for a page, with its padding. */
export const cardsSize = (page: CardPage): [number, number] =>
  [pageWidth(page) + 48, 24 + 16 + 24 + page.states.reduce((h, s) => h + 20 + s.height + 24, 0)];

//
// Props.
//

interface DockFolderCardsProps {
  readonly page: CardPage;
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
  const { page } = props;
  const { states, columns, width } = page;
  return (
    <Page style={{ w: pageWidth(page) }}>
      <Fields>
        {columns.map(({ id, title }) => <ColumnTitle key={id} style={{ w: width }}>{title}</ColumnTitle>)}
      </Fields>
      {states.map(({ id, title, folder, height, isAtEnd }) => (
        <Cell key={id}>
          <Label>{title}</Label>
          <Fields>
            {columns.map(({ id: column, wallpaper, single }) => {
              const sample = windowSample(WALLPAPERS[wallpaper], [width, height], "whole", [0, 0, width, height]);
              return (
                <Field key={column} role="none" style={{ w: width, h: height }}>
                  <Under role="none"><WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={width} h={height} /></Under>
                  <DockFolderPanel folder={folder} anchor={undefined} single={single} material={chromeStyle("material", sample, STRENGTH.strong)} isAtEnd={isAtEnd} testID={`card-${id}-${column}`} onClose={() => {}} />
                </Field>
              );
            })}
          </Fields>
        </Cell>
      ))}
    </Page>
  );
};
