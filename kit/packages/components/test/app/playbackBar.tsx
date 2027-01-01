// The playback bar under a person's hand (test/playback_bar.py): two bars over stand-in players.
//   bar     400 pt, with times, reached by the keyboard, on the window: a video of 96 s, paused at 34
//           (the owner's case, T504). Its player has a number of seconds, which it moves itself
//           while playing.
//   menu    the same on a dark ground, never reached by the keyboard, its position a point in time
//           that the bar advances.
// Buttons: play (play or pause), mute (the player stops answering), unknown (the length), fixed (it
// can no longer go to a place), and other-soon and fixed-soon, which change the item, or take the
// seek away, a moment later, while the line is held. What was asked, and the holds, are written out.
import { useEffect, useRef, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, PlaybackBar, Row } from "../../src/index.ts";

//
// Constants.
//

const LENGTH = 96;
/** A film of two hours at 1:05:32, in the narrow bars. */
const FILM = { at: 3932, length: 7260 } as const;
/** Widths with both times, with the time played alone (two), and with the line alone. */
const NARROW: readonly number[] = [260, 210, 180, 140];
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

const Tight = tiwi(Column)`
  gap-6
  px-4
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
 *  GLIDE_LENGTH seconds, GLIDE_RATE. Its player reports when a button says so. */
const Glide: FC = () => {
  const length = Number(process.env.GLIDE_LENGTH);
  const [position, setPosition] = useState(() => ({ seconds: Number(process.env.GLIDE_START ?? length / 4), at: performance.now(), rate: Number(process.env.GLIDE_RATE) }));
  const report = (off: number, rate = position.rate) =>
    setPosition({ seconds: position.seconds + ((performance.now() - position.at) / 1000) * position.rate + off, at: performance.now(), rate });

  return (
    <Page>
      <view style={{ w: 300 }}>
        <PlaybackBar label="Position" itemKey={1} position={position} length={length} canSeek times="total" testID="bar" onSeek={() => {}} />
      </view>
      <Row className="gap-2">
        <Button testID="agree" onPress={() => report(0)}>Agree</Button>
        <Button testID="off" onPress={() => report(-0.8)}>Off</Button>
        <Button testID="jump" onPress={() => report(-length / 4)}>Jump</Button>
        <Button testID="pause" onPress={() => report(0, 0)}>Pause</Button>
        <Button testID="resume" onPress={() => report(0, 1)}>Resume</Button>
      </Row>
    </Page>
  );
};

/** Bars in too little room, drawn when `show` is pressed, so that their first frame is recorded;
 *  and a paused point in time, whose fill goes to a whole pixel once the line is measured. */
const Narrow: FC = () => {
  const [isShown, setShown] = useState(false);
  const [asked, setAsked] = useState("");
  const [paused] = useState(() => ({ seconds: 34.3, at: performance.now(), rate: 0 }));

  return (
    <Page>
      <Button testID="show" onPress={() => setShown(true)}>Show</Button>
      {isShown ? (
        <Tight>
          {NARROW.map(w => (
            <view key={w} style={{ w }}>
              <PlaybackBar label="Position" itemKey={1} position={FILM.at} length={FILM.length} canSeek times="total" testID={`n${w}`}
                onSeek={to => setAsked(`${w}:${Math.round(to)}`)} />
            </view>
          ))}
          <view style={{ w: 301 }}>
            <PlaybackBar label="Position" itemKey={1} position={paused} length={LENGTH} canSeek times="left" testID="paused" onSeek={() => {}} />
          </view>
        </Tight>
      ) : undefined}
      <Out id="out-asked" v={asked} />
    </Page>
  );
};

render(process.env.GLIDE_LENGTH ? <Glide /> : process.env.NARROW ? <Narrow /> : <App />);
