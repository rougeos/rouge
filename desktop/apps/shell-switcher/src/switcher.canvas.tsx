// The row of apps on the canvas (T2208), over the apps of the approved round with our approved icons.
// The row as it ships; the compositor's part is not here.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { approvedIconFakes, approvedIconFile, type ApprovedApp } from "@rouge-kit/components/canvas-icons";
import { Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { WallpaperField } from "../../../../kit/apps/prototypes/materials/wallpaperField.tsx";
import { WALLPAPERS } from "../../../../kit/apps/prototypes/materials/wallpaper-tint.ts";
import { SwitcherRow } from "./switcherRow.tsx";
import type { SwitchItem } from "./switchItems.ts";

//
// Constants.
//

const GROUP = "Desktop/Switching apps";
const WIDTH = 1280, HEIGHT = 340, DESKTOP_HEIGHT = 800;
/** The apps of the round. */
const APPS = ["Messages", "Files", "Notes", "Mail", "Calendar", "Browser", "Photos", "Music", "Videos", "Terminal", "Settings", "Software", "Passwords", "Agents"];

/** The approved icon of an app where it has another name. */
const ICONS: Readonly<Record<string, ApprovedApp>> = { Software: "Store" };

/** A name that is not of the round is an app with no icon. */
const app = (name: string): SwitchItem => ({ key: name, name, icon: APPS.includes(name) ? approvedIconFile(ICONS[name] ?? name as ApprovedApp) : undefined, isStuck: false, isAsking: false });

const ALL: readonly SwitchItem[] = APPS.map(app);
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
  const height = hasDesktop ? DESKTOP_HEIGHT : HEIGHT;

  return (
    <Fakes fakes={approvedIconFakes()}>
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
