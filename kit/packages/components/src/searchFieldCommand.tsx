// A search field's Find command (searchField.tsx): the keyboard goes to the field, with its words
// selected. A component of its own, so that a field with no command needs no CommandWindow.
import type { FC, RefObject } from "react";
import { useCommandHandler, type Command } from "@rouge-kit/commands";
import { native, type HostNode } from "@rouge-kit/react";

//
// Props.
//

interface SearchFieldCommandProps {
  readonly command: Command;
  readonly field: RefObject<HostNode | null>;
  readonly isEnabled: boolean;
}

//
// Component.
//

export const SearchFieldCommand: FC<SearchFieldCommandProps> = props => {
  const { command, field, isEnabled } = props;
  useCommandHandler(command, () => {
    if (field.current) {
      native.focus(field.current);
      native.edit(field.current, "selectAll");
    }
  }, { isEnabled });
  return null;
};
