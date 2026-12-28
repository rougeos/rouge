// The row of apps on the canvas (T2208), over the made-up apps of the approved round. The row as it
// ships; the compositor's part is not here. Nothing on the canvas reads an icon's file, so each app's
// icon is drawn in code: a tile of its own color with a disc.
import { useMemo, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { useAppIcon } from "@rouge-kit/components";
import { decodedImage, fake, Fakes, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { AppIconFile } from "@rouge-kit/system";
import { WallpaperField } from "../../prototypes/materials/wallpaperField.tsx";
import { WALLPAPERS } from "../../prototypes/materials/wallpaper-tint.ts";
import { SwitcherRow } from "./switcherRow.tsx";
import type { SwitchItem } from "./switchItems.ts";

//
// Constants.
//

const GROUP = "Desktop/Switching apps";
const WIDTH = 1280, HEIGHT = 340, DESKTOP_HEIGHT = 800;
const SIDE = 174;

/** The apps of the round that have an icon, each with its color. */
const COLORS: Record<string, readonly [number, number, number]> = {
  Messages: [47, 160, 90], Files: [47, 111, 224], Notes: [224, 170, 40], Mail: [30, 140, 230], Calendar: [200, 69, 60], Browser: [20, 128, 143], Photos: [190, 90, 170],
  Music: [220, 60, 110], Videos: [122, 82, 199], Terminal: [50, 55, 65], Settings: [110, 118, 130], Software: [60, 90, 200], Passwords: [90, 100, 115], Agents: [230, 110, 50],
};

/** A disc on a tile of the drawn icons' shape and margin. */
function picture(name: string): DecodedImage {
  const rgba = new Uint8Array(SIDE * SIDE * 4);
  for (let at = 0; at < SIDE * SIDE; at++) {
    const [x, y] = [(at % SIDE + 0.5) / SIDE - 0.5, (Math.floor(at / SIDE) + 0.5) / SIDE - 0.5];
    // How far out of the tile, as a part of the side: the edge fades over one pixel.
    const corner = Math.hypot(Math.max(Math.abs(x) - 0.215, 0), Math.max(Math.abs(y) - 0.215, 0)) - 0.19;
    rgba.set(Math.hypot(x, y) < 0.18 ? [255, 250, 240] : COLORS[name]!, at * 4);
    rgba[at * 4 + 3] = 255 * Math.min(Math.max(0.5 - corner * SIDE, 0), 1);
  }
  const made = decodedImage({ width: SIDE, height: SIDE, rgba });
  if (made.kind !== "decoded") {
    throw new Error(`the icon's pixels are refused: ${made.kind}`);
  }
  return made.image;
}

/** Never opened: the entries stand in for the reading of it. */
const file = (name: string): AppIconFile => ({ folder: "/usr/share/icons", file: name, stamp: "1" });

const app = (name: string): SwitchItem => ({ key: name, name, icon: name in COLORS ? file(name) : undefined, isStuck: false, isAsking: false });

const ALL: readonly SwitchItem[] = Object.keys(COLORS).map(app);
const FIVE = ALL.slice(0, 5);

/** An app with no icon beside ones with: one of each does not answer, one of each asks. */
const MARKED: readonly SwitchItem[] = [app("Files"), { ...app("Videos"), isStuck: true }, { ...app("Mail"), isAsking: true }, { ...app("Chess"), isStuck: true }, { ...app("Clock"), isAsking: true }];

/** More than one row holds at any size of icon, with a long name and one app with no icon. */
const MANY: readonly SwitchItem[] = [
  ...ALL,
  app("Remote Desktop Connection Manager"),
  ...Array.from({ length: 15 }, (_, i): SwitchItem => ({ ...ALL[i % ALL.length]!, key: `again-${i}` })),
];

const LONG: readonly SwitchItem[] = [app("Remote Desktop Connection Manager"), ...FIVE, { ...app("Office Text Documents and Spreadsheets"), key: "office" }];

//
// Props.
//

interface ShownProps {
  readonly items: readonly SwitchItem[];
  readonly selected: number;
  /** Over a made-up desktop, on which the plate's material is seen. */
  readonly hasDesktop: boolean;
}

//
// Style.
//

const Screen = tiwi.view`
  relative
  overflow-hidden
`;

const Behind = tiwi.view`
  absolute
  rounded-xl
  corner-continuous
  bg-surface-1
  border-hairline
  border-line-1
  shadow-floating
`;

const Words = tiwi.text`
  absolute
  text-2xl
  font-semibold
  text-primary
`;

const Block = tiwi.view`
  absolute
  rounded-lg

  ${{
    hue: {
      blue: "bg-[#2f6fe0]",
      red: "bg-[#c8453c]",
    },
  }}
`;

const Middle = tiwi.view`
  absolute
  flex
  items-center
  justify-center
`;

//
// Component.
//

const Shown: FC<ShownProps> = props => {
  const { items, selected, hasDesktop } = props;
  const pictures = useMemo(() => new Map(Object.keys(COLORS).map(name => [name, picture(name)])), []);
  const height = hasDesktop ? DESKTOP_HEIGHT : HEIGHT;

  return (
    <Fakes fakes={[fake(useAppIcon, icon => ({ image: icon && pictures.get(icon.file) }))]}>
      <Screen role="none" style={{ w: WIDTH, h: height }}>
        {hasDesktop ? (
          <>
            <WallpaperField wallpaper={WALLPAPERS.cold} w={WIDTH} h={height} />
            <Behind role="none" style={{ abs: [90, 80], w: 640, h: 460 }}>
              <Words style={{ abs: [28, 24] }}>Trip to Lisbon</Words>
              <Block role="none" $hue="blue" style={{ abs: [28, 80], w: 580, h: 340 }} />
            </Behind>
            <Behind role="none" style={{ abs: [560, 250], w: 620, h: 480 }}>
              <Words style={{ abs: [28, 24] }}>Documents</Words>
              <Block role="none" $hue="red" style={{ abs: [28, 80], w: 260, h: 200 }} />
            </Behind>
          </>
        ) : null}
        <Middle role="none" style={{ abs: [0, 0], w: WIDTH, h: height }}>
          <SwitcherRow items={items} selected={selected} width={WIDTH} testID="switcher" onPick={() => {}} />
        </Middle>
      </Screen>
    </Fakes>
  );
};

//
// Entries.
//

const show = (title: string, items: readonly SwitchItem[], selected: number, hasDesktop = false) =>
  entry(`Switching apps: ${title}`, () => <Shown items={items} selected={selected} hasDesktop={hasDesktop} />, { group: GROUP, size: "content" });

export const One = show("one app", ALL.slice(0, 1), 0);
export const Five = show("five apps", FIVE, 1);
export const Marked = show("does not answer, with no icon", MARKED, 3);
export const MarkedIcon = show("does not answer", MARKED, 1);
export const Many = show("more than a row holds", MANY, 14);
export const LongFirst = show("a long name at the row's start", LONG, 0);
export const LongLast = show("a long name at the row's end", LONG, LONG.length - 1);
export const OverDesktop = show("over a desktop", ALL.slice(0, 8), 1, true);
