// The accent color (D62: "Keep the warm yellow accent for now. But we'll make it configurable."):
// a row of round swatches, the chosen one ringed. The swatches are the colors offered, not
// tokens: the accent token takes the chosen one.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Pressable, Row } from "@rouge-kit/components";
import { strings } from "./strings.ts";

//
// Props.
//

interface AccentChooserProps {
  readonly value: string;
  readonly testID: string;
  readonly onChange: (value: string) => void;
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

  ${{
    chosen: "border-line-3",
  }}
`;

const Swatch = tiwi.view`
  size-4
  rounded-full

  ${{
    color: {
      Yellow: "bg-[#f0b100]",
      Orange: "bg-[#f97316]",
      Red: "bg-[#e5484d]",
      Pink: "bg-[#e93d82]",
      Violet: "bg-[#8e4ec6]",
      Blue: "bg-[#0090ff]",
      Teal: "bg-[#12a594]",
      Green: "bg-[#30a46c]",
      Graphite: "bg-[#8b8d98]",
    },
  }}
`;

//
// Component.
//

type AccentName = "Yellow" | "Orange" | "Red" | "Pink" | "Violet" | "Blue" | "Teal" | "Green" | "Graphite";

export const AccentChooser: FC<AccentChooserProps> = props => {
  const { value, testID, onChange } = props;

  return (
    <Layout role="radiogroup" testID={testID}>
      {(strings.accentNames as AccentName[]).map((name) => (
        <Ring key={name} label={name} $chosen={name === value} testID={`${testID}-${name}`} onPress={() => onChange(name)}>
          <Swatch role="none" $color={name} />
        </Ring>
      ))}
    </Layout>
  );
};
