// DESIGN ROUND (T2915), goes with it: the pill and the panel alone on a strip of the screen, moved by
// buttons, for frames.py to step through on a hosted runner.
import { useState, type FC } from "react";
import { fake, Fakes, Image, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { PillRoundContext, type PillRound } from "../../src/barEdge.tsx";
import { NowPlayingExpanded } from "SRC/nowPlayingExpanded.tsx";
import { NowPlayingPanel } from "SRC/nowPlayingPanel.tsx";
import { NowPlayingPosition } from "SRC/nowPlayingPosition.tsx";
import { OverlayContent } from "SRC/overlayContent.tsx";
import { OverlayPill } from "SRC/overlayPill.tsx";
import { useNowPlayingLevels } from "SRC/useNowPlayingLevels.ts";

const RIM = (process.env.RIM ?? "hairline") as PillRound["rim"];
const SLOW = Number(process.env.SLOW ?? 1);
const GROUND = process.env.GROUND ?? "gray";
const PLAYING: any = { title: "Northern Lines", artist: "Ensemble Nord", source: "Music", isPlaying: true, canPlay: true, canPause: true, canGoNext: true, canGoPrevious: true, canSeek: true, track: 0, length: 214, position: { seconds: 72, at: 0, rate: 0 } };
const VOLUME = { kind: "volume", level: 9 / 16, isMuted: false } as const;
const NOTHING = () => undefined;
const Root = tiwi.view`relative w-[384px] h-[140px] overflow-hidden bg-[#1c1c1e]`;
const Bar = tiwi.view`absolute top-0 inset-x-0 h-[28px] bg-black`;
const Buttons = tiwi.view`absolute top-[150px] left-0 flex flex-row gap-2`;
const Press = tiwi.view`w-[30px] h-[20px] bg-white`;
const Picture = tiwi(Image)`absolute top-0 left-0`;

const Scene: FC = () => {
  const [step, setStep] = useState("rest");
  const [isPill, setPill] = useState(false);
  return (
    <view>
      <Root role="none">
        {GROUND === "photo" ? <Picture source={{ path: process.env.PHOTO! }} fit="fill" label="A night ridge" style={{ w: 384, h: 140 }} /> : null}
        <Bar role="none" />
        <NowPlayingExpanded from={{ x: 122, y: 3, w: 140, h: 22 }} to={{ x: 32, y: 36, w: 320, h: 90 }} overlayRest={{ x: 76, y: 36, w: 232, h: 44 }} overlayStart={{ x: 134, y: 3, w: 116, h: 22 }}
          isShown={step === "panel"} overlay={step === "volume" ? <OverlayContent change={VOLUME} testID="change" /> : undefined} testID="shape" onHoverChange={NOTHING}>
          <NowPlayingPanel nowPlaying={PLAYING} footer={<NowPlayingPosition nowPlaying={PLAYING} testID="position" onSeek={NOTHING} onHoldChange={NOTHING} />} testID="playing" onPrevious={NOTHING} onPlayPause={NOTHING} onNext={NOTHING} />
        </NowPlayingExpanded>
        <OverlayPill change={VOLUME} isShown={isPill} from={{ x: 134, y: 3, w: 116, h: 22 }} to={{ x: 76, y: 36, w: 232, h: 44 }} edgeTop={28} testID="pill" />
      </Root>
      <Buttons role="none">
        {["panel", "volume", "rest"].map(s => <Press key={s} id={`go-${s}`} role="button" aria-label={s} onPress={() => setStep(s)} />)}
        <Press id="go-pill" role="button" aria-label="pill" onPress={() => setPill(!isPill)} />
      </Buttons>
    </view>
  );
};

render(
  <Fakes fakes={[fake(useNowPlayingLevels, () => [0.35, 0.8, 0.55, 0.25])]}>
    <PillRoundContext.Provider value={{ rim: RIM, slow: SLOW }}>
      <Scene />
    </PillRoundContext.Provider>
  </Fakes>,
);
