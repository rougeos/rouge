// A list in a room that cuts its seventh row: press that row, or go to it with the arrow keys, and
// the whole row comes into view, with the list's own padding between it and the edge (T1953).
import { useEffect, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { fileText, folderLock, folderOpen, inbox, searchX, send } from "@rouge-kit/icons";
import { decodedImage, Image, renderPicture, useDisplayScale, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { List, type ListItem } from "./list.tsx";
import { Preview } from "./preview.tsx";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { EmptyState } from "./emptyState.tsx";
import { Row } from "./row.tsx";
import { SelectionLookContext } from "./selection-look.ts";
import { Spinner } from "./spinner.tsx";

//
// Constants.
//

const ITEMS: ListItem[] = Array.from({ length: 30 }, (_, i) => ({ id: `f${i + 1}`, title: `Invoice ${i + 1}`, icon: fileText }));

// The colors Setup offers (apps/onboarding, setupAppearance.tsx).
const ACCENTS = [
  { name: "Gold", color: "#f0b100" },
  { name: "Rose", color: "#df5477" },
  { name: "Orange", color: "#db6639" },
  { name: "Jade", color: "#1caa87" },
  { name: "Teal", color: "#53a3b3" },
  { name: "Blue", color: "#368ad8" },
  { name: "Indigo", color: "#5263a5" },
  { name: "Violet", color: "#9565db" },
  { name: "Gray", color: "#747981" },
] as const;
// One at rest and one selected, each with a count.
const MAILBOXES: ListItem[] = [
  { id: "inbox", title: "Inbox", icon: inbox, badge: 12 },
  { id: "sent", title: "Sent", icon: send, badge: 3 },
];
const SHEET = { width: 220, height: 62 };

//
// Props.
//

interface CountSheetProps {
  readonly accent: string;
  readonly appearance: "light" | "dark";
  readonly isInAccentInk: boolean;
}

//
// Style.
//
//

// Six rows of 24 pt and half of the next under the padding above them.
const Frame = tiwi.view`
  flex
  flex-col
  w-[200px]
  h-[160px]
  border-hairline
  border-line-1
  bg-surface-1
  dark:bg-surface-2
`;

const EmptyBox = tiwi(Column)`
  w-[344px]
  h-[260px]
  border-hairline
  border-line-1
  bg-surface-1
`;

const Empties = tiwi(Row)`
  gap-4
`;

const Table = tiwi(Column)`
  gap-2
`;

const Line = tiwi(Row)`
  items-center
  gap-3
`;

const Name = tiwi.text`
  w-14
  text-sm
  text-primary
`;

const Heading = tiwi.text`
  w-[220px]
  text-sm
  font-semibold
  text-primary
`;

const Sheet = tiwi(Column)`
  w-full
  h-full
  bg-surface-1
  dark:bg-surface-2
`;

const Place = tiwi.view`
  rounded-lg
  corner-continuous
  overflow-hidden
`;

const LightOnly = tiwi.view`
  dark:hidden
`;

const DarkOnly = tiwi.view`
  hidden
  dark:flex
`;

const Failed = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

// A picture of its own, since a window has one accent: the one the person chose.
const CountSheet: FC<CountSheetProps> = props => {
  const { accent, appearance, isInAccentInk } = props;
  const scale = useDisplayScale();
  const [picture, setPicture] = useState<DecodedImage | string>();

  useEffect(() => {
    let isShown = true;
    const sheet = (
      <Preview>
        <SelectionLookContext.Provider value={{ focus: true, countInAccentInk: isInAccentInk }}>
          <Sheet>
            <List label="Mailboxes" items={MAILBOXES} defaultSelected={["sent"]} size="large" />
          </Sheet>
        </SelectionLookContext.Provider>
      </Preview>
    );
    void renderPicture(sheet, { ...SHEET, scale, appearance, accent }).then(({ width, height, pixels }) => {
      // The sheet is opaque: blue and red change places, and no more.
      const rgba = Uint8Array.from(pixels, (_, i) => pixels[i % 4 === 0 ? i + 2 : i % 4 === 2 ? i - 2 : i]!);
      const made = decodedImage({ width, height, rgba });
      if (isShown) setPicture(made.kind === "decoded" ? made.image : made.kind);
    }).catch(error => isShown && setPicture(`Not drawn: ${error}`));
    return () => {
      isShown = false;
    };
  }, [accent, appearance, isInAccentInk, scale]);

  return (
    <Place role="image" aria-label={`${accent}, ${appearance}`} style={{ w: SHEET.width, h: SHEET.height }}>
      {picture === undefined ? <Spinner label="Drawing" /> : typeof picture === "string" ? <Failed>{picture}</Failed> : (
        <Image source={{ pixels: picture }} isDecorative style={{ w: SHEET.width, h: SHEET.height }} />
      )}
    </Place>
  );
};

//
// Entries.
//
//

export const ListRowAtTheEdge = entry("List: a row at the edge", () => (
  <Preview>
    <Frame>
      <List label="Invoices" items={ITEMS} defaultSelected={["f3"]} testID="edge-list" />
    </Frame>
  </Preview>
), { group: "Components/List and Table", size: [280, 220] });

// The three cases of a folder (T2440): empty, a search with no matches, one that could not be read.
export const ListEmpty = entry("List: empty, no matches, failed", () => (
  <Empties>
    <EmptyBox>
      <List label="Receipts" items={[]} emptyContent={<EmptyState title="This Folder Is Empty" icon={folderOpen} />} />
    </EmptyBox>
    <EmptyBox>
      <List label="Results" items={[]} emptyContent={
        <EmptyState title="No Matching Items" icon={searchX}>
          <Button onPress={() => {}}>Clear Search</Button>
        </EmptyState>
      } />
    </EmptyBox>
    <EmptyBox>
      <List label="Documents" items={[]} emptyContent={
        <EmptyState title="Can’t Open This Folder" description="You don’t have permission to open this folder." icon={folderLock}>
          <Button variant="primary" onPress={() => {}}>Try Again</Button>
        </EmptyState>
      } />
    </EmptyBox>
  </Empties>
), { group: "Components/List and Table", size: [1112, 308], padding: 24 });

// To be chosen (T1973): the number of a count at rest.
export const ListUnreadCount = entry("List: the unread count", () => (
  <Table>
    <Line>
      <Name />
      <Heading>A. White, as today</Heading>
      <Heading>B. Black or white, by the color</Heading>
    </Line>
    {ACCENTS.map(({ name, color }) => (
      <Line key={name}>
        <Name>{name}</Name>
        {[false, true].map(isInAccentInk => (
          <Row key={String(isInAccentInk)}>
            <LightOnly><CountSheet accent={color} appearance="light" isInAccentInk={isInAccentInk} /></LightOnly>
            <DarkOnly><CountSheet accent={color} appearance="dark" isInAccentInk={isInAccentInk} /></DarkOnly>
          </Row>
        ))}
      </Line>
    ))}
  </Table>
), { group: "Components/List and Table", size: [560, 700], padding: 16, moving: true });
