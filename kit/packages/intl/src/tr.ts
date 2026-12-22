// `<Tr>`: the English text of a text element, written where it is shown (D95). The build replaces
// each `<Tr>` with its message value (an id, the English in MF2, the named values and the
// elements of its markup), so this component is what draws only where the build did not run:
// the children as written, in English.
import type { FC, ReactNode } from "react";

//
// Props.
//

interface TrProps {
  readonly children: ReactNode;
  /** Replaces the id the build makes from the English and its context. */
  readonly id?: string;
  /** Tells two equal English texts apart ("verb", "state"); part of the id. */
  readonly context?: string;
  /** For the translator only; not part of the id, so fixing a note keeps the translations. */
  readonly note?: string;
}

//
// Component.
//

export const Tr: FC<TrProps> = props => {
  const { children } = props;

  return children;
};
