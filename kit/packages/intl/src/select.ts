// `<Select>`, inside `<Tr>`: the variants of a sentence whose grammar changes with a state or a
// grammatical gender. Typed by its value: with `status: "online" | "away"`, a misspelt case is a
// type error, and `other` is always required (another language may need it). The build lifts it
// into the message's `.match`; this draws only where the build did not run.
//
// When each state is just a different word, separate messages chosen in code are simpler:
// `{isOnline ? <Tr>Online</Tr> : <Tr>Offline</Tr>}`.
import type { ReactNode } from "react";
import { chooseForm } from "./forms.ts";

//
// Props.
//

// A mapped type, not an interface: its cases are the value's own.
type SelectProps<T extends string> = { readonly value: T; readonly other: ReactNode } & { readonly [K in T]?: ReactNode };

//
// Component.
//

export function Select<T extends string>(props: SelectProps<T>): ReactNode {
  const { value } = props;

  return chooseForm("select", value, props as unknown as Record<string, ReactNode>);
}
