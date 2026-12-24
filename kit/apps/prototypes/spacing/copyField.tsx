// A text field for the spacing review (T454): a still copy of the library's (textInput.tsx), whose
// text stands its size's side padding from the field's edge, or 1 pt further in as today, because
// the library adds the padding to the border.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Text } from "@rouge-kit/intl";
import { Row, useMetrics, type ControlSize } from "@rouge-kit/components";
import { useMeasures } from "./measures.ts";
import { SpaceMark } from "./spaceMark.tsx";

//
// Props.
//

interface CopyFieldProps {
  readonly text: Text;
  readonly size: ControlSize;
}

//
// Style.
//

const Box = tiwi(Row)`
  relative
  w-full
`;

const Field = tiwi(Row)`
  items-center
  w-full
  corner-continuous
  border
  bg-surface-2
  border-line-0
  text-primary-solid
`;

const Value = tiwi.text`
  truncate
`;

//
// Component.
//

export const CopyField: FC<CopyFieldProps> = props => {
  const { text, size } = props;
  const m = useMetrics(size);
  const side = m.pad + useMeasures().fieldExtra;
  return (
    <Box>
      <Field role="none" style={{ h: m.height, radius: m.radius, size: m.text, lh: m.line, pl: side - 1, pr: side - 1 }}>
        <Value style={m.lower > 0 ? { pt: m.lower * 2 } : { pb: -m.lower * 2 }}>{text}</Value>
      </Field>
      <SpaceMark value={side} change="fieldExtra" left={0} top={0} width={side} height={m.height} number="above" />
    </Box>
  );
};
