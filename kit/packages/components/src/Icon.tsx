// An icon: path data from @rouge-kit/icons (or any set in the same form), drawn at the size and
// stroke width the containing control sets, in the current text colour.
//
//   <Icon icon={folder} />          outline
//   <Icon icon={folder} filled />   the filled twin; a type error for an icon without one
//
// Controls set the size and stroke for the icons inside them through IconContext (14 px, 1.75 in
// most controls; components.md, 0.3), so a caller never repeats them.
import { createContext, useContext } from "react";
import type { Icon as IconData, FilledIcon } from "@rouge-kit/icons";

export interface IconMetrics {
  /** The icon's box in points. */
  size: number;
  /** The outline's stroke width, in units of the icon's 24 unit grid. */
  stroke: number;
}

/** The size and stroke of icons inside a control. Default: 16 px at 1.75. */
export const IconContext = createContext<IconMetrics>({ size: 16, stroke: 1.75 });

interface Common {
  /** Overrides the containing control's size, in points. */
  size?: number;
  /** Overrides the containing control's stroke width (grid units). */
  stroke?: number;
  /** Names the icon for assistive technology when it carries meaning alone; otherwise it is hidden. */
  label?: string;
  className?: string;
  testID?: string;
}
export type IconProps = Common & ({ icon: FilledIcon; filled?: boolean } | { icon: IconData; filled?: false });

export function Icon({ icon, filled, size, stroke, label, className, testID }: IconProps) {
  const m = useContext(IconContext);
  const s = size ?? m.size;
  return (
    <icon
      glyph={icon}
      filled={!!filled}
      stroke={stroke ?? m.stroke}
      style={{ w: s, h: s, shrink: 0 }}
      className={className}
      testID={testID}
      role={label ? "image" : "none"}
      aria-label={label}
    />
  );
}
