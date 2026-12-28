// The small pictures of a folder's files, kept in memory for the files that a card shows (T774): two are
// read at a time, in the order of the card. A file that changes keeps its picture until there is a new
// one, so nothing flickers. Nothing is written to the disk.

//
// Types.
//

/** What `DecodedImage` is here. */
export interface HeldPicture {
  readonly release: () => void;
}

/** A file whose picture is wanted. `version` changes with its content and with the picture's size. */
export interface PictureWanted {
  readonly id: string;
  readonly version: string;
}

export interface FolderPictures<W extends PictureWanted, P extends HeldPicture> {
  /** `shown`: the ids whose pictures stay. `wanted`: those to be read, the first of them first. */
  readonly want: (shown: ReadonlySet<string>, wanted: readonly W[]) => void;
  readonly of: (id: string) => P | undefined;
  readonly end: () => void;
}

//
// Constants.
//

const AT_ONCE = 2;

//
// Functions.
//

/** `read` gives undefined for a file that has no picture. `onChange` is told when `of` answers otherwise. */
export function folderPictures<W extends PictureWanted, P extends HeldPicture>(
  read: (wanted: W, signal: AbortSignal) => Promise<P | undefined>, onChange: () => void,
): FolderPictures<W, P> {
  const held = new Map<string, { readonly version: string; readonly picture: P | undefined }>();
  const running = new Map<string, { readonly version: string; readonly stop: AbortController }>();
  let queue: readonly W[] = [];

  const start = async (wanted: W) => {
    const { id, version } = wanted;
    const stop = new AbortController();
    const run = { version, stop };
    running.set(id, run);
    // What cannot be read has no picture; why, the reader has said.
    const picture = await read(wanted, stop.signal).catch(() => undefined);
    if (running.get(id) === run) {
      running.delete(id);
    }
    if (stop.signal.aborted) {
      picture?.release();
    } else {
      const before = held.get(id)?.picture;
      held.set(id, { version, picture });
      if (before || picture) {
        onChange();
      }
      // Once nothing shows it any more.
      before?.release();
    }
    advance();
  };

  const advance = () => {
    for (const wanted of queue) {
      if (running.size >= AT_ONCE) {
        return;
      }
      if (!running.has(wanted.id) && held.get(wanted.id)?.version !== wanted.version) {
        void start(wanted);
      }
    }
  };

  const want = (shown: ReadonlySet<string>, wanted: readonly W[]) => {
    const versions = new Map(wanted.map(({ id, version }) => [id, version]));
    queue = wanted;
    for (const [id, run] of running) {
      if (versions.get(id) !== run.version) {
        run.stop.abort();
        running.delete(id);
      }
    }
    const gone = [...held].filter(([id]) => !shown.has(id));
    gone.forEach(([id]) => held.delete(id));
    const pictures = gone.flatMap(([, { picture }]) => picture ?? []);
    if (pictures.length > 0) {
      onChange();
      pictures.forEach(picture => picture.release());
    }
    advance();
  };

  return { want, of: id => held.get(id)?.picture, end: () => want(new Set(), []) };
}
