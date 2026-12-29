// A part of a Section that is no row: a chart, a bar with its key, a picture (T1630). It takes its
// place on the panel as a row does: the line above it, the panel's corners where it is first or
// last, and the mark of a search. It gives what is in it the rows' inset at the sides and 12 pt
// above and below, so that its edges are on the rows' text's. What it says to a screen reader is
// its content's: the part itself says nothing.
import { useContext, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { SectionPlaceContext } from "./section-context.ts";
import { SectionLine } from "./sectionLine.tsx";

//
// Props.
//

export interface SectionPartProps {
  /** A search led here: a tint of the accent behind the part. */
  readonly isMarked?: boolean;
  readonly testID?: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  px-3
  py-3
  corner-continuous

  ${{
    place: {
      first: "rounded-t-lg",
      middle: "",
      last: "rounded-b-lg",
      only: "rounded-lg",
    },
    marked: "bg-accent-tint",
  }}
`;

//
// Component.
//

export const SectionPart: FC<SectionPartProps> = props => {
  const { isMarked = false, testID, children } = props;
  const place = useContext(SectionPlaceContext);

  return (
    <>
      <SectionLine isMarked={isMarked} testID={testID && `${testID}-line`} />
      <Layout role="none" $place={place} $marked={isMarked} testID={testID}>
        {children}
      </Layout>
    </>
  );
};
