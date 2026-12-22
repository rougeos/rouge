// `<Ordinal>`, inside `<Tr>`: the forms of a sentence by a rank (1st, 2nd, 3rd), `#` standing for
// it. The build lifts it into the message's `.match`; this draws only where the build did not run.
import type { FC, ReactNode } from "react";
import { chooseForm } from "./forms.ts";
import { ENGLISH } from "./language.ts";
import type { PluralProps } from "./plural.ts";

//
// Component.
//

export const Ordinal: FC<PluralProps> = props => {
  const { value } = props;
  const form = chooseForm("ordinal", value, props as unknown as Record<string, ReactNode>);

  return typeof form === "string" ? form.replaceAll("#", ENGLISH.number(value, "integer")) : form;
};
