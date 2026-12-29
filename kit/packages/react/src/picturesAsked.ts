// The off-screen pictures a program has asked for (picture.ts), for who has to know that they are all there:
// the canvas's snapshots (T2523). Apart from the package's main entry, since no app needs it.

export interface PicturesAsked {
  /** How many were asked for since the program started. */
  readonly total: number;
  /** How many of them are not with who asked. */
  readonly due: number;
  /** How many could not be drawn since the program started, and what the last of them said. */
  readonly failures: number;
  readonly failure: string;
}

let asked: PicturesAsked = { total: 0, due: 0, failures: 0, failure: "" };
const followers = new Set<() => void>();

function change(to: Partial<PicturesAsked>): void {
  asked = { ...asked, ...to };
  for (const follower of [...followers]) follower();
}

export function picturesAsked(): PicturesAsked {
  return asked;
}

/** Calls `then` at each change, until the function it gives back is called. */
export function followPictures(then: () => void): () => void {
  followers.add(then);
  return () => void followers.delete(then);
}

/** For `renderPicture`: counts `picture` until who asked for it has it. */
export async function countPicture<T>(picture: Promise<T>): Promise<T> {
  change({ total: asked.total + 1, due: asked.due + 1 });
  let why: string | undefined;
  try {
    return await picture;
  } catch (e) {
    why = String((e as Error)?.message ?? e);
    throw e;
  } finally {
    const given = () => change({ due: asked.due - 1, ...(why === undefined ? {} : { failures: asked.failures + 1, failure: why }) });
    // Who asked for it goes first: what they set with it, or their next picture. All that is done before
    // the next turn of the loop.
    if (followers.size) setTimeout(given);
    else given();
  }
}
