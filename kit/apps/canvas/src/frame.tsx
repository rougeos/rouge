// The stage's frame: one entry, in a frame of the chosen size, on the chosen background, at the
// chosen scale, with its fake data (entryHost.tsx).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Backdrop } from "./backdrop.tsx";
import { Checker } from "./checker.tsx";
import type { Item } from "./entries.ts";
import { EntryHost } from "./entryHost.tsx";
import { frameBackground, frameSize } from "./frame-size.ts";
import type { Settings } from "./state.ts";

//
// Constants.
//

/** Size used to draw patterned backgrounds when the frame fills the stage. */
const FREE_PATTERN: [number, number] = [2000, 1400];

//
// Props.
//

interface FrameProps {
  readonly item: Item;
  readonly settings: Settings;
  readonly version: number;
  readonly testID?: string;
  /** A size for a free entry (the stage's, when it is zoomed). */
  readonly size?: readonly [number, number] | null;
  readonly onError?: (e: Error | null) => void;
  readonly onReady?: (isReady: boolean) => void;
}

//
// Style.
//

const EntryBox = tiwi.view`
  flex
  flex-col
  grow

  ${{
    centred: `
      items-center
      justify-center
    `,
  }}
`;

const Fitted = tiwi.view`
  flex
  flex-col
  self-center
  shrink-0
`;

const Sheet = tiwi.view`
  flex
  flex-col

  ${{
    surface: {
      window: "bg-surface-1",
      sunken: "bg-surface-3",
    },
  }}
`;

const FullSheet = tiwi(Sheet)`
  grow
  w-full
  h-full
`;

//
// Component.
//

export const Frame: FC<FrameProps> = props => {
  const { item, settings, version, testID = "canvas-frame", size: sizeOverride, onError, onReady } = props;
  const size = frameSize(item, settings) ?? sizeOverride ?? null;
  const bg = frameBackground(item, settings);
  const surface = bg === "sunken" ? "sunken" : "window";
  // A free entry keeps its free layout when the zoomed stage gives it a size.
  const free = !frameSize(item, settings);
  const big = !free && !!size && size[0] >= 800;
  const pad = item.entry.padding ?? (big ? 0 : 24);
  const center = item.entry.center ?? (free || item.entry.size === "popup" || settings.size === "popup");
  const [pw, ph] = size ?? FREE_PATTERN;
  const fit = (settings.size === "preferred" ? item.entry.size : settings.size) === "content";
  const body = (
    <>
      {bg === "checker" ? <Checker w={pw} h={ph} /> : null}
      {bg === "image" ? <Backdrop w={pw} h={ph} /> : null}
      <EntryBox testID="canvas-entry" $centred={center} style={{ pt: pad, pr: pad, pb: pad, pl: pad, min_h: 0 }}>
        <EntryHost key={item.id} item={item} version={version} onError={onError} onReady={onReady} />
      </EntryBox>
    </>
  );
  if (fit) {
    // `content`: the frame takes the entry's size (plus the padding), so nothing is clipped.
    const s = settings.scale;
    return (
      <Fitted testID={testID} style={s === 1 ? undefined : { scale: s }}>
        <Sheet $surface={surface} style={{ pt: pad, pr: pad, pb: pad, pl: pad }}>
          <EntryHost key={item.id} item={item} version={version} onError={onError} onReady={onReady} />
        </Sheet>
      </Fitted>
    );
  }
  if (!size) {
    return (
      <FullSheet testID={testID} $surface={surface} style={{ clip: true }}>
        {body}
      </FullSheet>
    );
  }
  const [w, h] = size;
  const s = settings.scale;
  const frame = (
    <Sheet testID={s === 1 ? testID : undefined} $surface={surface} style={{ w, h, clip: true }}>
      {body}
    </Sheet>
  );
  if (s === 1) return frame;
  // Scaled: the frame is drawn at its size and magnified about its centre, inside a box of the
  // magnified size, so the stage scrolls over the whole of it.
  return (
    <view testID={testID} style={{ w: w * s, h: h * s }}>
      <view style={{ abs: [(w * s - w) / 2, (h * s - h) / 2], w, h, scale: s }}>{frame}</view>
    </view>
  );
};
