// The display's size (D208): five steps from larger text to more space, each drawn as a small
// screen with the same words at that step's size, and no number to type. The default step is
// the one the display's density gives, marked under it. How the size is drawn is not shown: apps
// draw at the exact size, and the other way stays a switch of the compositor's (T292, D208).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Pressable, Row } from "@rouge-kit/components";
import { strings } from "./strings.ts";

//
// Props.
//

interface ScaleChooserProps {
  readonly step: number;
  readonly testID: string;
  readonly onStep: (step: number) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-2.5
  w-full
`;

const Steps = tiwi(Row)`
  gap-2
  w-full
`;

const Step = tiwi(Pressable)`
  flex
  flex-col
  min-w-0
  grow
  items-center
  justify-center
  h-14
  rounded-md
  corner-continuous
  bg-surface-1
  border
  border-line-1
  overflow-hidden

  ${{
    chosen: `
      border-2
      border-accent
    `,
  }}
`;

const Sample = tiwi.text`
  text-primary
  font-medium
`;

const Ends = tiwi(Row)`
  justify-between
  w-full
`;

const End = tiwi.text`
  text-[12px]
  text-secondary
`;

//
// Component.
//

const SIZES = [20, 17, 14, 12, 10] as const;

export const ScaleChooser: FC<ScaleChooserProps> = props => {
  const { step, testID, onStep } = props;

  return (
    <Layout role="group" aria-label={strings.displaySize} testID={testID}>
      <Steps role="radiogroup" aria-label={strings.displaySize}>
        {SIZES.map((size, i) => (
          <Step key={size} label={`${strings.displaySize} ${i + 1}`} $chosen={i === step} testID={`${testID}-${i}`} onPress={() => onStep(i)}>
            <Sample style={{ size, lh: size + 4 }}>Aa</Sample>
          </Step>
        ))}
      </Steps>
      <Ends role="none">
        <End>{strings.largerText}</End>
        <End>{strings.moreSpace}</End>
      </Ends>
    </Layout>
  );
};
