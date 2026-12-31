// An icon: path data from @rouge-kit/icons (or any set in the same form), drawn at the size and
// stroke width the containing control sets, in the current text colour.
//
//   <Icon icon={folder} />            outline
//   <Icon icon={folder} isFilled />   the filled twin; a type error for an icon without one
//   <Icon icon={wifiLow} />           a drawing that is only filled is drawn so by itself, with
//                                     the parts that are not lit faint
//
// Controls set the size and stroke for the icons inside them through IconContext (14 px, 1.75 in
// most controls; components.md, 0.3), so a caller never repeats them.
import { createContext, useContext, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Icon as IconData, FilledIcon } from "@rouge-kit/icons";
import type { Text } from "@rouge-kit/intl";

//
// Types.
//

export interface IconMetrics {
  /** The icon's box in points. */
  readonly size: number;
  /** The outline's stroke width, in units of the icon's 24 unit grid. */
  readonly stroke: number;
  /** The ink of a control that changes it: said by the icon itself, as one only inherited lands at
   *  once, with no fade. A color in the icon's `className` is over it. Without it the icon draws in
   *  the current text color. */
  readonly ink?: "primary" | "secondary" | "material";
  /** The ink's change fades (docs/motion.md, State). */
  readonly isFading?: boolean;
}

//
// Constants.
//

/** The size and stroke of icons inside a control. Default: 16 px at 1.75. */
export const IconContext = createContext<IconMetrics>({ size: 16, stroke: 1.75 });

//
// Props.
//

interface IconCommonProps {
  /** Overrides the containing control's size, in points. */
  readonly size?: number;
  /** Overrides the containing control's stroke width (grid units). */
  readonly stroke?: number;
  /** Names the icon for assistive technology when it carries meaning alone; otherwise it is hidden. */
  readonly label?: Text;
  readonly className?: string;
  readonly testID?: string;
}

export type IconProps = IconCommonProps & (
  | { readonly icon: FilledIcon; readonly isFilled?: boolean }
  | { readonly icon: IconData; readonly isFilled?: false }
);

//
// Style.
//

const Glyph = tiwi.icon`
  shrink-0

  ${{
    ink: {
      primary: `text-primary`,
      secondary: `
        text-secondary
        inactive:text-secondary
      `,
      material: `text-secondary-material`,
    },
    fading: `motion-state`,
  }}
`;

//
// Component.
//

export const Icon: FC<IconProps> = props => {
  const { icon, isFilled, size, stroke, label, className, testID } = props;
  const metrics = useContext(IconContext);
  const side = size ?? metrics.size;

  return (
    <Glyph
      glyph={icon}
      filled={!!isFilled}
      stroke={stroke ?? metrics.stroke}
      style={{ w: side, h: side }}
      className={className}
      $ink={metrics.ink}
      $fading={metrics.isFading}
      testID={testID}
      role={label ? "image" : "none"}
      aria-label={label}
    />
  );
};
