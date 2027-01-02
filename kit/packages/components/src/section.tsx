// A titled group of rows, for settings and forms: an optional title, the rows on a rounded panel
// with a hairline between them, and an optional note under it. The look the owner saw on Settings'
// Storage page and asked for in the library (2026-12-26, T1589; first piece of T279's forms). The
// rows are SectionRow (sectionRow.tsx), and what is no row is a SectionPart (sectionPart.tsx). The title and the note start where the rows' text does, 12 pt
// in from the panel's edge: one left edge down a page (owner, 2026-12-26, T372).
//
// The section tells each row its place, so no row is told that it is the first, also when a row
// is there only sometimes (`{hasCache && <SectionRow />}`). Arrays and fragments are opened.
// Each other element counts as one row: a component that draws several returns them in
// `<SectionRows>` (sectionRows.tsx), and one that draws nothing would leave a line or a square
// corner behind, so leave an absent row out where the section is written.
import type { FC, ReactNode } from "react";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { SectionPlaceContext } from "./section-context.ts";
import { SectionRows } from "./sectionRows.tsx";

//
// Props.
//

export interface SectionProps {
  /** Above the panel; names the group for assistive technology. */
  readonly title?: Text;
  /** Under the panel, in the secondary ink. */
  readonly note?: Text;
  /** The note says how something stands (what a service did, what is under way): a screen reader
   *  is told when it changes or comes, once. */
  readonly isStatus?: boolean;
  readonly testID?: string;
  /** SectionRow and SectionPart elements, or components that draw one of them or a `<SectionRows>`. */
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-1.5
  w-full
`;

const Title = tiwi.text`
  px-3
  text-xs
  font-semibold
  text-primary
  whitespace-normal
`;

const Panel = tiwi(Column)`
  w-full
  rounded-2xl
  corner-continuous
  bg-fill-1
`;

const Note = tiwi.text`
  px-3
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const Section: FC<SectionProps> = props => {
  const { title, note, isStatus, testID, children } = props;

  return (
    <Layout role={title === undefined ? "none" : "group"} aria-label={title} testID={testID}>
      {title !== undefined && <Title role="heading">{title}</Title>}
      <Panel role="none" testID={testID && `${testID}-panel`}>
        {/* A section starts over, also inside a row's popover. */}
        <SectionPlaceContext.Provider value="only">
          <SectionRows>{children}</SectionRows>
        </SectionPlaceContext.Provider>
      </Panel>
      {note !== undefined && <Note role={isStatus ? "status" : undefined} testID={testID && `${testID}-note`}>{note}</Note>}
    </Layout>
  );
};
