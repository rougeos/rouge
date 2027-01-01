// A button with a text label (components.md, section 1; tokens.md, "Spacing").
//
// The owner's decisions shape the states (kit/design/README.md): no change on hover; a press
// changes the fill, and the ink where stated, never the size or position, instantly; keyboard
// focus shows a 2 px ring that follows the control's corners; open looks pressed; disabled fades
// to 40% and stays legible. The press fills keep the reference's pressed rung (one rung above
// its hover, which we do not show).
import type { FilledIcon, Icon as IconData } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { useContext, type FC, type ReactNode } from "react";
import { Icon, IconContext } from "./icon.tsx";
import { JoinedContext, joinedCorners } from "./joined-context.ts";
import { JoinedMember } from "./joinedMember.tsx";
import { useOnMaterial } from "./material-context.ts";
import { PressableContext, usePressable, type PressableInput, type PressableControlProps } from "./usePressable.ts";
import { controlStyle, labelStyle, useControlSize, useMetrics, type ControlSize } from "./scale.ts";
import { isMsg, type Text } from "@rouge-kit/intl";

//
// Types.
//

export type ButtonVariant = "light" | "base" | "primary" | "danger";

//
// Props.
//

export interface ButtonProps extends PressableControlProps {
  readonly variant?: ButtonVariant;
  readonly size?: ControlSize;
  /** A pill instead of the rounded rectangle. */
  readonly isPill?: boolean;
  /** A leading icon (14 px). */
  readonly icon?: IconData;
  /** Draw the icon's filled twin. */
  readonly isIconFilled?: boolean;
  /** The accessible name when the label is not plain text. */
  readonly label?: Text;
  /** What assistive technology says after the name: what stands beside the button and one chooses by. */
  readonly description?: Text;
  /** The light variant without its resting fill (the second style, kept until apps show which
   *  one they need). */
  readonly isBare?: boolean;
  readonly children: ReactNode;
}

//
// Style.
//

const ButtonFrame = tiwi.view`
  flex
  flex-row
  items-center
  justify-center
  min-w-0
  corner-continuous
  focus-visible:ring-2
  ring-focus-ring
  disabled:opacity-disabled

  ${{
    variant: {
      light: `
        text-secondary
        active:text-primary
        open:text-primary
      `,
      base: `
        text-primary
        bg-fill-2
        active:bg-fill-4
        open:bg-fill-4
      `,
      // Red words on the base fill: what loses something nobody asked to lose (dialog.tsx).
      danger: `
        text-danger-label
        active:text-danger-label-pressed
        bg-fill-2
        active:bg-fill-4
        open:bg-fill-4
      `,
      primary: `
        text-on-inverse
        bg-inverse
        active:bg-inverse/70
        open:bg-inverse/70
      `,
    },
    // The light (borderless) button at rest (owner, 2026-12-15): the standard button's fill, as
    // pre-Liquid Glass macOS gave toolbar buttons a shape; \`bare\` keeps the fill-less style.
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
    // On a window's material (material-context.ts), the light button: an opaque white in light,
    // a translucent white in dark, one rung darker (light) or brighter (dark) when pressed or
    // open, the label in the primary ink, a short shadow and in dark a light top edge (T185).
    // Declared last, so that it wins.
    material: `
      text-primary
      bg-material-control
      active:bg-material-control-pressed
      open:bg-material-control-pressed
      shadow-material-control
    `,
    $defaultVariants: { variant: "base", fill: "none" },
  }}
`;

const Label = tiwi.text`
  truncate-fade
`;

//
// Component.
//

/** A button with a text label, and an icon before it if given. */
export const Button: FC<ButtonProps> = props => {
  const {
    variant, size, isPill, icon, isIconFilled, label, description, isBare, isDisabled, isDefault, isCancel, isOpen, popup, shortcut, forceState,
    testID, children, onPress, onTrack, isDestructive,
  } = props;
  const joined = useContext(JoinedContext);
  const isOnMaterial = useOnMaterial();
  const m = useMetrics(useControlSize(size ?? joined?.size));
  const press: PressableInput = {
    isDisabled, isDefault, isCancel, isDestructive, isOpen, popup, shortcut, forceState, testID, onPress, onTrack, hasPressHold: true, description,
    label: label ?? (typeof children === "string" || isMsg(children) ? children : undefined),
  };
  const host = usePressable(press);
  const content = (
    <PressableContext.Provider value={undefined}>
      {icon ? (
        <IconContext.Provider value={{ size: m.icon, stroke: 1.75 }}>
          {isIconFilled ? <Icon icon={icon as FilledIcon} isFilled /> : <Icon icon={icon} />}
        </IconContext.Provider>
      ) : undefined}
      <Label style={labelStyle(m)}>{children}</Label>
    </PressableContext.Provider>
  );
  if (joined) {
    return (
      <JoinedMember at={joined.at} isDim={joined.isDim} style={{ ...controlStyle(m), ...joinedCorners(joined.at, m.radius) }} host={host}>
        {content}
      </JoinedMember>
    );
  }
  return (
    <ButtonFrame
      $variant={variant ?? (isDefault ? "primary" : undefined)}
      $fill={variant === "light" ? (isBare ? "bare" : "yes") : "none"}
      $material={isOnMaterial && variant === "light" && !isBare}
      style={controlStyle(m, { pill: isPill })}
      {...host}
    >
      {content}
    </ButtonFrame>
  );
};
