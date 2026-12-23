// Everything an icon in the dock can say, side by side (T780, T662): each on a piece of the dock over
// a wallpaper, with the name the pointer shows and what it means.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t, type Text } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { STRENGTH, WALLPAPERS, chromeStyle, windowSample } from "../materials/wallpaper-tint.ts";
import { APPS, type AppId } from "./dock-apps.ts";
import type { RunningMark } from "./dock-choices.ts";
import { METRICS } from "./dock-geometry.ts";
import { DockAppFace, DockAppMarks, type AppBadge } from "./dockAppFace.tsx";
import { DockFolderFace } from "./dockFolderFace.tsx";
import { appLabel } from "./dockMenus.ts";
import type { AppState } from "./useDockDesktop.ts";

//
// Constants.
//

const M = METRICS.regular;
const SWATCH_W = 208, SWATCH_H = 132;
const PIECE = M.tile + 2 * M.inset;

//
// Props.
//

interface StateCellProps {
  /** The name the pointer shows over it. */
  readonly name: Text;
  readonly title: Text;
  readonly meaning: ReactNode;
  /** What is in the dock's tile. */
  readonly children: ReactNode;
}

interface AppStateCellProps {
  readonly app: AppId;
  readonly state: AppState;
  readonly isInFront?: boolean;
  readonly mark?: RunningMark;
  readonly badge?: AppBadge;
  readonly title: Text;
  readonly children: ReactNode;
}

//
// Style.
//

const Page = tiwi(Row)`
  flex-wrap
  gap-5
`;

const Cell = tiwi(Column)`
  gap-1
`;

const Swatch = tiwi.view`
  relative
  overflow-hidden
  mb-1.5
  rounded-xl
  corner-continuous
`;

const Piece = tiwi.view`
  absolute
  corner-continuous
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
`;

const Tile = tiwi.view`
  absolute
`;

const NamePlace = tiwi.view`
  absolute
  flex
  flex-row
  justify-center
`;

const Name = tiwi.view`
  px-2
  py-[3px]
  rounded-[9px]
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-xs
`;

const NameText = tiwi.text`
  text-[13px]
  leading-[18px]
  text-primary
`;

const Title = tiwi.text`
  text-[13px]
  leading-[18px]
  font-semibold
  text-primary
`;

const Meaning = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

const StateCell: FC<StateCellProps> = props => {
  const { name, title, meaning, children } = props;
  const wallpaper = WALLPAPERS.warm;
  const sample = windowSample(wallpaper, [SWATCH_W, SWATCH_H], "whole", [0, 0, SWATCH_W, SWATCH_H]);
  const height = M.inset + M.tile + M.foot;
  const top = SWATCH_H - height - 14;

  return (
    <Cell style={{ w: SWATCH_W }}>
      <Swatch role="none" style={{ w: SWATCH_W, h: SWATCH_H }}>
        <WallpaperField wallpaper={wallpaper} w={SWATCH_W} h={SWATCH_H} />
        <NamePlace role="none" style={{ abs: [0, top - 30], w: SWATCH_W }}><Name role="none"><NameText>{name}</NameText></Name></NamePlace>
        <Piece role="none" style={{ abs: [(SWATCH_W - PIECE) / 2, top], w: PIECE, h: height, radius: M.radius, ...chromeStyle("material", sample, STRENGTH.strong) }}>
          <Tile role="none" style={{ abs: [M.inset, M.inset], w: M.tile, h: M.tile }}>
            {children}
          </Tile>
        </Piece>
      </Swatch>
      <Title>{title}</Title>
      <Meaning>{meaning}</Meaning>
    </Cell>
  );
};

const AppStateCell: FC<AppStateCellProps> = props => {
  const { app, state, isInFront = false, mark = "dot", badge, title, children } = props;
  return (
    <StateCell name={appLabel(APPS[app], state)} title={title} meaning={children}>
      <DockAppFace app={APPS[app]} tile={M.tile} />
      <DockAppMarks tile={M.tile} foot={M.foot} state={state} isInFront={isInFront} mark={mark} badge={badge} />
    </StateCell>
  );
};

export const DockStates: FC = () => (
  <Page style={{ w: 5 * SWATCH_W + 4 * 20 }}>
    <AppStateCell app="calendar" state="closed" title={t`Not running`}><Tr>Only the icon. A press starts the app.</Tr></AppStateCell>
    <AppStateCell app="files" state="running" title={t`Running`}><Tr>A dot under it, with windows or without.</Tr></AppStateCell>
    <AppStateCell app="files" state="running" isInFront mark="longer" title={t`In front, the second option`}><Tr>The dot is longer for the app that has the keyboard.</Tr></AppStateCell>
    <AppStateCell app="notes" state="starting" title={t`Starting`}><Tr>The dot is there from the press and pulses until the window opens.</Tr></AppStateCell>
    <AppStateCell app="photos" state="late" title={t`Not open after 10 seconds`}><Tr>Dark with a spinner, which turns for 10 seconds and then stays still. Its menu has Force Quit.</Tr></AppStateCell>
    <AppStateCell app="terminal" state="stuck" title={t`Not answering`}><Tr>The same look after 3 seconds without an answer, and its window has it too.</Tr></AppStateCell>
    <AppStateCell app="music" state="ended" title={t`Quit by a fault`}><Tr>Said until a press starts it again, or Dismiss in its menu.</Tr></AppStateCell>
    <AppStateCell app="mail" state="running" badge={3} title={t`Things that wait`}><Tr>A count, when the app gives one.</Tr></AppStateCell>
    <AppStateCell app="agents" state="running" badge="asks" title={t`Asks for you`}><Tr>The same badge with a point: it needs an answer and has no number.</Tr></AppStateCell>
    <StateCell name={t`Downloads`} title={t`A download under way`} meaning={<Tr>On the folder it goes to, wherever Downloads is set to be.</Tr>}>
      <DockFolderFace role="downloads" share={0.62} tile={M.tile} />
    </StateCell>
  </Page>
);
