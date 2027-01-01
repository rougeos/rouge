// Snapshot mode (kit-canvas snapshot): the stage alone, one entry at a time, at the entry's
// preferred size and background. The snapshot command drives it through the inspect interface
// only: it reads `snap-info`, takes a picture of `canvas-frame` in light and dark, and presses
// `snap-next`. An entry may draw pictures of its own (`renderPicture`): `snap-info` says whether any are due.
// `kit-canvas film` drives it the same way, and holds the entry back until it presses `snap-start`, so that
// what an entry does as it appears can be filmed from its first frame.
import { followPictures, picturesAsked } from "@rouge-kit/react/pictures-asked";
import { useCallback, useEffect, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { matchesOnly } from "@rouge-kit/canvas/node/discover";
import type { EntryFile } from "./entries.ts";
import { Frame } from "./frame.tsx";
import { frameSize } from "./frame-size.ts";
import { DEFAULTS } from "./state.ts";
import { useEntries } from "./use-entries.ts";

//
// Constants.
//

/** Free-size entries are pictured at this size. */
const FREE: [number, number] = [800, 600];

//
// Props.
//

interface SnapshotCanvasProps {
  readonly files: EntryFile[];
  readonly only?: string;
  /** Only the first matching entry of each file (`--one-per-file`): every file still loads. */
  readonly isOnePerFile: boolean;
  /** Nothing is shown until `snap-start` is pressed. */
  readonly isHeld: boolean;
  /** The size every entry is shown at, instead of its own (`film --size`). */
  readonly size: [number, number] | undefined;
}

//
// Style.
//

const Shell = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  bg-surface-1
`;

const Marks = tiwi.view`
  flex
  flex-row
`;

const Stage = tiwi.view`
  flex
  flex-row
  items-start
`;

//
// Component.
//

export const SnapshotCanvas: FC<SnapshotCanvasProps> = props => {
  const { files, only, isOnePerFile, isHeld, size: asked } = props;
  const { loaded, version } = useEntries(files);
  const matching = loaded.items.filter((i) => matchesOnly(only, i));
  const items = isOnePerFile ? matching.filter((i, n) => matching.findIndex((j) => j.rel === i.rel) === n) : matching;
  const [at, setAt] = useState(0);
  const [errors, setErrors] = useState<Record<string, string>>({});
  const [ready, setReady] = useState<Record<string, boolean>>({});
  // Whether pictures are due, how many had been asked for when that last changed, and what the last one that
  // failed said. Not each picture's coming: an entry that asks without end would change the page without end,
  // and a page that changes takes no press. (A state, and not a store of React's: what an entry sets with its
  // last picture is shown with the change that says none is due, or before it.)
  const [pictures, setPictures] = useState({ isDue: false, asked: 0, failures: 0, failure: "" });
  useEffect(() => followPictures(() => {
    const { due, total, failures, failure } = picturesAsked();
    const isDue = due > 0;
    setPictures((was) => (was.isDue === isDue && was.failures === failures ? was : { isDue, asked: was.isDue === isDue ? was.asked : total, failures, failure }));
  }), []);
  const onNext = useCallback(() => {
    setAt((a) => a + 1);
    setPictures((was) => ({ ...was, failure: "" }));
  }, []);
  const [isStarted, setIsStarted] = useState(!isHeld);
  const onStart = useCallback(() => setIsStarted(true), []);
  const item = items[at];
  const onError = useCallback((e: Error | null) => {
    if (item) setErrors((x) => ({ ...x, [item.id]: e ? `${e.message}\n${(e.stack ?? "").split("\n").slice(1, 6).join("\n")}` : "" }));
  }, [item?.id]);
  const onReady = useCallback((r: boolean) => { if (item) setReady((x) => ({ ...x, [item.id]: r })); }, [item?.id]);
  const loadedYet = version > 0;
  const size = asked ?? (item ? frameSize(item, DEFAULTS) ?? FREE : FREE);
  const info = {
    loaded: loadedYet,
    done: loadedYet && at >= items.length,
    index: at,
    total: items.length,
    fileErrors: loaded.errors.map((e) => ({ file: e.rel, message: e.message })),
    ...(item ? { id: item.id, title: item.title, group: item.group, file: item.rel, size, ready: !!ready[item.id], picturesAsked: pictures.asked, picturesDue: pictures.isDue, error: errors[item.id] || (pictures.failure ? `a picture of its own was not drawn: ${pictures.failure}` : null) } : {}),
  };
  // A `content` entry is pictured at its own size: the frame is not given one.
  const content = !asked && item?.entry.size === "content";
  const settings = { ...DEFAULTS, size: content || frameSize(item ?? ({ entry: {} } as any), DEFAULTS) ? "preferred" as const : "800x600" as const };
  return (
    <Shell>
      <Marks style={{ h: 4 }}>
        <view testID="snap-info" role="status" aria-label={JSON.stringify(info)} style={{ w: 4, h: 4 }} />
        <view testID="snap-next" role="button" aria-label="Next entry" onPress={onNext} style={{ w: 4, h: 4 }} />
        <view testID="snap-start" role="button" aria-label="Show the entry" onPress={onStart} style={{ w: 4, h: 4 }} />
      </Marks>
      {item && isStarted ? (
        // An entry is a preview: its fields do not take the focus at start (T353).
        <Stage ignoresAutoFocus style={content ? undefined : { w: size[0], h: size[1] }}>
          <Frame key={item.id} item={item} settings={settings} version={version} onError={onError} onReady={onReady} />
        </Stage>
      ) : null}
    </Shell>
  );
};
