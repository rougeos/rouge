import type { FC } from "react";
import { environmentColorName, Pressable, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { ENVIRONMENT_COLORS, type EnvironmentColor } from "@rouge-kit/system/environments";

//
// Constants.
//

const SWATCHES: Record<EnvironmentColor, string> = {
  red: "#E5484D",
  orange: "#F97316",
  yellow: "#F0B100",
  green: "#30A46C",
  teal: "#12A594",
  blue: "#0090FF",
  purple: "#8E4EC6",
  pink: "#E93D82",
};

//
// Props.
//

interface EnvironmentColorsProps {
  readonly value: EnvironmentColor | undefined;
  readonly isDisabled: boolean;
  readonly testID: string;
  readonly onChange: (color: EnvironmentColor) => void;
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
`;

//
// Component.
//

export const EnvironmentColors: FC<EnvironmentColorsProps> = (props) => {
  const { value, isDisabled, testID, onChange } = props;

  return (
    <Layout role="radiogroup" aria-label={t`Color`} testID={testID}>
      {ENVIRONMENT_COLORS.map((color) => (
        <Ring
          key={color}
          label={environmentColorName(color)}
          isSelected={color === value}
          $chosen={color === value}
          isDisabled={isDisabled}
          testID={`${testID}-${color}`}
          onPress={() => onChange(color)}
        >
          <Swatch role="none" style={{ fill: SWATCHES[color] }} />
        </Ring>
      ))}
    </Layout>
  );
};
