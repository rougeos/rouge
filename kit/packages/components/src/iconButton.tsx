// A button that shows an icon (components.md, section 2): button.tsx has the states the owner
// decided.
import type { FilledIcon, Icon as IconData } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { useContext, type FC } from "react";
import { ButtonSurfaceContext, isMacosSurface, isRaisedSurface, lightShadeOf } from "./button-surface.ts";
import { Icon, IconContext } from "./icon.tsx";
import { JoinedContext, joinedCorners } from "./joined-context.ts";
import { JoinedMember } from "./joinedMember.tsx";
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
        text-tertiary
        active:text-secondary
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
    dim: "inactive:text-tertiary",
    // On a material (ButtonSurfaceContext): opaque fills, declared last so that they win.
    solid: {
      rest: `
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
      shade1On: `
        bg-[#e6e6e6]
        active:bg-[#dadada]
        open:bg-[#dadada]
      `,
      shade2On: `
        bg-[#dedede]
        active:bg-[#d2d2d2]
        open:bg-[#d2d2d2]
      `,
      shade3On: `
        bg-[#d6d6d6]
        active:bg-[#cacaca]
        open:bg-[#cacaca]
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
      macosOn: `
        dark:bg-white/35
        dark:active:bg-white/45
        dark:open:bg-white/45
      `,
      none: "",
    },
    darkEdge: "dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.15),0_0.5px_1px_rgb(0_0_0/0.25)]",
    $defaultVariants: { variant: "base", fill: "yes", solid: "none", lightFill: "none", darkFill: "none" },
  }}
`;

//
// Component.
//

/** A button that shows an icon, named by its label; a toggle when given `isChecked`. */
export const IconButton: FC<IconButtonProps> = props => {
  const {
    label, icon, isIconFilled, variant, size, isChecked, isRound, isBare, isDisabled, isDefault, isCancel, isOpen, popup, shortcut,
    forceState, testID, onPress, onTrack,
  } = props;
  const joined = useContext(JoinedContext);
  const surface = useContext(ButtonSurfaceContext);
  const m = useMetrics(useControlSize(size ?? joined?.size));
  const isInToolbar = useInToolbar();
  const press: PressableInput = {
    label, isDisabled, isDefault, isCancel, isOpen, popup, shortcut, forceState, testID, onPress, onTrack, isPressed: isChecked,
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
  const isOnMaterial = surface !== "today" && fill !== "none";
  const shade = isOnMaterial ? lightShadeOf(surface) : "none";
  return (
    <IconButtonFrame
      $variant={variant}
      $dim={isInToolbar && fill !== "none"}
      style={{ w: m.height, h: m.height, radius: isRound ? m.height / 2 : m.radius }}
      $fill={fill}
      $selected={isChecked}
      $solid={!isOnMaterial ? "none" : isChecked ? "on" : "rest"}
      $raised={isOnMaterial && isRaisedSurface(surface)}
      $lightFill={shade === "none" ? "none" : isChecked ? `${shade}On` : shade}
      $lightEdge={shade !== "none"}
      $darkFill={!isOnMaterial || !isMacosSurface(surface) ? "none" : isChecked ? "macosOn" : "macos"}
      $darkEdge={isOnMaterial && isMacosSurface(surface)}
      {...host}
    >
      {glyph}
    </IconButtonFrame>
  );
};
