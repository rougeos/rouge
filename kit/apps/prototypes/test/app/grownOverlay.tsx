// The system change overlay grown with the now-playing motion (desktop/grownOverlay.tsx, T344)
// under test (test/behaviour.py, grown_overlay_checks): a 1000 pt screen with the bar's black
// across its top, two buttons under it that raise the volume and the brightness, and the overlay
// with the entry's settled values (from half its size, NOW_PLAYING_GROW), which stays 1 s after
// the last change (shorter than the desktop's 1.5 s, to keep the check short) and then goes back.
// The checks see that a change is announced as a status while the focus stays where it was, that
// the pill starts at half its size in the bar and comes to rest under it with its content moving
// with it, that another kind changes the content while the pill keeps its shape, and that it is
// gone after its time.
import { useRef, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { sun, volume2 } from "@rouge-kit/icons";
import { Button, Column, Row } from "@rouge-kit/components";
import { GrownOverlay } from "../../desktop/grownOverlay.tsx";
import { NOW_PLAYING_GROW } from "../../desktop/nowPlaying.ts";

//
// Constants.
//

const STEPS = 16;

/** The pill at rest, 232 by 44, 8 pt under the 28 pt bar; it starts at half that, in the bar. */
const TO = { x: (1000 - 232) / 2, y: 36, w: 232, h: 44 };
const FROM = { x: (1000 - 116) / 2, y: 3, w: 116, h: 22 };

//
// Style.
//

const Layout = tiwi.view`
  relative
  w-full
  h-full
  bg-black
`;

const Area = tiwi(Column)`
  absolute
  top-7
  start-0
  end-0
  bottom-0
  justify-end
  p-6
  rounded-2xl
  bg-surface-1
`;

const Buttons = tiwi(Row)`
  gap-3
`;

//
// Component.
//

const App: FC = () => {
  const [kind, setKind] = useState<"volume" | "brightness">("volume");
  const [volume, setVolume] = useState(9);
  const [brightness, setBrightness] = useState(12);
  const [isShown, setShown] = useState(false);
  const hide = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const show = () => {
    setShown(true);
    clearTimeout(hide.current);
    hide.current = setTimeout(() => setShown(false), 1000);
  };
  const raiseVolume = () => {
    setKind("volume");
    setVolume(s => Math.min(STEPS, s + 1));
    show();
  };
  const raiseBrightness = () => {
    setKind("brightness");
    setBrightness(s => Math.min(STEPS, s + 1));
    show();
  };
  const step = kind === "volume" ? volume : brightness;
  const name = kind === "volume" ? "Volume" : "Brightness";

  return (
    <Layout>
      <Area role="none">
        <Buttons role="none">
          <Button testID="go-volume" onPress={raiseVolume}>Volume Up</Button>
          <Button testID="go-brightness" onPress={raiseBrightness}>Brightness Up</Button>
        </Buttons>
      </Area>
      <GrownOverlay
        announcement={`${name}, ${Math.round((step / STEPS) * 100)}%`}
        contentKey={kind}
        icon={kind === "volume" ? volume2 : sun}
        level={step / STEPS}
        isMuted={false}
        isShown={isShown}
        from={FROM}
        to={TO}
        isFromIcon={false}
        grow={NOW_PLAYING_GROW}
        hold={undefined}
        testID="go"
      />
    </Layout>
  );
};

render(<App />);
