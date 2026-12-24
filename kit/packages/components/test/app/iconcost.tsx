// T041, a trial: what the first frame of 200 icons costs, and the frames after it. "next" shows 200 icons of the set that
// were never drawn; "tint" draws the same ones in another color, which needs no new mask.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import * as icons from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button, Icon, Row } from "../../src/index.ts";

const ALL = (Object.values(icons) as icons.Icon[]).filter(i => typeof i === "object" && i.o !== "");
const COUNT = 200;

const Page = tiwi.view`
  flex
  flex-col
  gap-4
  p-4
  bg-white
  w-full
  h-full
`;

const Grid = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-2
  w-[580px]

  ${{ tint: { a: "text-black", b: "text-red-600" } }}
`;

const App: FC = () => {
  const [step, setStep] = useState(0);
  const [tint, setTint] = useState<"a" | "b">("a");
  const from = (step - 1) * COUNT;
  return (
    <Page>
      <Row>
        <Button testID="next" onPress={() => setStep(s => s + 1)}>Next</Button>
        <Button testID="tint" onPress={() => setTint(t => t === "a" ? "b" : "a")}>Tint</Button>
      </Row>
      <Grid key={step} $tint={tint} testID={`grid-${step}`}>
        {step === 0 ? null : ALL.slice(from, from + COUNT).map(i => <Icon key={i.name} icon={i} size={16} />)}
      </Grid>
    </Page>
  );
};

render(<App />);
