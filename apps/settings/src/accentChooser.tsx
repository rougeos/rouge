// The accent color (D62): a row of round swatches, the chosen one ringed. None is ringed where the
// color is not one of them (the wallpaper's, say). The swatches are the colors offered, not tokens.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Pressable, Row } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { ACCENTS } from "./accents.ts";

//
// Props.
//

export interface AccentChooserProps {
  readonly label: Text;
  /** `#rrggbb`. */
  readonly value: string;
  readonly testID: string;
  readonly onChange: (color: string) => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  gap-2
`;

const Ring = tiwi(Pressable)`
  flex
  items-center
  justify-center
  size-6
  rounded-full
  border-2
  border-transparent
  focus-visible:ring-2
  ring-focus-ring

  ${{
    chosen: "border-line-3",
  }}
`;

const Swatch = tiwi.view`
  size-4
  rounded-full
`;

//
// Component.
//

export const AccentChooser: FC<AccentChooserProps> = props => {
  const { label, value, testID, onChange } = props;

  return (
    <Layout role="radiogroup" aria-label={label} focusGroup focusFollows testID={testID}>
      {ACCENTS.map(({ id, name, color }) => {
        const isChosen = color === value.toLowerCase();
        const choose = () => onChange(color);
        return (
          <Ring key={id} label={name} isPressed={isChosen} isSelected={isChosen} keys={["Enter"]} $chosen={isChosen}
            testID={`${testID}-${id}`} onPress={choose} onKeyDown={choose}>
            <Swatch role="none" style={{ fill: color }} />
          </Ring>
        );
      })}
    </Layout>
  );
};
