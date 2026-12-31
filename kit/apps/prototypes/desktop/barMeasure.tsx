// The words of the menu bar drawn once out of sight, for their widths (T606): the bar's layout is
// worked out from them before anything it shows moves (barLayout.ts).
import { useEffect, useRef, type FC } from "react";
import { native, notifyOnNextCommit, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Text } from "@rouge-kit/components";
import { NowPlayingLevel } from "./nowPlayingLevel.tsx";
import type { NowPlayingTrack } from "./nowPlaying.ts";
import type { BarWidths } from "./barLayout.ts";

//
// Constants.
//

/** A box of a known width: a zoomed canvas draws it, and the words, at another. */
const RULER = 100;

/** How often the widths are read again until all are drawn. */
const READ_MS = 30;
const READ_TRIES = 40;

//
// Props.
//

interface BarMeasureProps {
  readonly name: string;
  readonly titles: readonly string[];
  readonly clock: string;
  readonly track: NowPlayingTrack;
  readonly onMeasure: (widths: BarWidths) => void;
}

//
// Style.
//

// Never seen, never pressed and never read out; `top` in style puts it under the screen.
const Layout = tiwi.view`
  absolute
  start-0
  flex
  flex-row
  items-center
  opacity-0
`;

const Ruler = tiwi.view`
  h-px
  shrink-0
`;

const Box = tiwi.view`
  flex
  flex-row
  shrink-0
  px-2
`;

const Bare = tiwi.view`
  flex
  flex-row
  shrink-0
`;

const SongTitle = tiwi.text`
  text-[13px]
  leading-4
  font-medium
`;

const SongArtist = tiwi.text`
  text-[13px]
  leading-4
`;

//
// Component.
//

export const BarMeasure: FC<BarMeasureProps> = props => {
  const { name, titles, clock, track, onMeasure } = props;
  const drawn = useRef(new Map<string, HostNode>());
  const keep = (key: string) => (node: HostNode | null) => {
    if (node) {
      drawn.current.set(key, node);
    } else {
      drawn.current.delete(key);
    }
  };

  const words = [name, clock, track.title, track.artist, ...titles].join("\n");
  useEffect(() => {
    let tries = 0;
    let isGone = false;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const read = () => {
      tries += 1;
      const width = (key: string) => {
        const node = drawn.current.get(key);
        return (node && native.rect(node)?.[2]) || 0;
      };
      const scale = RULER / width("ruler");
      const keys = ["name", "clock", "title", "artist", "level", ...titles.map((_, i) => `menu-${i}`)];
      const widths = new Map(keys.map(key => [key, width(key) * scale]));
      if ([...widths.values()].every(w => w > 0 && Number.isFinite(w))) {
        onMeasure({
          name: widths.get("name")!,
          titles: titles.map((_, i) => widths.get(`menu-${i}`)!),
          clock: widths.get("clock")!,
          song: { title: widths.get("title")!, artist: widths.get("artist")!, level: widths.get("level")! },
        });
      } else if (tries < READ_TRIES) {
        timer = setTimeout(read, READ_MS);
      }
    };
    void notifyOnNextCommit().then(() => {
      if (!isGone) {
        read();
      }
    });
    return () => {
      isGone = true;
      clearTimeout(timer);
    };
  }, [words]);

  return (
    <Layout key={words} role="none" aria-hidden style={{ top: 2000 }}>
      <Ruler ref={keep("ruler")} measure role="none" style={{ w: RULER }} />
      <Box ref={keep("name")} measure role="none"><Text $weight="semibold">{name}</Text></Box>
      {titles.map((title, i) => <Box key={title} ref={keep(`menu-${i}`)} measure role="none"><Text>{title}</Text></Box>)}
      <Bare ref={keep("clock")} measure role="none"><Text>{clock}</Text></Bare>
      <Bare ref={keep("title")} measure role="none"><SongTitle>{track.title}</SongTitle></Bare>
      <Bare ref={keep("artist")} measure role="none"><SongArtist>{track.artist}</SongArtist></Bare>
      <Bare ref={keep("level")} measure role="none">
        <NowPlayingLevel track={track} isPlaying={false} isAnimated={false} bands={3} height={12} rate={0} />
      </Bare>
    </Layout>
  );
};
