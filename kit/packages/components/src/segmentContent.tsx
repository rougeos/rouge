// What a segment of a SegmentedControl shows: its icon, its text, or both. The control draws it
// once in the segment and once, unseen, where the pill is laid out (segmentedPill.tsx), so that
// both are of one width.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { sourceOf } from "@rouge-kit/intl";
import { Icon } from "./icon.tsx";
import { useMetrics, labelStyle, type ControlSize } from "./scale.ts";
import type { SegmentOption } from "./segmentedControl.tsx";

//
// Types.
//

/** The color of a segment's text and icon. "dim" and "dimMaterial": the chosen segment in a
 *  toolbar, quiet in a window that is not the front one. */
export type SegmentInk = "rest" | "restMaterial" | "chosen" | "dim" | "dimMaterial" | "off";

//
// Props.
//

interface SegmentContentProps {
  readonly option: SegmentOption<string>;
  readonly size: ControlSize;
  /** None for what is not seen. */
  readonly ink: SegmentInk | undefined;
}

//
// Style.
//

// The ink is on the text and the icon themselves, with the pill's motion, so that the two change
// together: a color that a child only inherits lands at once.
const Glyph = tiwi(Icon)`
  motion-state

  ${{
    ink: {
      rest: `text-secondary`,
      restMaterial: `text-secondary-material`,
      chosen: `text-primary`,
      dim: `
        text-primary
        inactive:text-secondary
      `,
      dimMaterial: `
        text-primary
        inactive:text-secondary-material
      `,
      off: `text-disabled`,
    },
  }}
`;

const Label = tiwi.text`
  truncate-fade
  motion-state

  ${{
    ink: {
      rest: `text-secondary`,
      restMaterial: `text-secondary-material`,
      chosen: `text-primary`,
      dim: `
        text-primary
        inactive:text-secondary
      `,
      dimMaterial: `
        text-primary
        inactive:text-secondary-material
      `,
      off: `text-disabled`,
    },
  }}
`;

//
// Component.
//

export const SegmentContent: FC<SegmentContentProps> = props => {
  const { option, size, ink } = props;
  const m = useMetrics(size);

  return (
    <>
      {option.icon ? <Glyph icon={option.icon} size={m.icon} $ink={ink} /> : undefined}
      {option.isIconOnly && option.icon ? undefined : <Label key={sourceOf(option.label)} style={labelStyle(m)} $ink={ink}>{option.label}</Label>}
    </>
  );
};
