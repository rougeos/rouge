// A text area for the spacing review (T454): a still copy of the library's (textArea.tsx), three
// lines tall at the regular size. Its first line is where a one-line field's is, or 3 pt lower as
// today.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr } from "@rouge-kit/intl";
import { Column, useMetrics } from "@rouge-kit/components";
import { useMeasures } from "./measures.ts";
import { SpaceMark } from "./spaceMark.tsx";

//
// Constants.
//

const LINES = 3;

//
// Style.
//

const Box = tiwi(Column)`
  relative
  w-full
`;

const Area = tiwi(Column)`
  w-full
  corner-continuous
  border
  bg-surface-2
  border-line-0
  text-primary-solid
`;

const Value = tiwi.text`
  whitespace-normal
`;

//
// Component.
//

export const CopyTextArea: FC = () => {
  const s = useMeasures();
  const m = useMetrics("regular");
  const side = m.pad + s.fieldExtra;
  const height = LINES * m.line + 2 * s.areaTop;
  // The one-line field's text is lowered to sit on the device pixels; so is the area's beside it.
  const lower = s.areaTop === (m.height - m.line) / 2 ? m.lower : 0;
  return (
    <Box>
      <Area role="none" style={{ h: height, radius: m.radius, size: m.text, lh: m.line, pl: side - 1, pr: side - 1, pt: s.areaTop - 1 + lower }}>
        <Value><Tr>Figures for the third quarter, with the two corrections from Monday.</Tr></Value>
      </Area>
      <SpaceMark value={side} change="fieldExtra" left={0} top={0} width={side} height={height} number="above" />
      <SpaceMark value={s.areaTop} change="areaTop" left={0} top={0} right={0} height={s.areaTop} number="end" />
      <SpaceMark value={s.areaTop} change="areaTop" left={0} bottom={0} right={0} height={s.areaTop} number="end" />
    </Box>
  );
};
