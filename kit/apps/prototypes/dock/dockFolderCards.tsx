// The folder card in its states (T780), over the brightest and the darkest wallpaper, with a switch
// for how far its title and its button stand from the edge: drawn in the page, so that the switch
// changes them all at once and closes none.
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { STRENGTH, WALLPAPERS, chromeStyle, windowSample, type WallpaperId } from "../materials/wallpaper-tint.ts";
import { FOLDERS, type PinnedFolder } from "./dock-apps.ts";
import { CARD_EDGES, FIRST_CHOICES, type CardEdge } from "./dock-choices.ts";
import { DockFolderPanel } from "./dockFolderPanel.tsx";

//
// Constants.
//

const FIELD_W = 530;
const LOW = 200, HIGH = 480;
const FIELDS: WallpaperId[] = ["bright", "night"];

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

/** Its two ends: all the way down, and nothing at all. */
export const ENDS: CardState[] = [
  { id: "end", title: t`Many items, scrolled to the end`, folder: DOWNLOADS, height: HIGH, isAtEnd: true },
  { id: "empty", title: t`Nothing in it`, folder: { ...INVOICES, items: [] }, height: LOW },
];

/** An entry's size for its states, with its padding. */
export const cardsSize = (states: readonly CardState[]): [number, number] =>
  [2 * FIELD_W + 24 + 48, 48 + 24 + states.reduce((h, s) => h + 24 + 20 + s.height, 0)];

//
// Props.
//

interface DockFolderCardsProps {
  readonly states: readonly CardState[];
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-6
`;

const Choice = tiwi(Row)`
  items-center
  gap-3
`;

const Cell = tiwi(Column)`
  gap-1
`;

const Label = tiwi.text`
  text-xs
  text-secondary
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
  const { states } = props;
  const [edge, setEdge] = useState<CardEdge>(FIRST_CHOICES.cardEdge);
  return (
    <Page style={{ w: 2 * FIELD_W + 24 }}>
      <Choice>
        <Label><Tr>Title and button, from the edge</Tr></Label>
        <SegmentedControl label={t`Title and button, from the edge`} options={CARD_EDGES} value={edge} size="small" testID="card-edge" onChange={setEdge} />
      </Choice>
      {states.map(({ id, title, folder, height, isAtEnd }) => (
        <Cell key={id}>
          <Label>{title}</Label>
          <Fields>
            {FIELDS.map(field => {
              const sample = windowSample(WALLPAPERS[field], [FIELD_W, height], "whole", [0, 0, FIELD_W, height]);
              return (
                <Field key={field} role="none" style={{ w: FIELD_W, h: height }}>
                  <Under role="none"><WallpaperField wallpaper={WALLPAPERS[field]} w={FIELD_W} h={height} /></Under>
                  <DockFolderPanel folder={folder} anchor={undefined} edge={edge} material={chromeStyle("material", sample, STRENGTH.strong)} isAtEnd={isAtEnd} testID={`card-${id}-${field}`} onClose={() => {}} />
                </Field>
              );
            })}
          </Fields>
        </Cell>
      ))}
    </Page>
  );
};
