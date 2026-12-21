// example:start
import { useEffect, useState, type FC } from "react";
import { AnimatedNumber, Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface CountdownProps {
  readonly seconds: number;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-1.5
  text-lg
  text-primary
`;

const Label = tiwi.text`
  text-lg
  text-primary
`;

//
// Component.
//

export const Countdown: FC<CountdownProps> = props => {
  const { seconds } = props;
  const [deadline] = useState(() => performance.now() + seconds * 1000);
  const [now, setNow] = useState(() => performance.now());
  const left = Math.max(0, Math.ceil((deadline - now) / 1000));

  // Wakes when the shown second changes, timed from the deadline: a late timer never drifts.
  useEffect(() => {
    const remaining = deadline - now;
    if (remaining <= 0) {
      return undefined;
    }
    const timer = setTimeout(() => setNow(performance.now()), (remaining % 1000) + 5);
    return () => clearTimeout(timer);
  }, [deadline, now]);

  return (
    <Layout>
      <Label>Time left</Label>
      <AnimatedNumber value={left} format={{ kind: "clock", pattern: "m:ss" }} direction="down" hasSteadyWidth />
    </Layout>
  );
};
// example:end

/** The page's live result: two minutes and five seconds (not shown on the page). */
export const CountdownPreview: FC = () => <Countdown seconds={125} />;
