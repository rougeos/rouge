// The demo's button, written as an outside developer would: a function component styled with
// Tiwi components (`tiwi.view\`...\``), its variant a `$` prop.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface ButtonProps {
  readonly label: string;
  readonly variant?: "plain" | "primary" | "danger";
  readonly isDisabled?: boolean;
  readonly className?: string;
  readonly testID?: string;
  readonly onPress?: () => void;
}

//
// Style.
//

const ButtonBox = tiwi.view`
  flex
  items-center
  justify-center
  h-8
  px-3
  rounded-lg
  transition
  duration-150
  focus-visible:ring-2
  ring-accent
  disabled:opacity-40

  ${{
    variant: {
      plain: `
        bg-surface
        active:bg-line
        border
        border-line
        text-ink
      `,
      primary: `
        bg-accent
        active:bg-accent-active
        text-white
      `,
      danger: `
        bg-rose-500
        active:bg-rose-700
        text-white
      `,
    },
    $defaultVariants: { variant: "plain" },
  }}
`;

const ButtonLabel = tiwi.text`
  text-sm
  font-medium
`;

//
// Component.
//

export const Button: FC<ButtonProps> = props => {
  const { label, variant = "plain", isDisabled, className, testID, onPress } = props;
  return (
    <ButtonBox
      testID={testID}
      role="button"
      aria-label={label}
      disabled={isDisabled}
      onPress={isDisabled ? undefined : onPress}
      $variant={variant}
      className={className}
    >
      <ButtonLabel>{label}</ButtonLabel>
    </ButtonBox>
  );
};
