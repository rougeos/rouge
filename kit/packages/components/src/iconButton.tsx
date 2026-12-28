// A button that shows an icon (components.md, section 2): button.tsx has the states the owner
// decided.
import type { FilledIcon, Icon as IconData } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { useContext, type FC } from "react";
import { Icon, IconContext } from "./icon.tsx";
import { JoinedContext, joinedCorners } from "./joined-context.ts";
import { JoinedMember } from "./joinedMember.tsx";
import { useOnMaterial } from "./material-context.ts";
import { PressableContext, usePressable, type PressableInput, type PressableControlProps } from "./usePressable.ts";
import { useControlSize, useMetrics, type ControlSize } from "./scale.ts";
import { useInToolbar } from "./toolbar-context.ts";
import type { Text } from "@rouge-kit/intl";

//
// Types.
//

export type IconButtonVariant = "light" | "base" | "primary" | "danger";

//
// Props.
//

export interface IconButtonProps extends PressableControlProps {
  /** Required: names the control, and is its tooltip (tranche 2). */
  readonly label: Text;
  readonly icon: IconData;
  /** Draw the icon's filled twin (as Button's `isIconFilled`; for example while checked). */
  readonly isIconFilled?: boolean;
  readonly variant?: IconButtonVariant;
  /** The control scale (scale.ts); an icon button is a square of the control height. */
  readonly size?: ControlSize;
  /** A toggle button: on is one rung up, reported as checked (as Switch's and Checkbox's `isChecked`). */
  readonly isChecked?: boolean;
  /** A circle instead of the rounded square. */
  readonly isRound?: boolean;
  /** Without the resting fill (the second style, kept until apps show which one they need). */
  readonly isBare?: boolean;
}

//
// Style.
//

const IconButtonFrame = tiwi.view`
  flex
  flex-row
  items-center
  justify-center
  shrink-0
  corner-continuous
  focus-visible:ring-2
  ring-focus-ring
  disabled:opacity-disabled
  open:text-primary

  ${{
    variant: {
      light: `
        text-secondary
        active:text-primary
      `,
      // The primary ink at every state, as a text button's label: the fill alone marks pressed,
      // open and on (owner, 2026-12-18, T180: "I still want the icon of icon buttons at rest to be
      // darker. Maybe the same color as the selected icon.").
      base: "text-primary",
      primary: `
        text-on-accent
        bg-accent
        active:bg-accent-active
        open:bg-accent-active
        open:text-on-accent
      `,
      danger: `
        text-danger
        active:bg-danger/15
        open:bg-danger/15
        open:text-danger
      `,
    },
    // At rest (owner, 2026-12-15): the standard button's fill and state ladder; \`bare\` keeps
    // the fill-less style. A checked toggle is one rung up.
    fill: {
      yes: `
        bg-fill-2
        active:bg-fill-4
        open:bg-fill-4
      `,
      bare: `
        active:bg-fill-3
        open:bg-fill-3
      `,
      none: "",
    },
    selected: `
      text-primary
      bg-fill-4
      active:bg-fill-5
      open:bg-fill-5
    `,
    // In a toolbar of an inactive window (toolbar-context.ts).
    dim: {
      chrome: "inactive:text-secondary",
      material: "inactive:text-secondary-material",
    },
    // On a window's material (material-context.ts), the base icon button, filled or bare: as
    // the light text button there (button.tsx), a toggle on one rung further and two while
    // pressed (T185). Declared last, so that it wins.
    material: {
      rest: `
        bg-material-control
        active:bg-material-control-pressed
        open:bg-material-control-pressed
        shadow-material-control
      `,
      on: `
        bg-material-control-pressed
        active:bg-material-control-on-pressed
        open:bg-material-control-on-pressed
        shadow-material-control
      `,
      none: "",
    },
    $defaultVariants: { variant: "base", fill: "yes", material: "none" },
  }}
`;

//
// Component.
//

/** A button that shows an icon, named by its label; a toggle when given `isChecked`. */
export const IconButton: FC<IconButtonProps> = props => {
  const {
    label, icon, isIconFilled, variant, size, isChecked, isRound, isBare, isDisabled, isDefault, isCancel, isDestructive, isOpen, popup, shortcut,
    forceState, testID, onPress, onTrack,
  } = props;
  const joined = useContext(JoinedContext);
  const isOnMaterial = useOnMaterial();
  const m = useMetrics(useControlSize(size ?? joined?.size));
  const isInToolbar = useInToolbar();
  const press: PressableInput = {
    label, isDisabled, isDefault, isCancel, isDestructive, isOpen, popup, shortcut, forceState, testID, onPress, onTrack, isPressed: isChecked,
    hasPressHold: true,
  };
  const host = usePressable(press);
  const glyph = (
    <PressableContext.Provider value={undefined}>
      <IconContext.Provider value={{ size: m.icon, stroke: 1.75 }}>
        {isIconFilled ? <Icon icon={icon as FilledIcon} isFilled /> : <Icon icon={icon} />}
      </IconContext.Provider>
    </PressableContext.Provider>
  );
  if (joined) {
    return (
      <JoinedMember at={joined.at} isDim={joined.isDim} isSelected={isChecked} style={{ w: m.height, h: m.height, ...joinedCorners(joined.at, m.radius) }} host={host}>
        {glyph}
      </JoinedMember>
    );
  }
  const fill = variant === "primary" || variant === "danger" ? "none" : isBare ? "bare" : "yes";
  const hasMaterial = isOnMaterial && (variant ?? "base") === "base";
  return (
    <IconButtonFrame
      $variant={variant}
      $dim={!isInToolbar || fill === "none" ? undefined : isOnMaterial ? "material" : "chrome"}
      style={{ w: m.height, h: m.height, radius: isRound ? m.height / 2 : m.radius }}
      $fill={fill}
      $selected={isChecked}
      $material={!hasMaterial ? "none" : isChecked ? "on" : "rest"}
      {...host}
    >
      {glyph}
    </IconButtonFrame>
  );
};
