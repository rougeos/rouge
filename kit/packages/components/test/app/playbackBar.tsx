// The playback bar under a person's hand (test/playback_bar.py): two bars over stand-in players.
//   bar     400 pt, with times, reached by the keyboard, on the window: a video of 96 s, paused at 34
//           (the owner's case, T504). Its player has a number of seconds, which it moves itself
//           while playing.
//   menu    the same on a dark ground, never reached by the keyboard, its position a point in time
//           that the bar advances.
// Buttons: play (play or pause), mute (the player stops answering), unknown (the length), fixed (it
// can no longer go to a place), and other-soon and fixed-soon, which change the item, or take the
// seek away, a moment later, while the line is held. What was asked, and the holds, are written out.
import { Profiler, useEffect, useRef, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, PlaybackBar, Row } from "../../src/index.ts";

//
// Constants.
//

const LENGTH = 96;
/** How long after its button a "soon" change comes. */
const SOON_MS = 1500;

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly v: string | number | boolean;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-4
  p-4
  bg-white
  w-full
  h-full
`;

const Dark = tiwi.view`
  bg-black
  py-4
`;

const Said = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, v } = props;
  return <Said testID={id} aria-label={`${id}=${v}`}>{`${id}=${v}`}</Said>;
};

const App: FC = () => {
  const [seconds, setSeconds] = useState(34);
  const [isPlaying, setPlaying] = useState(false);
  const [isAnswering, setAnswering] = useState(true);
  const [length, setLength] = useState<number | undefined>(LENGTH);
  const [canSeek, setCanSeek] = useState(true);
  const [item, setItem] = useState(1);
  const [asked, setAsked] = useState<readonly string[]>([]);
  const [holds, setHolds] = useState("");
  const [menu, setMenu] = useState(() => ({ seconds: 10, at: performance.now(), rate: 0 }));

  useEffect(() => {
    if (!isPlaying) {
      return undefined;
    }
    const tick = setInterval(() => setSeconds(s => Math.min(LENGTH, s + 0.25)), 250);
    return () => clearInterval(tick);
  }, [isPlaying]);

  const ask = (to: number) => {
    setAsked(all => [...all, String(Math.round(to * 1000) / 1000)]);
    if (isAnswering) {
      setSeconds(to);
    }
  };

  return (
    <Page>
      <view style={{ w: 400 }}>
        <PlaybackBar label="Position" itemKey={item} position={seconds} length={length} canSeek={canSeek} times="left" testID="bar"
          onSeek={ask} onHoldChange={h => setHolds(all => all + (h ? "h" : "r"))} />
      </view>
      <Dark style={{ w: 400 }}>
        <PlaybackBar label="Song position" itemKey={1} position={menu} length={LENGTH} canSeek isOnDarkGround isFocusable={false} times="left" testID="menu"
          onSeek={to => setMenu(m => ({ seconds: to, at: performance.now(), rate: m.rate }))} />
      </Dark>
      <Row className="gap-2">
        <Button testID="play" onPress={() => setPlaying(p => !p)}>Play</Button>
        <Button testID="mute" onPress={() => setAnswering(a => !a)}>Mute</Button>
        <Button testID="unknown" onPress={() => setLength(l => (l === undefined ? LENGTH : undefined))}>Unknown</Button>
        <Button testID="fixed" onPress={() => setCanSeek(c => !c)}>Fixed</Button>
      </Row>
      <Row className="gap-2">
        <Button testID="other-soon" onPress={() => void setTimeout(() => setItem(i => i + 1), SOON_MS)}>Other Soon</Button>
        <Button testID="fixed-soon" onPress={() => void setTimeout(() => setCanSeek(false), SOON_MS)}>Fixed Soon</Button>
        <Button testID="run-menu" onPress={() => setMenu(m => ({ seconds: m.seconds, at: performance.now(), rate: m.rate ? 0 : 1 }))}>Run Menu</Button>
        <Button testID="reset" onPress={() => { setSeconds(34); setPlaying(false); setAnswering(true); setLength(LENGTH); setCanSeek(true); setAsked([]); setHolds(""); }}>Reset</Button>
      </Row>
      <Out id="out-asked" v={asked.join(",")} />
      <Out id="out-position" v={Math.floor(seconds)} />
      <Out id="out-playing" v={isPlaying} />
      <Out id="out-holds" v={holds} />
    </Page>
  );
};

/** One bar, 300 pt, whose position is a point in time, for how its fill moves and what that costs:
 *  GLIDE_LENGTH seconds, GLIDE_RATE. Its player reports when a button says so, and `tell` writes
 *  how often the bar was rendered. */
const Glide: FC = () => {
  const length = Number(process.env.GLIDE_LENGTH);
  const [position, setPosition] = useState(() => ({ seconds: Number(process.env.GLIDE_START ?? length / 4), at: performance.now(), rate: Number(process.env.GLIDE_RATE) }));
  const [renders, setRenders] = useState(0);
  const count = useRef(0);
  const report = (off: number, rate = position.rate) =>
    setPosition({ seconds: position.seconds + ((performance.now() - position.at) / 1000) * position.rate + off, at: performance.now(), rate });

  return (
    <Page>
      <view style={{ w: 300 }}>
        <Profiler id="bar" onRender={() => { count.current += 1; }}>
          <PlaybackBar label="Position" itemKey={1} position={position} length={length} canSeek times="total" testID="bar" onSeek={() => {}} />
        </Profiler>
      </view>
      <Row className="gap-2">
        <Button testID="agree" onPress={() => report(0)}>Agree</Button>
        <Button testID="off" onPress={() => report(-0.8)}>Off</Button>
        <Button testID="jump" onPress={() => report(-length / 4)}>Jump</Button>
        <Button testID="pause" onPress={() => report(0, 0)}>Pause</Button>
        <Button testID="resume" onPress={() => report(0, 1)}>Resume</Button>
        <Button testID="tell" onPress={() => setRenders(count.current)}>Tell</Button>
      </Row>
      <Out id="out-renders" v={renders} />
    </Page>
  );
};

render(process.env.GLIDE_LENGTH ? <Glide /> : <App />);
