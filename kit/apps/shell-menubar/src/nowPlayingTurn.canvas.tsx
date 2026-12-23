// The turn from one song's picture to the next (T677), to be settled with the owner: how long the
// last picture stays while the next one has not come. The bar's own item and panel, over a made-up
// player whose pictures come as late as the controls say. Everything here is invented: no real
// song, artist or artwork.
import { useEffect, useState } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Button, SegmentedControl } from "@rouge-kit/components";
import { fake, Fakes, type ImageSource } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { BarCenter } from "./barCenter.tsx";
import { NowPlayingArtwork, NowPlayingHold } from "./nowPlayingArtwork.tsx";
import { NowPlayingPanel } from "./nowPlayingPanel.tsx";
import { NowPlayingSource } from "./nowPlayingSource.tsx";
import { useBarCenter } from "./useBarCenter.ts";
import { useNowPlaying } from "./useNowPlaying.ts";
import { NOW_PLAYING_COVERS, type NowPlaying } from "./nowPlaying.ts";

//
// Types.
//

type Arrival = "atOnce" | "usual" | "slow" | "late" | "none";
type Hold = "0" | "150" | "300" | "500";

interface Song {
  readonly title: string;
  readonly artist: string;
  readonly picture: ImageSource;
}

//
// Constants.
//

/** A picture drawn from shapes, as the bytes of an SVG file. */
const drawing = (shapes: string): ImageSource => ({
  bytes: new TextEncoder().encode(`<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 128 128">${shapes}</svg>`),
});

const SONGS: readonly Song[] = [
  {
    title: "Lanterns on the Water",
    artist: "Evening Tide",
    picture: drawing(`<rect width="128" height="128" fill="#14213d"/><circle cx="64" cy="52" r="26" fill="#fca311"/><rect y="78" width="128" height="50" fill="#0b132b"/><rect x="44" y="84" width="40" height="5" fill="#fca311"/><rect x="50" y="95" width="28" height="4" fill="#c77f0a"/><rect x="56" y="105" width="16" height="3" fill="#8a5a0c"/>`),
  },
  {
    title: "Paper Kites",
    artist: "Mara Lindqvist",
    picture: drawing(`<rect width="128" height="128" fill="#f1e9da"/><path d="M64 18 L96 58 L64 104 L32 58 Z" fill="#d64545"/><path d="M64 18 L64 104 L32 58 Z" fill="#a83232"/><path d="M64 104 Q78 112 70 124" stroke="#333" stroke-width="3" fill="none"/>`),
  },
  {
    title: "Third Floor Garden",
    artist: "The Quiet Orchestra",
    picture: drawing(`<rect width="128" height="128" fill="#2f5d50"/><circle cx="38" cy="44" r="22" fill="#e9c46a"/><circle cx="84" cy="36" r="16" fill="#e76f51"/><circle cx="92" cy="82" r="26" fill="#f4a261"/><circle cx="46" cy="92" r="18" fill="#fefae0"/>`),
  },
];

const ARRIVALS: readonly { readonly value: Arrival; readonly label: string; readonly ms: number | undefined }[] = [
  { value: "atOnce", label: "At once (kept)", ms: 0 },
  { value: "usual", label: "0.1 s (usual)", ms: 100 },
  { value: "slow", label: "0.6 s", ms: 600 },
  { value: "late", label: "2 s (a browser)", ms: 2000 },
  { value: "none", label: "Never", ms: undefined },
];

const HOLDS: readonly { readonly value: Hold; readonly label: string }[] = [
  { value: "0", label: "None" },
  { value: "150", label: "0.15 s" },
  { value: "300", label: "0.3 s (proposed)" },
  { value: "500", label: "0.5 s" },
];

const SIZES = [40, 16] as const;

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-4
`;

// A strip of the screen's top: the bar's black, and room for the item's panel under it.
const Strip = tiwi.view`
  relative
  w-[760px]
  h-[130px]
  overflow-hidden
  bg-black
`;

const Cells = tiwi.view`
  flex
  flex-row
  items-center
  gap-6
  w-[760px]
  p-4
  bg-black
`;

const PanelBox = tiwi.view`
  flex
  items-center
  justify-center
  w-[320px]
  h-[90px]
  overflow-hidden
  bg-[#17171a]
  rounded-[22px]
  corner-continuous
  corner-smoothing-bar-pill
`;

const Controls = tiwi.view`
  flex
  flex-row
  items-center
  gap-3
`;

const Label = tiwi.text`
  w-[150px]
  text-xs
  text-secondary
`;

const Note = tiwi.text`
  w-[760px]
  text-xs
  text-tertiary
  whitespace-normal
`;

//
// Entries.
//

export const Turn = entry("Now playing: from one song's picture to the next (try)", () => {
  const k = useKnobs({
    arrival: knob<Arrival>("usual", ARRIVALS.map((a) => a.value)),
    hold: knob<Hold>("300", HOLDS.map((h) => h.value)),
  });
  const [song, setSong] = useState(0);
  // The song whose picture has come.
  const [come, setCome] = useState<number | undefined>(0);
  const ms = ARRIVALS.find((a) => a.value === k.arrival)?.ms;
  useEffect(() => {
    if (come === song || ms === undefined) {
      return;
    }
    const timer = setTimeout(() => setCome(song), ms);
    return () => clearTimeout(timer);
  }, [song, come, ms]);

  const step = (by: number) => {
    const next = song + by;
    setSong(next);
    if (ms === 0) {
      setCome(next);
    }
  };
  const at = SONGS[((song % SONGS.length) + SONGS.length) % SONGS.length] as Song;
  const nowPlaying: NowPlaying = {
    song,
    title: at.title,
    artist: at.artist,
    source: "Harbor Radio",
    isPlaying: true,
    canPlay: true,
    canPause: true,
    canGoNext: true,
    canGoPrevious: true,
    length: undefined,
    position: undefined,
    picture: come === song ? at.picture : undefined,
  };
  const presses = { onPrevious: () => step(-1), onPlayPause: () => {}, onNext: () => step(1) };

  return (
    <Page>
      <NowPlayingHold.Provider value={Number(k.hold)}>
        <Strip>
          <Fakes
            fakes={[
              fake(useBarCenter, () => ({ change: undefined, isOverlayShown: false, isPanelBlocked: false, panelChange: undefined })),
              fake(useNowPlaying, () => ({ nowPlaying, ...presses })),
            ]}
          >
            <BarCenter />
          </Fakes>
        </Strip>
        <Cells>
          <PanelBox>
            <NowPlayingPanel nowPlaying={nowPlaying} footer={<NowPlayingSource source={nowPlaying.source} />} testID="turn-panel" {...presses} />
          </PanelBox>
        </Cells>
      </NowPlayingHold.Provider>
      <Controls>
        <Label>Song</Label>
        <Button size="small" testID="turn-previous" onPress={() => step(-1)}>Previous</Button>
        <Button size="small" testID="turn-next" onPress={() => step(1)}>Next</Button>
      </Controls>
      <Controls>
        <Label>Its picture comes after</Label>
        <SegmentedControl label="Its picture comes after" options={[...ARRIVALS]} value={k.arrival} size="small" testID="turn-arrival" onChange={(v) => setKnobs({ arrival: v })} />
      </Controls>
      <Controls>
        <Label>The last one stays for</Label>
        <SegmentedControl label="The last one stays for" options={[...HOLDS]} value={k.hold} size="small" testID="turn-hold" onChange={(v) => setKnobs({ hold: v })} />
      </Controls>
      <Note>
        A song&apos;s picture comes a moment after the song. The last picture stays until then, for the time chosen here at most, and the next one turns in once. If it has not come by then, the song&apos;s own colors turn in, and the picture fades in over them when it comes. With no time at all, every song shows its colors first and its picture after.
      </Note>
    </Page>
  );
}, { group: "Desktop/Menu bar", size: [760 + 48, 480], padding: 24, background: "sunken" });

export const Pictures = entry("Now playing: pictures and colors, at rest", () => (
  <Page>
    <Cells>
      {SIZES.flatMap((size) => [
        ...SONGS.map((s, i) => <NowPlayingArtwork key={`${s.title}-${size}`} song={i} cover="ember" picture={s.picture} size={size} />),
        <NowPlayingArtwork key={`colors-${size}`} song={9} cover={NOW_PLAYING_COVERS[1]} picture={undefined} size={size} />,
      ])}
    </Cells>
  </Page>
), { group: "Desktop/Menu bar", size: [760 + 48, 72 + 48], padding: 24, background: "sunken" });
