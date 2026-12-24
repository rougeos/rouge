// A surface with the same content held off its edges, for the recipes of the spacing page (T454): a
// panel, a page, a box of text.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Text } from "@rouge-kit/intl";
import { Column } from "@rouge-kit/components";
import { SpaceMark } from "./spaceMark.tsx";

//
// Props.
//

interface RecipeEdgeProps {
  /** The space at the sides, and above and below, in points. */
  readonly sides: number;
  readonly ends: number;
  readonly text: Text;
}

//
// Style.
//

const Surface = tiwi(Column)`
  relative
  w-[220px]
  rounded-xl
  corner-continuous
  bg-surface-3
  ring-[0.5px]
  ring-line-1
`;

const Words = tiwi.text`
  text-xs
  text-primary
  whitespace-normal
`;

//
// Component.
//

export const RecipeEdge: FC<RecipeEdgeProps> = props => {
  const { sides, ends, text } = props;
  return (
    <Surface style={{ pl: sides, pr: sides, pt: ends, pb: ends }}>
      <Words>{text}</Words>
      <SpaceMark value={ends} left={0} top={0} right={0} height={ends} number="end" />
      <SpaceMark value={ends} left={0} bottom={0} right={0} height={ends} number="end" />
      <SpaceMark value={sides} left={0} top={0} bottom={0} width={sides} number="below" />
      <SpaceMark value={sides} right={0} top={0} bottom={0} width={sides} number="below" />
    </Surface>
  );
};
