// An app that asks when its changes are on the screen (test/presented.py; T1377). Its window, or a strip
// along the screen's top edge where PRESENTED_STRIP is set, is one flat color, another with each change, so a
// picture of the desktop says which change it shows. It can also put a new picture of ready pixels over the
// color (T1506).
import { rmSync } from "node:fs";
import { createServer } from "node:net";
import { useEffect, useState, type FC } from "react";
import { decodedImage, Image, notifyOnNextCommit, render, ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

const SOCK = process.env.PRESENTED_SOCK ?? "";
const IS_STRIP = !!process.env.PRESENTED_STRIP;

/** One after the other, by the number of the change: presented.py has the same list. */
const COLORS = ["red", "green", "blue", "yellow"] as const;

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  ${{
    color: {
      red: "bg-[#c02020]",
      green: "bg-[#20a020]",
      blue: "bg-[#2040c0]",
      yellow: "bg-[#d0b020]",
    },
  }}
`;

/** A height of its own: a shell surface gives what is in it a least one only. */
const Strip = tiwi.view`
  w-full
  h-[60px]
`;

const Picture = tiwi(Image)`
  absolute
  inset-0
`;

//
// Component.
//

/** Two pictures of one color each, which presented.py has too: a new one is never the same as the last. */
const PICTURES = [[0xc0, 0x20, 0xc0], [0x20, 0xc0, 0xc0]].map(color => {
  const made = decodedImage({ width: 4, height: 4, rgba: new Uint8Array(64).map((_, i) => color[i % 4] ?? 0xff) });
  if (made.kind !== "decoded") throw new Error(`the picture is ${made.kind}`);
  return made.image;
});

const app: { change: () => void; picture: () => void } = { change: () => {}, picture: () => {} };
let changes = 0;

const App: FC = () => {
  const [change, setChange] = useState(0);
  const [pictures, setPictures] = useState(0);
  useEffect(() => {
    app.change = () => setChange((changes += 1));
    app.picture = () => setPictures(n => n + 1);
  }, []);
  // By its key each is another element, which the renderer has not laid out before.
  const page = (
    <Page $color={COLORS[change % COLORS.length]}>
      {pictures > 0 ? <Picture key={pictures} source={{ pixels: PICTURES[pictures % PICTURES.length]! }} fit="fill" isDecorative /> : null}
    </Page>
  );
  if (!IS_STRIP) return page;
  return (
    <ShellSurface name="presented" level="aboveWindows" edge="top" thickness={60}>
      <Strip>{page}</Strip>
    </ShellSurface>
  );
};

/** A change, and when it was on the screen. */
function asked(): Promise<number> {
  const shown = notifyOnNextCommit();
  app.change();
  return shown.then(({ ms }) => ms);
}

/** So many changes, each made as the word comes that the one before is on the screen. */
async function chain(times: number) {
  const at: number[] = [];
  for (let i = 0; i < times; i++) at.push(await asked());
  return { words: at.length, between: at.slice(1).map((ms, i) => Math.round((ms - at[i]!) * 10) / 10), changes };
}

/** A change that is asked about, and another one `after` ms later that nobody asks about. */
async function meanwhile(after: number) {
  const word = asked();
  await new Promise(done => setTimeout(done, after));
  app.change();
  await word;
  return { changes };
}

rmSync(SOCK, { force: true });
createServer(c => {
  c.once("data", d => {
    const { cmd, times, after } = JSON.parse(String(d));
    if (cmd === "picture") {
      app.picture();
      c.end("{}\n");
      return;
    }
    void (cmd === "chain" ? chain(times) : meanwhile(after)).then(said => c.end(`${JSON.stringify(said)}\n`));
  });
}).listen(SOCK);

render(<App />);
