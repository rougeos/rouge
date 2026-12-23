// The now-playing panel's lower row where the position cannot be drawn (T555, step 3): the track's
// length or position is not known (a stream, a player that does not answer for it). It holds the
// player's own name ("Music"), centered, in the times' smaller, quieter text. A look the owner has
// not seen: judged in the design round.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "@rouge-kit/components";
import { NOW_PLAYING_PANEL } from "./nowPlaying.ts";

//
// Props.
//

interface NowPlayingSourceProps {
  /** The player's name; none, an empty row. */
  readonly source: string | undefined;
}

//
// Style.
//

const Source = tiwi(Row)`
  items-center
  justify-center
  h-3
  px-4
`;

// As wide as the name, up to the row's; a longer one fades out at its end.
const Fade = tiwi.scroll`
  shrink
  min-w-0
  scroll-fade-[100%]
  scroll-fade-e-4
  scroll-fade-min-0
  scroll-fade-reveal-e-[1px]
`;

const Name = tiwi.text`
  shrink-0
  text-[11px]
  leading-[12px]
  text-white/50
`;

//
// Component.
//

export const NowPlayingSource: FC<NowPlayingSourceProps> = props => {
  const { source } = props;

  return (
    <Source role="none" style={{ w: NOW_PLAYING_PANEL.w }}>
      {source === undefined ? null : (
        <Fade horizontal role="none">
          <Name>{source}</Name>
        </Fade>
      )}
    </Source>
  );
};
