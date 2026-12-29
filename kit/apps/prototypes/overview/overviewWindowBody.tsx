// What an invented window shows (T801): enough of a browser, a list, a month or a terminal to be told
// from the others when it is small. No text but the window's own title: small, it could not be read.
import type { FC } from "react";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import type { AppId } from "../dock/dock-apps.ts";
import { paintedPicture, type Scene } from "../dock/painted-pictures.ts";

//
// Types.
//

type Kind = "page" | "list" | "month" | "terminal" | "text" | "covers";

//
// Constants.
//

const KINDS: Record<AppId, Kind> = {
  files: "list", browser: "page", mail: "list", messages: "list", calendar: "month", notes: "text",
  photos: "covers", music: "covers", videos: "covers", terminal: "terminal", settings: "list", agents: "list",
};

const SCENES: readonly Scene[] = ["boat", "garden", "night", "poster"];
/** The lines' lengths, as shares of the width there is. */
const SHARES = [0.92, 0.78, 0.86, 0.42, 0.9, 0.68, 0.81, 0.36, 0.74, 0.88, 0.55, 0.8];
/** Where the calendar has something. */
const BUSY = [2, 5, 8, 9, 15, 17, 22, 23, 30];

//
// Props.
//

interface OverviewWindowBodyProps {
  readonly app: AppId;
  /** Which of the app's windows it is, so that two are not alike. */
  readonly variant: number;
  readonly width: number;
}

//
// Style.
//

const Split = tiwi(Row)`
  grow
`;

const Side = tiwi(Column)`
  w-[180px]
  shrink-0
  gap-4
  p-page
  bg-surface-3
`;

const Main = tiwi(Column)`
  grow
  gap-4
  p-page
  overflow-hidden

  ${{
    kind: {
      paper: "bg-surface-1",
      terminal: "bg-[#16181d]",
    },
  }}
`;

const Line = tiwi.view`
  h-2.5
  shrink-0
  rounded-full

  ${{
    ink: {
      soft: "bg-line-2",
      strong: "bg-line-3",
      terminal: "bg-[#7fb08a]",
      accent: "bg-accent",
    },
  }}
`;

const Covers = tiwi(Row)`
  flex-wrap
  gap-4
`;

const Picture = tiwi(Image)`
  shrink-0
  rounded-md
  corner-continuous
`;

const Month = tiwi(Row)`
  flex-wrap
`;

const Day = tiwi(Column)`
  h-24
  justify-center
  px-3
  border-hairline
  border-line-2
`;

//
// Component.
//

export const OverviewWindowBody: FC<OverviewWindowBodyProps> = props => {
  const { app, variant, width } = props;
  const kind = KINDS[app];
  const picture = paintedPicture(SCENES[variant % SCENES.length]!);
  const share = (i: number) => SHARES[(i + variant * 3) % SHARES.length]!;

  if (kind === "terminal") {
    return <Main role="none" $kind="terminal">{SHARES.map((_, i) => <Line key={i} role="none" $ink="terminal" style={{ w: (width - 40) * share(i) * 0.7 }} />)}</Main>;
  }
  if (kind === "month") {
    const day = Math.floor((width - 40) / 7);
    return (
      <Main role="none" $kind="paper">
        <Month>{Array.from({ length: 35 }, (_, i) => <Day key={i} role="none" style={{ w: day }}>{BUSY.includes(i) ? <Line role="none" $ink="accent" style={{ w: day - 24 }} /> : null}</Day>)}</Month>
      </Main>
    );
  }
  if (kind === "covers") {
    return (
      <Main role="none" $kind="paper">
        <Covers>{Array.from({ length: 12 }, (_, i) => {
          const cover = paintedPicture(SCENES[(i * 3 + variant) % SCENES.length]!);
          return cover ? <Picture key={i} source={{ pixels: cover }} isDecorative style={{ w: 150, h: 150 }} /> : null;
        })}</Covers>
      </Main>
    );
  }
  if (kind === "list") {
    return (
      <Split role="none">
        <Side role="none">{SHARES.slice(0, 7).map((_, i) => <Line key={i} role="none" $ink={i === variant % 7 ? "accent" : "soft"} style={{ w: 140 * share(i) }} />)}</Side>
        <Main role="none" $kind="paper">{SHARES.map((_, i) => <Line key={i} role="none" $ink={i % 4 === 0 ? "strong" : "soft"} style={{ w: (width - 220) * share(i) }} />)}</Main>
      </Split>
    );
  }
  return (
    <Main role="none" $kind="paper">
      <Line role="none" $ink="strong" style={{ w: width * 0.4 }} />
      {kind === "page" && picture ? <Picture source={{ pixels: picture }} isDecorative style={{ w: width - 40, h: 260 }} /> : null}
      {SHARES.map((_, i) => <Line key={i} role="none" $ink="soft" style={{ w: (width - 40) * share(i) }} />)}
    </Main>
  );
};
