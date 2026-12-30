// Options for the pressed look of an app, a folder and a small window picture in the dock (T2747), beside
// today's. Stand-ins of the dock's items, so that each look can be held still: what is chosen goes into
// dockItem.tsx. A window's picture is the compositor's to draw, and is a painted one here.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { AppIcon, Column, FolderIcon, Row } from "@rouge-kit/components";
import { Fakes, Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { approvedIconFakes, approvedIconFile } from "../../../../kit/packages/components/canvas/approvedIcons.ts";
import { paintedPicture } from "../../../../kit/apps/prototypes/dock/painted-pictures.ts";
import { WallpaperField } from "../../../../kit/apps/prototypes/materials/wallpaperField.tsx";
import { WALLPAPERS } from "../../../../kit/apps/prototypes/materials/wallpaper-tint.ts";
import { DockFileThumb } from "./dockFileThumb.tsx";
import { DRAWN } from "./dockGeometry.ts";
import { fileKind } from "./fileKind.ts";

//
// Constants.
//

/** The regular size's, as dockGeometry.ts has them. */
const TILE = 48, GAP = 12, INSET = 12, RADIUS = 23;
const ITEMS = ["app", "note", "folder", "picture", "window"] as const;
/** Between two apps, a line and the folder. */
const WIDTH = 2 * INSET + ITEMS.length * (TILE + GAP) + 1;
/** The bar, and over it the room for an open folder's card. */
const CARD_HEIGHT = 112, HEIGHT = CARD_HEIGHT + 8 + TILE + 2 * INSET + 16;
/** How far option A's plate goes past the tile. */
const PLATE = 5;

type Item = (typeof ITEMS)[number];
type Look = "today" | "plate" | "dim" | "shrink";
type Shown = "rest" | "held" | "keyed" | "open";

const SHOWN: readonly (readonly [Shown, string])[] = [
  ["rest", "At rest"], ["held", "Held: each one"], ["keyed", "The keyboard on the folder"], ["open", "The folder's card open"],
];

//
// Props.
//

interface ItemPictureProps {
  readonly item: Item;
  /** Today's darkening of a held window picture, which the compositor draws. */
  readonly isShaded: boolean;
}

interface BarProps {
  readonly look: Look;
  readonly shown: Shown;
}

interface OptionProps {
  readonly look: Look;
}

//
// Style.
//

const Sheet = tiwi(Column)`
  bg-chrome
  p-6
  gap-3
`;

const Grid = tiwi(Row)`
  gap-3
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Screen = tiwi.view`
  relative
  overflow-hidden
  rounded-[10px]
`;

const Fill = tiwi.view`
  absolute
`;

const Bar = tiwi.view`
  absolute
  corner-continuous
  bg-chrome
  shadow-menu
  border-hairline
  border-line-1
  dark:border-line-2
`;

const Line = tiwi.view`
  absolute
  w-px
  bg-line-2
`;

const Face = tiwi.view`
  absolute

  ${{
    pressed: {
      none: "",
      dim: "opacity-50",
      shrink: `
        scale-[0.86]
        opacity-70
      `,
    },
  }}
`;

const Shade = tiwi.view`
  absolute
  corner-continuous

  ${{
    held: "bg-black/30",
    keyed: `
      ring-2
      ring-focus-ring
      ring-inset
    `,
  }}
`;

const Plate = tiwi.view`
  absolute
  corner-continuous

  ${{
    held: `
      bg-black/15
      dark:bg-white/20
    `,
    open: `
      bg-black/10
      dark:bg-white/12
    `,
    keyed: `
      ring-2
      ring-focus-ring
      ring-inset
    `,
  }}
`;

const Drawing = tiwi.view`
  absolute
`;

const Window = tiwi.view`
  absolute
  overflow-hidden
  rounded-[3px]
  corner-continuous
  border-hairline
  border-line-3
  shadow-xs
`;

const Darkening = tiwi.view`
  absolute
  inset-0
  bg-black/30
`;

const Card = tiwi(Row)`
  absolute
  items-center
  justify-center
  gap-6
  rounded-window
  corner-continuous
  bg-chrome
  shadow-menu
  border-hairline
  border-line-2
`;

//
// Component.
//

const ItemPicture: FC<ItemPictureProps> = props => {
  const { item, isShaded } = props;
  const side = TILE * DRAWN, margin = (TILE - side) / 2;

  if (item === "picture") {
    const badge = Math.round(TILE * 0.42), drawn = badge * DRAWN;
    const picture = paintedPicture("boat");
    return (
      <>
        <Window role="none" style={{ abs: [0, 9], w: TILE, h: 30 }}>
          {picture ? <Image source={{ pixels: picture }} isDecorative style={{ w: TILE, h: 30 }} /> : undefined}
          {isShaded ? <Darkening role="none" /> : undefined}
        </Window>
        <Drawing role="none" style={{ abs: [TILE - badge + 3 - (drawn - badge) / 2, TILE - badge + 1 - (drawn - badge) / 2] }}>
          <AppIcon icon={approvedIconFile("Photos")} size={drawn} />
        </Drawing>
      </>
    );
  }
  return (
    <Drawing role="none" style={{ abs: [margin, margin], w: side, h: side }}>
      {item === "folder" ? <FolderIcon kind="downloads" size={side} /> : <AppIcon icon={item === "window" ? undefined : approvedIconFile(item === "app" ? "Files" : "Notes")} size={side} />}
    </Drawing>
  );
};

const Bar_: FC<BarProps> = props => {
  const { look, shown } = props;
  const barTop = HEIGHT - 8 - TILE - 2 * INSET;
  // The line stands after the two apps.
  const startOf = (i: number) => INSET + i * (TILE + GAP) + (i > 0 ? GAP + 1 : 0);
  const barStart = 24;
  const folderStart = barStart + startOf(2);

  return (
    <Screen role="none" style={{ w: WIDTH + 2 * barStart, h: HEIGHT }}>
      <Fill role="none" style={{ abs: [0, 0] }}><WallpaperField wallpaper={WALLPAPERS.warm} w={WIDTH + 2 * barStart} h={HEIGHT} /></Fill>
      <Bar role="none" style={{ abs: [barStart, barTop], w: startOf(ITEMS.length) - GAP + INSET, h: TILE + 2 * INSET, radius: RADIUS }}>
        <Line role="none" style={{ abs: [startOf(1) - GAP - 1, INSET + TILE * 0.14], h: TILE * 0.72 }} />
        {ITEMS.map((item, i) => {
          const isHeld = shown === "held";
          const isKeyed = shown === "keyed" && item === "folder";
          const isOpen = shown === "open" && item === "folder";
          const pressed = (isHeld || (isOpen && look !== "today")) && (look === "dim" || look === "shrink") ? look : "none";
          return (
            <Fill key={item} role="none" style={{ abs: [startOf(i), INSET], w: TILE, h: TILE }}>
              {look === "plate" ? <Plate role="none" $held={isHeld} $open={isOpen} $keyed={isKeyed} style={{ abs: [-PLATE, -PLATE], w: TILE + 2 * PLATE, h: TILE + 2 * PLATE, radius: RADIUS - INSET + PLATE }} /> : undefined}
              <Face role="none" $pressed={pressed} style={{ abs: [0, 0], w: TILE, h: TILE }}>
                <ItemPicture item={item} isShaded={isHeld && look === "today"} />
              </Face>
              {look !== "plate" ? <Shade role="none" $held={isHeld && look === "today"} $keyed={isKeyed} style={{ abs: [0, 0], w: TILE, h: TILE, radius: RADIUS - INSET }} /> : undefined}
            </Fill>
          );
        })}
      </Bar>
      {shown === "open" ? (
        <Card role="none" style={{ abs: [folderStart + TILE / 2 - 120, barTop - 8 - CARD_HEIGHT], w: 240, h: CARD_HEIGHT }}>
          <DockFileThumb item={{ id: "1", label: "Boat trip.jpg", name: "Boat trip.jpg", kind: fileKind("Boat trip.jpg"), picture: paintedPicture("boat") }} />
          <DockFileThumb item={{ id: "2", label: "Invoice.pdf", name: "Invoice.pdf", kind: fileKind("Invoice.pdf"), picture: undefined }} />
        </Card>
      ) : undefined}
    </Screen>
  );
};

const Option: FC<OptionProps> = props => {
  const { look } = props;

  return (
    <Fakes fakes={[...approvedIconFakes()]}>
      <Sheet role="none">
        {[SHOWN.slice(0, 2), SHOWN.slice(2)].map(pair => (
          <Grid key={pair[0]![0]} role="none">
            {pair.map(([shown, caption]) => (
              <Column key={shown} role="none" className="gap-1">
                <Caption role="none">{caption}</Caption>
                <Bar_ look={look} shown={shown} />
              </Column>
            ))}
          </Grid>
        ))}
      </Sheet>
    </Fakes>
  );
};

//
// Entries.
//

const show = (title: string, look: Look) =>
  entry(`Dock, pressed (T2747): ${title}`, () => <Option look={look} />, { group: "Desktop/Dock", size: "content" });

export const Today = show("today", "today");
export const Plated = show("A, a plate round it", "plate");
export const Dim = show("B, the picture fades", "dim");
export const Shrink = show("C, the picture draws in", "shrink");

