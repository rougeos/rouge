// An app's icon and what it says of the app (T780, T662), each in its own place so that two never
// cover each other:
//
// - under the icon, the mark: it is running, and here as it starts, when the mark pulses;
// - over the icon, a veil with a spinner: it cannot be used just now (it has not opened after 3
//   seconds, or it does not answer), the look its window has too (D202);
// - at the icon's top end corner, the badge: what the app wants said (a count, or that it asks for
//   the person), or that it quit by a fault.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { DockApp } from "./dock-apps.ts";
import type { RunningMark } from "./dock-choices.ts";
import type { AppState } from "./useDockDesktop.ts";
import { DockAppVeil } from "./dockAppVeil.tsx";
import { DockPicture } from "./dockPicture.tsx";

//
// Props.
//

/** A count of what waits in the app, or `asks`: it wants the person and has no number for it. */
export type AppBadge = number | "asks" | undefined;

interface DockAppFaceProps {
  readonly app: DockApp;
  readonly tile: number;
}

interface DockAppMarksProps {
  readonly tile: number;
  /** The room under the tile, where the mark is. */
  readonly foot: number;
  readonly state: AppState;
  readonly isInFront: boolean;
  readonly mark: RunningMark;
  readonly badge: AppBadge;
}

//
// Style.
//

const MarkPlace = tiwi.view`
  absolute
  flex
  flex-row
  items-center
  justify-center
`;

const Mark = tiwi.view`
  h-1
  rounded-full
  bg-inverse
  motion-resize

  ${{
    long: {
      no: "w-1",
      yes: "w-3",
    },
    pulsing: {
      no: "",
      yes: "loop-pulse",
    },
  }}
`;

const Badge = tiwi.view`
  absolute
  flex
  items-center
  justify-center
  h-4
  min-w-4
  px-1
  rounded-full

  ${{
    kind: {
      count: "bg-accent",
      fault: "bg-danger",
    },
  }}
`;

const BadgeText = tiwi.text`
  text-[11px]
  leading-[14px]
  font-semibold
  text-on-accent
`;

//
// Component.
//

export const DockAppFace: FC<DockAppFaceProps> = props => {
  const { app, tile } = props;
  return <DockPicture path={app.icon} tile={tile} />;
};

export const DockAppMarks: FC<DockAppMarksProps> = props => {
  const { tile, foot, state, isInFront, mark, badge } = props;
  const isVeiled = state === "late" || state === "stuck";
  const isMarked = state !== "closed" && state !== "ended";
  const said = state === "ended" ? "!" : badge === "asks" ? "•" : badge;

  return (
    <>
      {isVeiled ? <DockAppVeil tile={tile} /> : null}
      {isMarked ? (
        <MarkPlace role="none" style={{ abs: [0, tile], w: tile, h: foot }}>
          <Mark role="none" $long={isInFront && mark === "longer" ? "yes" : "no"} $pulsing={state === "starting" ? "yes" : "no"} />
        </MarkPlace>
      ) : null}
      {said != null ? (
        <Badge role="none" style={{ abs: [tile - 11, -4] }} $kind={state === "ended" ? "fault" : "count"}><BadgeText>{said}</BadgeText></Badge>
      ) : null}
    </>
  );
};
