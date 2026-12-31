// Window buttons: the gray ones (T2306). The owner, after choosing Rich: "for the grey signs, that we
// use for like the Peek feature, we should make it with transparency and test on different window
// backgrounds (with wallpaper under)". Gray is a button drawn without the accent: in Peek's panel, in
// a window behind, and one the window refuses. Three see-through strengths beside the solid gray of
// the last sheet, on opaque and see-through windows over a wallpaper. Drawn here only: the frames are
// the library's, with these buttons put in the header's place, Peek's panel is a copy of the one on
// its branch (T650), and nothing in the library changes.
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { minus, plus, x } from "@rouge-kit/icons";
import {
  Column, Icon, Pressable, Row, SegmentedControl, Toolbar, ToolbarSpace, ToolbarTitle, WindowChromeContext, WindowContent,
  WindowFrame, WindowTitle,
} from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { MATERIAL } from "./material.ts";
import { WALLPAPERS, type WallpaperId } from "./wallpaper-tint.ts";
import { WallpaperField } from "./wallpaperField.tsx";

//
// Types.
//

type Strength = "solid" | "faint" | "middle" | "strong";
type Kind = "close" | "minimize" | "zoom";
type State = "rest" | "signs" | "pressed";
type Ground = "plain" | "material" | "sidebar" | "peek";

//
// Constants.
//

const KINDS: readonly Kind[] = ["close", "minimize", "zoom"];
const GLYPHS = { close: x, minimize: minus, zoom: plus } as const;

// The pick stands right under the solid gray, so that the two are seen together without scrolling.
const STRENGTHS: readonly { readonly strength: Strength; readonly short: string; readonly name: string }[] = [
  { strength: "solid", short: "Solid", name: "0 · Solid gray, the last sheet's discs" },
  { strength: "middle", short: "B", name: "B · Middle see-through: black 15%, white 22% in dark (my pick)" },
  { strength: "faint", short: "A", name: "A · Faint see-through: black 10%, white 17% in dark (Peek's branch now)" },
  { strength: "strong", short: "C", name: "C · Strong see-through: black 22%, white 30% in dark" },
];

// Rich on the default yellow, light and dark: each button's color, and its top and bottom when lit.
const RICH = {
  close: { face: { l: "#f0b100", d: "#d08700" }, top: { l: "#ffbf0d", d: "#ec9900" }, bottom: { l: "#dea400", d: "#be7b00" } },
  minimize: { face: { l: "#e7961a", d: "#c56d10" }, top: { l: "#eaa233", d: "#df7b12" }, bottom: { l: "#d88c17", d: "#b4640f" } },
  zoom: { face: { l: "#e07b1b", d: "#b75622" }, top: { l: "#e68931", d: "#cf6126" }, bottom: { l: "#d07219", d: "#a84f1f" } },
} as const;

const GROUNDS: readonly { readonly ground: Ground; readonly name: string }[] = [
  { ground: "plain", name: "Opaque title bar" },
  { ground: "material", name: "Window material" },
  { ground: "sidebar", name: "Material, darker sidebar row" },
  { ground: "peek", name: "Peek's material" },
];

const WALLS: { value: WallpaperId; label: string }[] = [
  { value: "vivid", label: "Colorful" },
  { value: "bright", label: "Light" },
  { value: "night", label: "Dark" },
];

const SCENE = { w: 912, h: 200 };

//
// Props.
//

interface DiscProps {
  readonly strength: Strength;
  readonly kind: Kind;
  readonly isGray: boolean;
  readonly hasSign: boolean;
  readonly isHeld?: boolean;
}

interface ButtonProps {
  readonly strength: Strength;
  readonly kind: Kind;
  readonly isGray: boolean;
  readonly hasSign: boolean;
  readonly isRefused?: boolean;
}

interface LightsProps {
  readonly strength: Strength;
  readonly isActive: boolean;
  readonly isMinimizeRefused?: boolean;
}

interface WindowSampleProps {
  readonly strength: Strength;
  readonly title: string;
  readonly isActive: boolean;
  readonly hasMaterial: boolean;
}

interface PeekProps {
  readonly strength: Strength;
}

interface CaseProps {
  readonly caption: string;
  readonly children: ReactNode;
}

interface SceneProps {
  readonly strength: Strength;
  readonly wallpaper: WallpaperId;
}

interface StripProps {
  readonly strength: Strength;
  readonly state: State;
}

interface TileProps {
  readonly ground: Ground;
  readonly wallpaper: WallpaperId;
  readonly w: number;
  readonly h: number;
  readonly children: ReactNode;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-6
  p-4
  w-[944px]
  text-primary
`;

const Heading = tiwi.text`
  text-sm
  font-semibold
`;

const Name = tiwi.text`
  text-xs
  font-medium
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Across = tiwi(Row)`
  items-center
`;

const Block = tiwi(Column)`
  gap-2
`;

const Scene = tiwi.view`
  relative
  w-[912px]
  h-[200px]
  rounded-xl
  corner-continuous
  overflow-hidden
`;

const Over = tiwi(Row)`
  absolute
  inset-0
  p-3
  gap-3
  items-end
`;

const Case = tiwi(Column)`
  gap-1.5
  items-center
`;

// A wallpaper can be any color, so its captions stand on their own material.
const Chip = tiwi.view`
  px-1.5
  rounded-md
  bg-material
  backdrop-material
`;

const Lead = tiwi(Row)`
  ms-2
  items-center
  h-full
  flex-1
  min-w-0
  gap-2
`;

const Lights = tiwi.view`
  flex
  flex-row
  items-center
  shrink-0
  -mx-1
`;

const Split = tiwi.view`
  flex
  flex-row
  h-full
`;

const Side = tiwi(Column)`
  w-16
  px-2
  gap-1
`;

const SideRow = tiwi.view`
  h-4
  rounded-md

  ${{
    on: "bg-fill-2",
  }}
`;

const Lines = tiwi(Column)`
  flex-1
  p-3
  gap-2
`;

const Line = tiwi.view`
  h-2
  rounded-full
  bg-fill-2
`;

const Panel = tiwi(Column)`
  w-[210px]
  h-[132px]
  rounded-window
  corner-continuous
  overflow-hidden
  bg-material
  backdrop-material
  text-primary
  ring-[0.5px]
  ring-line-2
  shadow-dialog
`;

const PanelBar = tiwi(Row)`
  h-[38px]
  shrink-0
  items-center
  ps-[13px]
  pe-3
  gap-3
`;

const PanelLight = tiwi(Row)`
  -mx-1
`;

const Photo = tiwi.view`
  flex-1
  mx-2
  mb-2
  rounded-window-card
  corner-continuous
  bg-linear-to-b
  from-[#7fb4e0]
  to-[#d9b98a]
  dark:from-[#1d3a5c]
  dark:to-[#5a4128]
`;

const Hit = tiwi.view`
  flex
  items-center
  justify-center
  size-5
`;

// The same square, taking a press.
const Target = tiwi(Pressable)`
  flex
  items-center
  justify-center
  size-5
`;

const Face = tiwi.view`
  items-center
  justify-center
  size-3
  rounded-full

  ${{
    drop: `
      shadow-[0_0.5px_1.5px_rgb(0_0_0/0.32)]
      dark:shadow-[0_0.5px_1.5px_rgb(0_0_0/0.55)]
    `,
    gray: {
      solid: `
        bg-[#d1d1d6]
        dark:bg-[#68686e]
      `,
      faint: "bg-fill-3",
      middle: "bg-fill-4",
      strong: "bg-fill-5",
    },
  }}
`;

// Lies over the disc: its light from above, its inner edges, and what a press adds. On a see-through
// disc the light and the edges are fainter, so that what is under it still shows.
const Coat = tiwi.view`
  absolute
  inset-0
  rounded-full

  ${{
    coat: {
      lit: "",
      glow: `
        bg-linear-to-b
        from-[rgb(255_255_255/0.3)]
        to-[rgb(0_0_0/0.04)]
        dark:from-[rgb(255_255_255/0.1)]
        dark:to-[rgb(0_0_0/0.08)]
      `,
      rim: `
        shadow-[inset_0_0.5px_0_rgb(255_255_255/0.18),inset_0_-0.5px_0.5px_rgb(0_0_0/0.24),inset_0_0_0_0.5px_rgb(0_0_0/0.08)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.24),inset_0_-0.5px_0.5px_rgb(0_0_0/0.3)]
      `,
      thin: `
        shadow-[inset_0_0.5px_0_rgb(255_255_255/0.35),inset_0_-0.5px_0.5px_rgb(0_0_0/0.14)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.2),inset_0_-0.5px_0.5px_rgb(0_0_0/0.2)]
      `,
      held: "bg-fill-3",
      heldRich: `
        bg-black/16
        shadow-[inset_0_1px_1.5px_rgb(0_0_0/0.3)]
      `,
    },
  }}
`;

// The sign on an accent button, as today; on a gray one the text's color, see-through too.
const Ink = tiwi.view`
  ${{
    on: {
      accent: "text-black/55",
      gray: `
        text-black/65
        dark:text-white/80
      `,
    },
  }}
`;

const Tile = tiwi.view`
  relative
  overflow-hidden
  rounded-lg
  corner-continuous
`;

const Sheet = tiwi.view`
  absolute
  inset-1
  rounded-md
  corner-continuous
  items-center
  justify-center

  ${{
    ground: {
      plain: "bg-surface-2",
      material: `
        bg-material
        backdrop-material
      `,
      sidebar: `
        bg-material
        backdrop-material
      `,
      peek: `
        bg-material
        backdrop-material
      `,
    },
  }}
`;

// A selected sidebar row under the buttons: the darkest a see-through ground gets.
const Selected = tiwi.view`
  absolute
  inset-x-1
  inset-y-1.5
  rounded-md
  bg-fill-2
`;

const Group = tiwi.view`
  flex
  flex-row
  items-center
`;

const Enlarge = tiwi.view`
  flex
  flex-row
  scale-[3.5]
`;

//
// Component.
//

const Disc: FC<DiscProps> = props => {
  const { strength, kind, isGray, hasSign, isHeld } = props;
  const rich = RICH[kind];
  const isSolid = strength === "solid";
  return (
    <Face $gray={isGray ? strength : undefined} $drop={!isHeld} style={{ fill: isGray ? undefined : rich.face }}>
      {!isGray && !isHeld ? <Coat style={{ grad: { a: 180, s: [[0, rich.top], [1, rich.bottom]] } }} /> : undefined}
      {isGray && !isHeld ? <Coat $coat="glow" /> : undefined}
      {!isHeld ? <Coat $coat={isGray && !isSolid ? "thin" : "rim"} /> : undefined}
      {isHeld ? <Coat $coat={isGray ? "held" : "heldRich"} /> : undefined}
      {hasSign ? (
        <Ink $on={isGray ? "gray" : "accent"}>
          <Icon icon={GLYPHS[kind]} size={8} stroke={3.5} />
        </Ink>
      ) : undefined}
    </Face>
  );
};

/** One live button: its own press. A refused one takes none and has no sign. */
const Button: FC<ButtonProps> = props => {
  const { strength, kind, isGray, hasSign, isRefused } = props;
  const [isHeld, setIsHeld] = useState(false);
  return (
    <Target label={kind} isDisabled={isRefused} isFocusable={false}
      onTrack={e => setIsHeld(e.phase !== "up" && e.x >= 0 && e.y >= 0 && e.x <= e.w && e.y <= e.h)}>
      <Disc strength={strength} kind={kind} isGray={isGray || !!isRefused} hasSign={!isRefused && (hasSign || isHeld)} isHeld={isHeld && !isRefused} />
    </Target>
  );
};

/** A window's three, as the library behaves: gray in a window behind until the pointer is over them. */
const Three: FC<LightsProps> = props => {
  const { strength, isActive, isMinimizeRefused } = props;
  const [isOver, setIsOver] = useState(false);
  return (
    <Lights onHoverChange={setIsOver} role="group" aria-label="Window Controls">
      {KINDS.map(kind => (
        <Button key={kind} strength={strength} kind={kind} isGray={!isActive && !isOver} hasSign={isOver}
          isRefused={isMinimizeRefused && kind === "minimize"} />
      ))}
    </Lights>
  );
};

/** The library's window, its buttons drawn here in the header's place. */
const WindowSample: FC<WindowSampleProps> = props => {
  const { strength, title, isActive, hasMaterial } = props;
  return (
    <WindowChromeContext.Provider value={hasMaterial ? { material: MATERIAL } : {}}>
      <WindowFrame title={title} isActive={isActive} layout={hasMaterial ? "unified" : "divided"} width={216} height={150}
        header={(
          <Lead>
            <Three strength={strength} isActive={isActive} isMinimizeRefused={isActive} />
            <Toolbar label={title}>
              <ToolbarTitle title={title} />
              <ToolbarSpace />
            </Toolbar>
          </Lead>
        )}>
        {hasMaterial ? (
          <Split>
            <Side>
              <SideRow />
              <SideRow $on />
              <SideRow />
            </Side>
            <WindowContent>
              <Lines>
                <Line />
                <Line />
              </Lines>
            </WindowContent>
          </Split>
        ) : (
          <Lines>
            <Line />
            <Line />
            <Line />
          </Lines>
        )}
      </WindowFrame>
    </WindowChromeContext.Provider>
  );
};

/** Peek's panel: one gray button, its sign always shown. */
const Peek: FC<PeekProps> = props => {
  const { strength } = props;
  return (
    <Panel>
      <PanelBar>
        <PanelLight>
          <Button strength={strength} kind="close" isGray hasSign />
        </PanelLight>
        <WindowTitle title="Moonrise.jpg" />
      </PanelBar>
      <Photo />
    </Panel>
  );
};

const Labeled: FC<CaseProps> = props => {
  const { caption, children } = props;
  return (
    <Case>
      <Chip>
        <Caption>{caption}</Caption>
      </Chip>
      {children}
    </Case>
  );
};

const Desk: FC<SceneProps> = props => {
  const { strength, wallpaper } = props;
  return (
    <Scene>
      <WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={SCENE.w} h={SCENE.h} />
      <Over>
        <Labeled caption="In front, minimize refused">
          <WindowSample strength={strength} title="Files" isActive hasMaterial />
        </Labeled>
        <Labeled caption="Behind, material">
          <WindowSample strength={strength} title="Music" isActive={false} hasMaterial />
        </Labeled>
        <Labeled caption="Behind, opaque">
          <WindowSample strength={strength} title="Notes" isActive={false} hasMaterial={false} />
        </Labeled>
        <Labeled caption="Peek">
          <Peek strength={strength} />
        </Labeled>
      </Over>
    </Scene>
  );
};

/** The three, still, all gray, in one state; a press is on the middle one. */
const Strip: FC<StripProps> = props => {
  const { strength, state } = props;
  return (
    <Group>
      {KINDS.map((kind, index) => (
        <Hit key={kind}>
          <Disc strength={strength} kind={kind} isGray hasSign={state === "signs" || state === "pressed"} isHeld={state === "pressed" && index === 1} />
        </Hit>
      ))}
    </Group>
  );
};

/** A patch of one window ground, over the wallpaper. */
const Patch: FC<TileProps> = props => {
  const { ground, wallpaper, w, h, children } = props;
  return (
    <Tile style={{ w, h }}>
      <WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={w} h={h} />
      <Sheet $ground={ground}>
        {ground === "sidebar" ? <Selected /> : undefined}
        {children}
      </Sheet>
    </Tile>
  );
};

const Board: FC = () => {
  const [wallpaper, setWallpaper] = useState<WallpaperId>("vivid");
  return (
    <Page>
      <Across style={{ gap: 8 }}>
        <Caption>Wallpaper:</Caption>
        <SegmentedControl label="Wallpaper" options={WALLS} value={wallpaper} onChange={setWallpaper} />
      </Across>
      {STRENGTHS.map(({ strength, name }) => (
        <Block key={strength}>
          <Heading>{name}</Heading>
          <Desk strength={strength} wallpaper={wallpaper} />
        </Block>
      ))}

      <Block>
        <Heading>All states, on each window ground</Heading>
        <Caption>In each patch: at rest, with the signs, and the middle one pressed. A refused button looks as at rest.</Caption>
        <Row>
          <Name style={{ w: 40 }}> </Name>
          {GROUNDS.map(({ ground, name }) => <Caption key={ground} style={{ w: 218 }}>{name}</Caption>)}
        </Row>
        {STRENGTHS.map(({ strength, short }) => (
          <Across key={strength}>
            <Name style={{ w: 40 }}>{short}</Name>
            {GROUNDS.map(({ ground }) => (
              <Row key={ground} style={{ w: 218 }}>
                <Patch ground={ground} wallpaper={wallpaper} w={214} h={32}>
                  <Across style={{ gap: 6 }}>
                    <Strip strength={strength} state="rest" />
                    <Strip strength={strength} state="signs" />
                    <Strip strength={strength} state="pressed" />
                  </Across>
                </Patch>
              </Row>
            ))}
          </Across>
        ))}
      </Block>

      <Block>
        <Heading>Larger, on the window material: rest, then signs</Heading>
        <Across style={{ gap: 8 }}>
          {STRENGTHS.map(({ strength, short }) => (
            <Labeled key={strength} caption={short}>
              <Column>
                <Patch ground="material" wallpaper={wallpaper} w={216} h={72}>
                  <Enlarge>
                    <Strip strength={strength} state="rest" />
                  </Enlarge>
                </Patch>
                <Patch ground="material" wallpaper={wallpaper} w={216} h={72}>
                  <Enlarge>
                    <Strip strength={strength} state="signs" />
                  </Enlarge>
                </Patch>
              </Column>
            </Labeled>
          ))}
        </Across>
      </Block>
    </Page>
  );
};

//
// Entries.
//

export const WindowButtonsGray = entry("Window buttons: gray, see-through", () => <Board />, { group: "Components/Window", size: "content" });
