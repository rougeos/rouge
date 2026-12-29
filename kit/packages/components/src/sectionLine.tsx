// The hairline above a row or a part of a Section (sectionRow.tsx, sectionPart.tsx): 12 pt in from
// the panel's edges, between two rows and in neither, so that it hides while the row on either side
// of it is pressed. Hidden by ink, its point kept, so nothing moves. Above a marked row it is a point
// of the mark, from edge to edge: rows marked together are one tint, with no panel showing between
// them. The first of a panel has none.
import { useContext, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { SectionPlaceContext } from "./section-context.ts";

//
// Props.
//

export interface SectionLineProps {
  readonly isMarked: boolean;
  readonly testID: string | undefined;
}

//
// Style.
//

const Line = tiwi.view`
  h-px
  shrink-0

  ${{
    plain: `
      mx-3
      bg-line-0
      adjacent-active:bg-transparent
    `,
    marked: "bg-accent-tint",
  }}
`;

//
// Component.
//

export const SectionLine: FC<SectionLineProps> = props => {
  const { isMarked, testID } = props;
  const place = useContext(SectionPlaceContext);

  return place === "first" || place === "only" ? null : <Line role="none" $plain={!isMarked} $marked={isMarked} testID={testID} />;
};
