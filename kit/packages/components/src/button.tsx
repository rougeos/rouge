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
import { ButtonSurfaceContext, isMacosSurface, isRaisedSurface, lightShadeOf } from "./button-surface.ts";
import { Icon, IconContext } from "./icon.tsx";
import { JoinedContext, joinedCorners } from "./joined-context.ts";
import { JoinedMember } from "./joinedMember.tsx";
import { PressableContext, usePressable, type PressableInput, type PressableControlProps } from "./usePressable.ts";
import { controlStyle, labelStyle, useControlSize, useMetrics, type ControlSize } from "./scale.ts";
import { isMsg, type Text } from "@rouge-kit/intl";

//
// Types.
//

export type ButtonVariant = "light" | "base" | "primary";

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
    // On a material (ButtonSurfaceContext): opaque fills, declared last so that they win, and the
    // label in the primary ink (the secondary is under 3 to 1 on the dark fill).
    solid: {
      rest: `
        text-primary
        bg-white
        active:bg-[#e6e6e6]
        open:bg-[#e6e6e6]
        dark:bg-[#6a6a6a]
        dark:active:bg-[#7b7b7b]
        dark:open:bg-[#7b7b7b]
      `,
      on: `
        bg-[#e6e6e6]
        active:bg-[#d9d9d9]
        open:bg-[#d9d9d9]
        dark:bg-[#7b7b7b]
        dark:active:bg-[#8c8c8c]
        dark:open:bg-[#8c8c8c]
      `,
      none: "",
    },
    raised: "shadow-xs",
    // T185's second round (button-surface.ts): the owner's dark look, A, and light shades with a 3D
    // edge for the opaque chrome; the dark classes win in dark.
    lightFill: {
      shade1: `
        bg-[#f2f2f2]
        active:bg-[#e6e6e6]
        open:bg-[#e6e6e6]
      `,
      shade2: `
        bg-[#ebebeb]
        active:bg-[#dedede]
        open:bg-[#dedede]
      `,
      shade3: `
        bg-[#e3e3e3]
        active:bg-[#d6d6d6]
        open:bg-[#d6d6d6]
      `,
      none: "",
    },
    lightEdge: "shadow-[inset_0_0.5px_0_rgb(255_255_255/0.9),0_0.5px_1px_rgb(0_0_0/0.25)]",
    darkFill: {
      macos: `
        dark:bg-white/25
        dark:active:bg-white/35
        dark:open:bg-white/35
      `,
      none: "",
    },
    darkEdge: "dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.15),0_0.5px_1px_rgb(0_0_0/0.25)]",
    $defaultVariants: { variant: "base", fill: "none", solid: "none", lightFill: "none", darkFill: "none" },
  }}
`;

const Label = tiwi.text`
  truncate
`;

//
// Component.
//

/** A button with a text label, and an icon before it if given. */
export const Button: FC<ButtonProps> = props => {
  const {
    variant, size, isPill, icon, isIconFilled, label, isBare, isDisabled, isDefault, isCancel, isOpen, popup, shortcut, forceState,
    testID, children, onPress, onTrack,
  } = props;
  const joined = useContext(JoinedContext);
  const surface = useContext(ButtonSurfaceContext);
  const m = useMetrics(useControlSize(size ?? joined?.size));
  const press: PressableInput = {
    isDisabled, isDefault, isCancel, isOpen, popup, shortcut, forceState, testID, onPress, onTrack,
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
  const isOnMaterial = surface !== "today" && (variant ?? (isDefault ? "primary" : "base")) !== "primary";
  return (
    <ButtonFrame
      $variant={variant ?? (isDefault ? "primary" : undefined)}
      $fill={variant === "light" ? (isBare ? "bare" : "yes") : "none"}
      $solid={isOnMaterial ? "rest" : "none"}
      $raised={isOnMaterial && isRaisedSurface(surface)}
      $lightFill={isOnMaterial ? lightShadeOf(surface) : "none"}
      $lightEdge={isOnMaterial && lightShadeOf(surface) !== "none"}
      $darkFill={isOnMaterial && isMacosSurface(surface) ? "macos" : "none"}
      $darkEdge={isOnMaterial && isMacosSurface(surface)}
      style={controlStyle(m, { pill: isPill })}
      {...host}
    >
      {content}
    </ButtonFrame>
  );
};
