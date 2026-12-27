// The rows of a Section, or several of them together: each child is told its place on the panel,
// from which it takes its line and its corners (section.tsx, sectionRow.tsx; T1589).
//
// Section does this for its own children. A component that returns several rows (the networks,
// the apps, the accounts it reads) returns them in `<SectionRows>`, which takes its own place and
// hands places on, at any depth: its first child is first only if it is itself first, its last is
// last only if it is itself last.
import { Children, Fragment, isValidElement, useContext, type FC, type ReactNode } from "react";
import { SectionPlaceContext, type SectionPlace } from "./section-context.ts";

//
// Constants.
//

/** The rows among `children`, arrays and fragments opened, each with a key of its own: what is
 *  false or absent is left out. */
function rowsOf(children: ReactNode, prefix = ""): { readonly key: string; readonly row: ReactNode }[] {
  return Children.toArray(children).flatMap((c, i) => {
    const key = `${prefix}${isValidElement(c) ? c.key : i}`;
    return isValidElement<{ children?: ReactNode }>(c) && c.type === Fragment ? rowsOf(c.props.children, key) : [{ key, row: c }];
  });
}

/** The place of a row that is first, last, both or neither. */
function placeOf(isFirst: boolean, isLast: boolean): SectionPlace {
  if (isFirst && isLast) {
    return "only";
  }
  return isFirst ? "first" : isLast ? "last" : "middle";
}

//
// Props.
//

export interface SectionRowsProps {
  /** SectionRow elements, or components that draw one row or a `<SectionRows>`. */
  readonly children: ReactNode;
}

//
// Component.
//

export const SectionRows: FC<SectionRowsProps> = props => {
  const { children } = props;
  const own = useContext(SectionPlaceContext);
  const rows = rowsOf(children);

  return rows.map(({ key, row }, i) => (
    <SectionPlaceContext.Provider key={key} value={placeOf(i === 0 && (own === "first" || own === "only"), i === rows.length - 1 && (own === "last" || own === "only"))}>
      {row}
    </SectionPlaceContext.Provider>
  ));
};
