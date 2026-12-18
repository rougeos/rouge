// A toolbar button of the small browser (app.tsx): a glyph, pressed and disabled looks.
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";

//
// Props.
//

export interface ToolProps {
  readonly label: string;
  readonly testID: string;
  readonly isDisabled?: boolean;
  readonly onPress: () => void;
}

//
// Style.
//

const Frame = tiwi.view`
  h-8
  min-w-8
  px-2
  items-center
  justify-center
  rounded-lg
  active:bg-line
  disabled:opacity-40
`;

const Glyph = tiwi.text`
  text-base
  text-ink
`;

//
// Component.
//

export const Tool: FC<ToolProps> = props => {
  const { label, testID, isDisabled, onPress } = props;
  return (
    <Frame testID={testID} role="button" aria-label={testID} focusable disabled={isDisabled} onPress={onPress}>
      <Glyph>{label}</Glyph>
    </Frame>
  );
};
