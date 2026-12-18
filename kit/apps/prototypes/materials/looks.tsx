// The selection looks of T127 for everything inside (look-choices.ts).
import type { FC, ReactNode } from "react";
import { SelectionLookContext } from "@rouge-kit/components";
import { selectionLook, type LookChoice } from "./look-choices.ts";

//
// Props.
//

interface LooksProps {
  readonly looks: { list: LookChoice; sidebar: LookChoice };
  /** The lists are drawn as having the focus, whether they have it or not. */
  readonly hasFocus?: boolean;
  readonly children?: ReactNode;
}

//
// Component.
//

/** The lists' and sidebars' looks for everything inside. */
export const Looks: FC<LooksProps> = props => {
  const { looks, hasFocus, children } = props;
  return <SelectionLookContext.Provider value={{ list: selectionLook(looks.list), sidebar: selectionLook(looks.sidebar), focus: hasFocus }}>{children}</SelectionLookContext.Provider>;
};
