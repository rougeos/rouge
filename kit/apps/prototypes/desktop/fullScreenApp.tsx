// The stand-in apps the bar comes down over (T1639), all of our own drawing: a film (the lock
// screen's moving scene), a library with its toolbar at the very top, and a game that holds the
// pointer. Full screen, or in a window once the bar's button has left full screen.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { chevronLeft, chevronRight, plus, share } from "@rouge-kit/icons";
import { IconButton, JoinedButtons, Toolbar, ToolbarSpace, ToolbarTitle, WindowFrame } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { GoldBackground } from "../lock-screen/goldBackground.tsx";
import { USERS } from "../lock-screen/users.ts";
import type { FullScreenApp as AppKind } from "./useFullScreenBar.ts";

//
// Constants.
//

/** The window's size once full screen is left. */
const WINDOW_W = 960;
const WINDOW_H = 600;
/** A window's title bar without a toolbar. */
const TITLE_H = 38;

const TILES = [
  "#3b6fb0", "#b0603b", "#4f8f5b", "#8a5aa8", "#b0913b", "#3b9aa0",
  "#a8485f", "#5f6fb8", "#6f8a3b", "#b07a4a", "#47808f", "#8f4f8a",
];

//
// Props.
//

interface FullScreenAppProps {
  readonly app: AppKind;
  readonly name: string;
  readonly isFullScreen: boolean;
  /** Previews only: no scene moves. */
  readonly isStill: boolean;
  /** A press on one of the app's own controls. */
  readonly onPress: () => void;
  /** The window's green light. */
  readonly onZoom: () => void;
}

//
// Style.
//

const Scene = tiwi.view`
  relative
  overflow-hidden
`;

const Tiles = tiwi.view`
  flex
  flex-row
  flex-wrap
  grow
  gap-4
  p-4
  overflow-hidden
`;

const Tile = tiwi.view`
  w-[220px]
  h-[150px]
  rounded-lg
  corner-continuous
`;

const World = tiwi.view`
  absolute
  inset-0
  bg-[#0b0f14]
`;

const Ground = tiwi.view`
  absolute
  inset-x-0
  bottom-0
  h-1/2
  bg-[#121922]
`;

const Block = tiwi.view`
  absolute
  bg-[#1a2430]
`;

const Cross = tiwi.view`
  absolute
  bg-white/80
`;

//
// Component.
//

export const FullScreenApp: FC<FullScreenAppProps> = props => {
  const { app, name, isFullScreen, isStill, onPress, onZoom } = props;
  const w = isFullScreen ? 1440 : WINDOW_W;
  const h = isFullScreen ? 900 : WINDOW_H - TITLE_H;

  if (app === "library") {
    return (
      <WindowFrame
        title={name}
        isAppWindow={isFullScreen}
        width={isFullScreen ? undefined : WINDOW_W}
        height={isFullScreen ? undefined : WINDOW_H}
        testID="full-screen-window"
        onZoom={onZoom}
        toolbar={
          <Toolbar label={name}>
            <JoinedButtons label={t`Navigation`}>
              <IconButton label={t`Back`} icon={chevronLeft} testID="full-screen-back" onPress={onPress} />
              <IconButton label={t`Forward`} icon={chevronRight} onPress={onPress} />
            </JoinedButtons>
            <ToolbarTitle title={name} />
            <ToolbarSpace />
            <IconButton label={t`Add`} icon={plus} onPress={onPress} />
            <IconButton label={t`Share`} icon={share} onPress={onPress} />
          </Toolbar>
        }
      >
        <Tiles role="none">
          {TILES.map((color) => <Tile key={color} role="none" style={{ fill: color }} />)}
          {isFullScreen ? TILES.map((color) => <Tile key={`${color}-2`} role="none" style={{ fill: color }} />) : null}
        </Tiles>
      </WindowFrame>
    );
  }

  const scene = (
    <Scene role="none" style={{ w, h }}>
      {app === "film" ? (
        <GoldBackground w={w} h={h} color={USERS[0]!.color} speed={1} density="medium" isFrozen={isStill} />
      ) : (
        <World role="none">
          <Ground role="none" />
          <Block role="none" style={{ abs: [w * 0.12, h * 0.34], w: w * 0.09, h: h * 0.24 }} />
          <Block role="none" style={{ abs: [w * 0.26, h * 0.42], w: w * 0.06, h: h * 0.14 }} />
          <Block role="none" style={{ abs: [w * 0.7, h * 0.28], w: w * 0.13, h: h * 0.32 }} />
          <Cross role="none" style={{ abs: [w / 2 - 12, h / 2 - 1], w: 24, h: 2 }} />
          <Cross role="none" style={{ abs: [w / 2 - 1, h / 2 - 12], w: 2, h: 24 }} />
        </World>
      )}
    </Scene>
  );
  return isFullScreen ? scene : <WindowFrame title={name} width={WINDOW_W} height={WINDOW_H} testID="full-screen-window" onZoom={onZoom}>{scene}</WindowFrame>;
};
