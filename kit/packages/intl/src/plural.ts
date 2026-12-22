// `<Plural>`, inside `<Tr>`: the forms of a sentence by a number, `#` standing for it. The build
// lifts it into the message's `.match`, so that a translator sees whole sentences. This draws
// only where the build did not run: the English form for the number.
import type { FC, ReactNode } from "react";
import { chooseForm } from "./forms.ts";
import { ENGLISH } from "./language.ts";

//
// Props.
//

export interface PluralProps {
  readonly value: number;
  /** Exactly that number: `_0` for zero (a prop cannot be named `0`). */
  readonly [exact: `_${number}`]: ReactNode;
  readonly zero?: ReactNode;
  readonly one?: ReactNode;
  readonly two?: ReactNode;
  readonly few?: ReactNode;
  readonly many?: ReactNode;
  /** Required: another language may need it where English does not. */
  readonly other: ReactNode;
}

//
// Component.
//

export const Plural: FC<PluralProps> = props => {
  const { value } = props;
  const form = chooseForm("plural", value, props as unknown as Record<string, ReactNode>);

  return typeof form === "string" ? form.replaceAll("#", ENGLISH.number(value, "integer")) : form;
};
