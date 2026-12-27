// Shadows: each token on a plain box, spaced so no two shadows meet, for test/shadows-vs-browser.mjs
// to compare with a browser's rendering of the same CSS values.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { Text } from "./text.tsx";

//
// Types.
//

type When = "before" | "after";

//
// Constants.
//

export const SHADOW_TOKENS = ["xs", "sm", "lg", "floating", "dialog"] as const;

// Shadows: choose. The same menu-like popup (12 px continuous corners, surface-1, a 0.5 px line-2
// hairline, 28 px rows) under four shadows, for the owner to pick the popup's. Each label gives
// the exact CSS. A: the token popups use today; B: the floating token (the motion entry's
// dropdown uses it, the likely one judged too strong); C and D: lighter, in the manner of
// classic macOS menus, a soft short shadow with the hairline doing the separating. Each shadow is
// a literal variant of the template (classes handed over at run time are not compiled).
const CHOICES = [
  ["A · shadow-lg (menus today)", "0 10 15 −3 black 10%, 0 4 6 −4 black 10%", "a"],
  ["B · shadow-floating (floating panels)", "0 24 72 black 28%, 0 8 24 black 16%", "b"],
  ["C · soft and short", "0 4 12 black 12%, 0 1 3 black 8%", "c"],
  ["D · faint", "0 2 8 black 8%", "d"],
] as const;
// Shadows: every elevation, before and after (T142). Each shadow token on a plain surface, in a row
// "before" (the values before T142, written out: the light ones in both appearances, and T127's dark
// window shadows) over a row "after" (the tokens as they are now, each with its dark value), on three
// grounds: a dark one, a wallpaper's mid blue (flat, so that every point of it is a reference), and
// another window's surface. The canvas draws it in light and in dark; in light only the window's
// two differ (T155).
// test/shadows-elevation.mjs reads the pixels at and below each surface's bottom edge.
export const ELEVATIONS = ["xs", "sm", "menu", "lg", "floating", "dialog", "window", "window-inactive"] as const;
const LABELS: Record<(typeof ELEVATIONS)[number], string> = {
  xs: "xs · tooltip", sm: "sm · thumb", menu: "menu", lg: "lg", floating: "floating", dialog: "dialog", window: "window", "window-inactive": "window, inactive",
};
const WHEN_LABEL: Record<When, string> = { before: "Before", after: "After" };
// What the light window shadow is against macOS's (T155): opacity below the window's bottom edge at
// 2, 4, 8, 16, 24, 32, 48 and 64 pt, and where it falls under 2%, measured on this entry's snapshot
// at scale 2 by test/shadows-window-macos.mjs (remote machine, 2026-12-22) and in the macOS test VM.
const LIGHT_NOTE = [
  "Light, selected: 0 18 41 black 42%. Below the window: .33 .32 .29 .23 .16 .10 .03 0, 51 pt; macOS .32 .31 .28 .22 .16 .10 .03 .01, 52 pt. Before: .33 .31 .28 .23 .17 .14 .09 .05, 83 pt.",
  "Light, not selected: 0 7 17 black 24%. Below the window: .18 .16 .11 .04 0 0 0 0, 18 pt; macOS .16 .15 .11 .03 .01 0 0 0, 17 pt. Before: .10 .08 .05 .01 0 0 0 0, 13 pt.",
] as const;

//
// Props.
//

interface WinProps {
  readonly when: When;
  readonly state: "active" | "inactive";
  readonly size: "probe" | "scene";
  readonly testID?: string;
}

//
// Style.
//

const Line = tiwi.view`
  flex
  flex-row
  items-start
  gap-[280px]
`;

const Pad = tiwi.view`
  px-[140px]
  pt-[60px]
  pb-[180px]
`;

const Box = tiwi.view`
  w-24
  h-16
  rounded-xl
  bg-surface-1

  ${{
    token: {
      xs: "shadow-xs",
      sm: "shadow-sm",
      lg: "shadow-lg",
      floating: "shadow-floating",
      dialog: "shadow-dialog",
    },
  }}
`;

const Stage = tiwi.view`
  flex
  flex-row
  items-start
  gap-12
  px-12
  pt-12
  pb-32
`;

const Choice = tiwi.view`
  flex
  flex-col
  gap-3
  w-64
`;

const Popup = tiwi.view`
  flex
  flex-col
  w-48
  p-1
  rounded-xl
  corner-continuous
  bg-surface-1
  border-hairline
  border-line-2

  ${{
    shadow: {
      a: "shadow-lg",
      b: "shadow-[0_24px_72px_rgb(0_0_0/0.28),0_8px_24px_rgb(0_0_0/0.16)]",
      c: "shadow-[0_4px_12px_rgb(0_0_0/0.12),0_1px_3px_rgb(0_0_0/0.08)]",
      d: "shadow-[0_2px_8px_rgb(0_0_0/0.08)]",
    },
  }}
`;

const Item = tiwi.view`
  flex
  flex-row
  items-center
  h-7
  px-2
`;

const Names = tiwi(Column)`
  gap-1
`;

const Ground = tiwi.view`
  flex
  flex-col
  gap-[88px]
  ps-6
  pe-12
  pt-9
  pb-[88px]

  ${{
    tone: {
      dark: "bg-[#1e1e1e]",
      wallpaper: "bg-[#5b7fae]",
      window: "bg-chrome",
    },
  }}
`;

const Row = tiwi.view`
  flex
  flex-row
  items-center
  gap-16
`;

const RowName = tiwi.text`
  w-14
  text-xs

  ${{
    tone: {
      dark: "text-white/70",
      wallpaper: "text-white/90",
      window: "text-secondary",
    },
  }}
`;

const Before = tiwi.view`
  w-20
  h-12
  border-hairline
  border-line-1
  dark:border-line-2

  ${{
    kind: {
      plain: `
        rounded-xl
        bg-surface-1
        dark:bg-surface-2
      `,
      window: `
        rounded-window
        corner-continuous
        bg-chrome
      `,
    },
    el: {
      xs: "shadow-[0_1px_2px_0_rgb(0_0_0/0.05)]",
      sm: "shadow-[0_1px_3px_0_rgb(0_0_0/0.1),0_1px_2px_-1px_rgb(0_0_0/0.1)]",
      menu: "shadow-[0_4px_12px_rgb(0_0_0/0.12),0_1px_3px_rgb(0_0_0/0.08)]",
      lg: "shadow-[0_10px_15px_-3px_rgb(0_0_0/0.1),0_4px_6px_-4px_rgb(0_0_0/0.1)]",
      floating: `
        shadow-[inset_0_0_0_0.5px_rgb(0_0_0/0.2),0_24px_72px_rgb(0_0_0/0.28),0_8px_24px_rgb(0_0_0/0.16)]
        dark:shadow-[inset_0_0_0_0.5px_rgb(255_255_255/0.2),0_24px_72px_rgb(0_0_0/0.28),0_8px_24px_rgb(0_0_0/0.16)]
      `,
      dialog: "shadow-[0_24px_80px_rgb(0_0_0/0.32),0_8px_24px_rgb(0_0_0/0.18)]",
      window: `
        shadow-[0_24px_80px_rgb(0_0_0/0.32),0_8px_24px_rgb(0_0_0/0.18)]
        dark:shadow-[0_0_0_1px_rgb(0_0_0/0.6),0_2px_6px_rgb(0_0_0/0.4),0_24px_72px_rgb(0_0_0/0.6)]
      `,
      "window-inactive": `
        shadow-[0_10px_15px_-3px_rgb(0_0_0/0.1),0_4px_6px_-4px_rgb(0_0_0/0.1)]
        dark:shadow-[0_0_0_1px_rgb(0_0_0/0.5),0_1px_3px_rgb(0_0_0/0.3),0_12px_36px_rgb(0_0_0/0.42)]
      `,
    },
  }}
`;

const After = tiwi.view`
  w-20
  h-12
  border-hairline
  border-line-1
  dark:border-line-2

  ${{
    kind: {
      plain: `
        rounded-xl
        bg-surface-1
        dark:bg-surface-2
      `,
      window: `
        rounded-window
        corner-continuous
        bg-chrome
      `,
    },
    el: {
      xs: "shadow-xs",
      sm: "shadow-sm",
      menu: "shadow-menu",
      lg: "shadow-lg",
      floating: "shadow-floating",
      dialog: "shadow-dialog",
      window: "shadow-window",
      "window-inactive": "shadow-window-inactive",
    },
  }}
`;

const Heads = tiwi.view`
  flex
  flex-row
  gap-16
  ps-36
  pt-4
  pb-2
  bg-surface-1
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Grounds = tiwi.view`
  flex
  flex-col
`;

const Head = tiwi.view`
  w-20
`;

// Window shadows: macOS's size, before and after (T155). Top: one window of each kind alone on white,
// before (the tokens' values before T155, written out) and after (shadow-window and
// shadow-window-inactive), for test/shadows-window-macos.mjs to read the shadow's darkness by
// distance from each edge and set it beside macOS's. Below: a selected window over an unselected
// one, before and after, on a plain ground and on a wallpaper. The note above says what the light
// values are against macOS's; dark's are in kit/design/tokens.md.
const WinBefore = tiwi.view`
  flex
  flex-col
  rounded-window
  corner-continuous
  bg-chrome
  ring-[0.5px]
  ring-line-2

  ${{
    state: {
      active: `
        shadow-[0_24px_80px_rgb(0_0_0/0.32),0_8px_24px_rgb(0_0_0/0.18)]
        dark:shadow-[0_0_0_1px_rgb(0_0_0/0.6),0_2px_6px_rgb(0_0_0/0.4),0_24px_72px_rgb(0_0_0/0.6)]
      `,
      inactive: `
        shadow-[0_10px_15px_-3px_rgb(0_0_0/0.1),0_4px_6px_-4px_rgb(0_0_0/0.1)]
        dark:shadow-[0_0_0_1px_rgb(0_0_0/0.5),0_1px_3px_rgb(0_0_0/0.3),0_12px_36px_rgb(0_0_0/0.42)]
      `,
    },
    size: {
      probe: `
        w-[240px]
        h-[150px]
      `,
      scene: `
        w-[200px]
        h-[120px]
      `,
    },
  }}
`;

const WinAfter = tiwi.view`
  flex
  flex-col
  rounded-window
  corner-continuous
  bg-chrome
  ring-[0.5px]
  ring-line-2

  ${{
    state: {
      active: "shadow-window",
      inactive: "shadow-window-inactive",
    },
    size: {
      probe: `
        w-[240px]
        h-[150px]
      `,
      scene: `
        w-[200px]
        h-[120px]
      `,
    },
  }}
`;

const WinTitle = tiwi.text`
  self-center
  pt-2
  text-xs
  font-semibold

  ${{
    state: {
      active: "text-primary",
      inactive: "text-secondary",
    },
  }}
`;

const SceneGround = tiwi.view`
  flex
  flex-row
  gap-[60px]
  px-[50px]
  pt-[50px]
  pb-[100px]

  ${{
    tone: {
      plain: `
        bg-[#ececec]
        dark:bg-[#1e1e1e]
      `,
      wallpaper: "bg-[#5b7fae]",
    },
  }}
`;

const Note = tiwi.view`
  flex
  flex-col
  gap-1
  p-4
  max-w-[720px]
`;

const Probes = tiwi.view`
  flex
  flex-col
  gap-[130px]
  px-[110px]
  pt-[70px]
  pb-[120px]
  bg-white
  self-start
`;

const ProbeRow = tiwi.view`
  flex
  flex-row
  gap-[110px]
`;

const Scenes = tiwi.view`
  flex
  flex-row
`;

const Scene = tiwi.view`
  relative
  w-[340px]
  h-[190px]
`;

const BackWindow = tiwi.view`
  absolute
  top-0
  start-0
`;

const FrontWindow = tiwi.view`
  absolute
  top-[70px]
  start-[130px]
`;

//
// Component.
//

const Win: FC<WinProps> = props => {
  const { when, state, size, testID } = props;
  const Box = when === "before" ? WinBefore : WinAfter;
  return <Box $state={state} $size={size} testID={testID}><WinTitle $state={state}>{`${WHEN_LABEL[when]}, ${state === "active" ? "selected" : "not selected"}`}</WinTitle></Box>;
};

const WindowShadowsMacosEntry: FC = () => {
  return (
    <Grounds>
      <Note testID="wsh-note">
        <Text $tone="secondary">{LIGHT_NOTE[0]}</Text>
        <Text $tone="secondary">{LIGHT_NOTE[1]}</Text>
      </Note>
      <Probes testID="wsh-probes">
        {(["active", "inactive"] as const).map((state) => (
          <ProbeRow key={state}>
            {(["before", "after"] as const).map((when) => (
              <Win key={when} when={when} state={state} size="probe" testID={`wsh-probe-${when}-${state}`} />
            ))}
          </ProbeRow>
        ))}
      </Probes>
      <Scenes>
        {(["plain", "wallpaper"] as const).map((tone) => (
          <SceneGround key={tone} $tone={tone}>
            {(["before", "after"] as const).map((when) => (
              <Scene key={when}>
                <BackWindow><Win when={when} state="inactive" size="scene" /></BackWindow>
                <FrontWindow><Win when={when} state="active" size="scene" /></FrontWindow>
              </Scene>
            ))}
          </SceneGround>
        ))}
      </Scenes>
    </Grounds>
  );
};

//
// Entries.
//

export const ShadowChoice = entry("Shadows: choose", () => (
  <Stage>
    {CHOICES.map(([name, css, cls]) => (
      <Choice key={name}>
        <Names>
          <Text $weight="medium">{name}</Text>
          <Text $tone="secondary">{css}</Text>
        </Names>
        <Popup $shadow={cls} role="menu" aria-label={name}>
          {["Rename", "Duplicate", "Move to…", "Delete"].map((t) => <Item key={t}><Text>{t}</Text></Item>)}
        </Popup>
      </Choice>
    ))}
  </Stage>
), { group: "Foundations/Shadows", size: "content" });

export const ShadowTokens = entry("Shadow tokens", () => (
  <Pad>
    <Line>
      {SHADOW_TOKENS.map((t) => <Box key={t} $token={t} role="image" aria-label={`shadow@${t}`} />)}
    </Line>
  </Pad>
), { group: "Lab/Fixtures", size: "content" });

export const ElevationShadows = entry("Shadows: every elevation, before and after", () => (
  <Grounds>
    <Heads>{ELEVATIONS.map((e) => <Head key={e}><Caption>{LABELS[e]}</Caption></Head>)}</Heads>
    {(["dark", "wallpaper", "window"] as const).map((ground) => (
      <Ground key={ground} $tone={ground} testID={`sh-ground-${ground}`}>
        {(["before", "after"] as const).map((when) => (
          <Row key={when}>
            <RowName $tone={ground}>{when === "before" ? "Before" : "After"}</RowName>
            {ELEVATIONS.map((e) => (
              when === "before"
                ? <Before key={e} $el={e} $kind={e.startsWith("window") ? "window" : "plain"} testID={`sh-${when}-${e}-${ground}`} />
                : <After key={e} $el={e} $kind={e.startsWith("window") ? "window" : "plain"} testID={`sh-${when}-${e}-${ground}`} />
            ))}
          </Row>
        ))}
      </Ground>
    ))}
  </Grounds>
), { group: "Foundations/Shadows", size: "content" });
export const WindowShadowsMacos = entry("Window shadows: macOS's size, before and after", () => <WindowShadowsMacosEntry />, { group: "Foundations/Shadows", size: "content" });
