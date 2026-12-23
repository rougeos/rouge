// A window whose content is read after its first render, as a folder's entries are (test/
// first_content.py, T590; docs/proposals/first-content.md). Until the read ends it shows a
// scroller that says it is loading (`fc-loading`); then one of rows (`fc-content`). The check
// records which of the two each drawn frame holds (the scroll recorder's keys, KIT_SCROLL_RECORD,
// which names only areas that scroll: both overflow the window).
//
// FIRST_CONTENT_READ_MS: how long the read takes from the first render (default 50).
// FIRST_CONTENT_SAYS: "1" passes the read's state to the window (`isLoading`); otherwise the
// window is given none, as an app that does not ask to be held.
// FIRST_CONTENT_AGAIN_MS: that long after the rows have come, the app reads again, and says it is
// loading while it does: a window already shown stays shown.
// FIRST_CONTENT_SHOWN_AT_CONTENT: "1" hides the window (`isShown`) until the rows have come, the
// first time: with a start that has no window (an app that runs without one, `--windowless`), the
// window is opened when its content is there, as the gate would (the measurement of T590).
// FIRST_CONTENT_BLOCK_MS: the JavaScript thread is kept busy that long before the first render, as a
// start that hangs or starts cold is: the window's first commit comes that late.
// FIRST_CONTENT_PICTURE: "1" renders an off-screen picture before the window's first render, while
// its window is held, and notes how long it took (`picture`): off-screen pictures are never held.
// FIRST_CONTENT_CLOSING_MS: the app takes that long to close, as one with a write to finish does, and
// notes that it was told to (`closing`).
// FIRST_CONTENT_OUT: a JSON line for each render's state change and each launch, with `at`.
import { appendFileSync } from "node:fs";
import { useEffect, useState, type FC } from "react";
import { onClosing, onLaunch, render, renderPicture, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const READ_MS = Number(process.env.FIRST_CONTENT_READ_MS ?? 50);
const SAYS = process.env.FIRST_CONTENT_SAYS === "1";
const AGAIN_MS = Number(process.env.FIRST_CONTENT_AGAIN_MS ?? 0);
const SHOWN_AT_CONTENT = process.env.FIRST_CONTENT_SHOWN_AT_CONTENT === "1";
const OUT = process.env.FIRST_CONTENT_OUT ?? "";
const BLOCK_MS = Number(process.env.FIRST_CONTENT_BLOCK_MS ?? 0);
const CLOSING_MS = Number(process.env.FIRST_CONTENT_CLOSING_MS ?? 0);
const PICTURE = process.env.FIRST_CONTENT_PICTURE === "1";
const ROWS = Array.from({ length: 40 }, (_, i) => `Row ${i + 1}`);

const note = (line: object) => {
  if (OUT) appendFileSync(OUT, JSON.stringify({ ...line, at: Date.now() }) + "\n");
};

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  bg-surface-1
`;

const Scroller = tiwi.scroll`
  grow
  min-h-0
  w-full
`;

const Row = tiwi.text`
  h-[24px]
  px-[12px]
  text-xs
  text-primary
`;

//
// Component.
//

const App: FC = () => {
  const [isLoading, setLoading] = useState(true);
  const [hasContent, setHasContent] = useState(false);

  useEffect(() => onLaunch(launch => note({ event: "launch", launch })), []);

  useEffect(() => {
    note({ event: "render", isLoading: true });
    const read = setTimeout(() => {
      setLoading(false);
      setHasContent(true);
      note({ event: "render", isLoading: false });
    }, READ_MS);
    return () => clearTimeout(read);
  }, []);

  useEffect(() => {
    if (isLoading || !AGAIN_MS) return;
    const again = setTimeout(() => {
      setLoading(true);
      note({ event: "render", isLoading: true, again: true });
    }, AGAIN_MS);
    return () => clearTimeout(again);
  }, [isLoading]);

  const content = isLoading ? (
    <Scroller testID="fc-loading">
      {ROWS.map(row => (
        <Row key={row}>Loading</Row>
      ))}
    </Scroller>
  ) : (
    <Scroller testID="fc-content">
      {ROWS.map(row => (
        <Row key={row}>{row}</Row>
      ))}
    </Scroller>
  );

  // `isLoading` is given only when the app says it: without it, the window is shown at its first
  // commit, as before.
  return (
    <Window isLoading={SAYS ? isLoading : undefined} isShown={!SHOWN_AT_CONTENT || hasContent} onClose={() => note({ event: "closed" })}>
      <Page>{content}</Page>
    </Window>
  );
};

if (CLOSING_MS > 0) {
  onClosing(reason => {
    note({ event: "closing", reason });
    return new Promise(done => setTimeout(done, CLOSING_MS));
  });
}

if (BLOCK_MS > 0) {
  note({ event: "block", ms: BLOCK_MS });
  const until = Date.now() + BLOCK_MS;
  while (Date.now() < until) {
    // Busy, as a start that hangs is: nothing else runs on this thread meanwhile.
  }
}

if (PICTURE) {
  const started = Date.now();
  renderPicture(<Page><Row>Picture</Row></Page>, { width: 120, height: 40, scale: 1 }).then(
    (p) => note({ event: "picture", ms: Date.now() - started, width: p.width }),
    (e: unknown) => note({ event: "picture", ms: Date.now() - started, error: String(e) }),
  ).finally(() => render(<App />));
} else {
  render(<App />);
}
