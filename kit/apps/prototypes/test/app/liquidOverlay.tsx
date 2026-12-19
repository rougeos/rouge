// The overlay that comes out of the black bar (desktop/liquidOverlay.tsx, T226) under test
// (test/behaviour.py, liquid_checks): a black bar across the top, a button that raises the volume
// between two others, and the overlay, which stays 1 s after the last change (shorter than the
// desktop's 1.5 s, to keep the check short) and then goes back. The checks see that a change is
// announced as a status, that the focus stays where it was, where the pill rests and that it is
// gone after its time.
import { useRef, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { volume2 } from "@rouge-kit/icons";
import { Button, Column, Row } from "@rouge-kit/components";
import { LiquidOverlay } from "../../desktop/liquidOverlay.tsx";
import { LIQUID_MOTION } from "../../desktop/liquid-motion.ts";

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
  const [step, setStep] = useState(9);
  const [isShown, setShown] = useState(false);
  const hide = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const raise = () => {
    setStep(s => Math.min(16, s + 1));
    setShown(true);
    clearTimeout(hide.current);
    hide.current = setTimeout(() => setShown(false), 1000);
  };

  return (
    <Layout>
      <Area role="none">
        <Buttons role="none">
          <Button testID="liquid-before">Before</Button>
          <Button testID="liquid-raise" onPress={raise}>Volume Up</Button>
          <Button testID="liquid-after">After</Button>
        </Buttons>
      </Area>
      <LiquidOverlay
        announcement={`Volume, ${Math.round((step / 16) * 100)}%`}
        icon={volume2}
        level={step / 16}
        isShown={isShown}
        motion={LIQUID_MOTION}
        hasMotion
        hold={undefined}
        screenWidth={1000}
        testID="liquid-pill"
      />
    </Layout>
  );
};

render(<App />);
