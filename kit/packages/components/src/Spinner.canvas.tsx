// The spinner at its sizes, in the text's color and the accent, and after its wait.
import { useEffect, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { Row } from "./row.tsx";
import { Spinner, type SpinnerSize, type SpinnerTone } from "./spinner.tsx";
import { Text } from "./text.tsx";

//
// Constants.
//

const SIZES: readonly SpinnerSize[] = [12, 16, 20, 32];
const TONES: readonly SpinnerTone[] = ["text", "accent"];
const DURATIONS = [200, 2000];

//
// Style.
//

const Page = tiwi(Column)`
  gap-4
`;

const Line = tiwi(Row)`
  items-center
  gap-4
`;

const Slot = tiwi(Row)`
  h-8
  items-center
`;

//
// Component.
//

const Delay: FC = () => {
  const [load, setLoad] = useState<number>();

  useEffect(() => {
    if (load === undefined) {
      return;
    }
    const timer = setTimeout(() => setLoad(undefined), load);
    return () => clearTimeout(timer);
  }, [load]);

  return (
    <Line>
      {DURATIONS.map(duration => (
        <Button key={duration} isDisabled={load !== undefined} onPress={() => setLoad(duration)}>
          {`Load for ${duration} ms`}
        </Button>
      ))}
      <Slot>{load === undefined ? undefined : <Spinner />}</Slot>
    </Line>
  );
};

export const Sizes = entry("Spinner", () => (
  <Page>
    {TONES.map(tone => (
      <Line key={tone}>
        {SIZES.map(size => <Spinner key={size} size={size} tone={tone} />)}
      </Line>
    ))}
    <Line>
      <Spinner size={12} />
      <Text $tone="secondary">Syncing</Text>
    </Line>
  </Page>
), { group: "Components/Spinner", size: "content", moving: true });

export const Wait = entry("Spinner: the wait before it shows", () => <Delay />, { group: "Components/Spinner", size: "content" });
