// The preview of the menu bar over an app in full screen (T1639): the screen, scaled so that the
// whole of it is seen, and under it the choices. The pointer is read in the screen's own
// points, whatever the scale; the room above the screen counts as its top row, as a real screen's
// edge would stop the pointer there.
import { useRef, type FC } from "react";
import { native, useViewSize, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { isSnapshot, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { SegmentedControl } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { FullScreenScreen } from "./fullScreenScreen.tsx";
import { useFullScreenBar, type FullScreenApp } from "./useFullScreenBar.ts";

//
// Types.
//

type Wait = "0.15" | "0" | "0.3";
type ReduceMotion = "off" | "on";

//
// Constants.
//

const SCREEN_W = 1440;
const SCREEN_H = 900;
/** The room around the screen, and under it for the choices and the line about the key. */
const MARGIN = 32;
const UNDER = 128;

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  items-center
  grow
  w-full
  h-full
  pt-8
  gap-3
`;

const ScreenBox = tiwi.view`
  relative
  shrink-0
`;

const Scaled = tiwi.view`
  absolute
  w-[1440px]
  h-[900px]
`;

const Choices = tiwi.view`
  flex
  flex-row
  flex-wrap
  justify-center
  gap-4
`;

const Choice = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

export const FullScreenStage: FC = () => {
  const k = useKnobs({
    app: knob<FullScreenApp>("film", ["film", "library", "game"]),
    wait: knob<Wait>("0.15", ["0.15", "0", "0.3"]),
    reduceMotion: knob<ReduceMotion>("off", ["off", "on"]),
  });
  const page = useRef<HostNode>(null);
  const box = useRef<HostNode>(null);
  const size = useViewSize(page);
  const scale = size ? Math.min(1, (size.width - 2 * MARGIN) / SCREEN_W, (size.height - MARGIN - UNDER) / SCREEN_H) : 0.5;
  const bar = useFullScreenBar({ app: k.app, waitMs: Number(k.wait) * 1000 });

  return (
    <Page
      ref={page}
      measure
      role="none"
      onPointerMove={(at) => {
        const r = box.current ? native.rect(box.current) : null;
        if (r && r[2] > 0) {
          const s = r[2] / SCREEN_W;
          bar.move((at.x - r[0]) / s, (at.y - r[1]) / s);
        }
      }}
    >
      <ScreenBox ref={box} measure role="none" testID="full-screen-box" style={{ w: SCREEN_W * scale, h: SCREEN_H * scale }}>
        <Scaled role="none" style={{ abs: [(SCREEN_W * (scale - 1)) / 2, (SCREEN_H * (scale - 1)) / 2], scale }}>
          <FullScreenScreen
            // Another app has menus of its own.
            key={k.app}
            app={k.app}
            isFullScreen={bar.isFullScreen}
            isBarShown={bar.isShown}
            isReduced={k.reduceMotion === "on"}
            isStill={isSnapshot()}
            openMenu={undefined}
            openRequest={bar.openRequest}
            handBack={bar.handBack}
            onHold={bar.hold}
            onMenu={bar.menu}
            onLeave={bar.leaveFullScreen}
            onEnter={bar.enterFullScreen}
          />
        </Scaled>
      </ScreenBox>
      <Choices role="none">
        <Choice role="none">
          <Label><Tr>Shown</Tr></Label>
          <SegmentedControl
            label={t`Shown`}
            size="small"
            testID="full-screen-app-choice"
            value={k.app}
            options={[{ value: "film", label: t`A film` }, { value: "library", label: t`Controls at the top` }, { value: "game", label: t`A game` }]}
            onChange={(app) => setKnobs({ app })}
          />
        </Choice>
        <Choice role="none">
          <Label><Tr>Wait</Tr></Label>
          <SegmentedControl
            label={t`Wait`}
            size="small"
            testID="full-screen-wait"
            value={k.wait}
            options={[{ value: "0.15", label: t`0.15 s` }, { value: "0", label: t`None` }, { value: "0.3", label: t`0.3 s` }]}
            onChange={(wait) => setKnobs({ wait })}
          />
        </Choice>
        <Choice role="none">
          <Label><Tr>Reduce Motion</Tr></Label>
          <SegmentedControl
            label={t`Reduce Motion`}
            size="small"
            testID="full-screen-reduce-motion"
            value={k.reduceMotion}
            options={[{ value: "off", label: t`Off` }, { value: "on", label: t`On` }]}
            onChange={(reduceMotion) => setKnobs({ reduceMotion })}
          />
        </Choice>
      </Choices>
      <Label><Tr>Press Control and the comma or the period (, or .) to open the app's menu, under its name: a stand-in, the real key is not chosen yet.</Tr></Label>
    </Page>
  );
};
