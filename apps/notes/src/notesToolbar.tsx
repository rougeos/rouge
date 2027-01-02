import type { FC } from "react";
import { Find, ToggleSidebar, useCommand, useCommandHandler } from "@rouge-kit/commands";
import { IconButton, SearchField, Toolbar, ToolbarSpace, ToolbarTitle } from "@rouge-kit/components";
import { panelLeft, squarePen } from "@rouge-kit/icons";
import { plural, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Checklist, NewNote } from "./commands.ts";

//
// Props.
//

interface NotesToolbarProps {
  readonly count: number;
  readonly canCreate: boolean;
  /** A note is open, whose lines can be made a checklist. */
  readonly hasNote: boolean;
  readonly showsList: boolean;
  readonly search: {
    readonly value: string;
    readonly onChange: (value: string) => void;
  };
  readonly testID: string;
  readonly onToggleList: () => void;
  readonly onCreate: () => void;
  readonly onChecklist: () => void;
}

//
// Style.
//

const SearchBox = tiwi.view`
  w-[180px]
  shrink
`;

//
// Component.
//

export const NotesToolbar: FC<NotesToolbarProps> = props => {
  const { count, canCreate, hasNote, showsList, search, testID, onToggleList, onCreate, onChecklist } = props;
  useCommandHandler(NewNote, onCreate, { isEnabled: canCreate });
  useCommandHandler(Checklist, onChecklist, { isEnabled: hasNote });
  useCommandHandler(ToggleSidebar, onToggleList, { title: showsList ? t`Hide Note List` : t`Show Note List` });
  const create = useCommand(NewNote);

  return (
    <Toolbar label={t`Notes`} testID={testID}>
      <IconButton
        label={showsList ? t`Hide note list` : t`Show note list`}
        icon={panelLeft}
        testID={`${testID}-toggle`}
        onPress={onToggleList}
      />
      <ToolbarTitle
        title={t`Notes`}
        subtitle={t`${plural(count, { one: "# note", other: "# notes" })} on this device`}
        testID={`${testID}-title`}
      />
      <ToolbarSpace />
      <SearchBox>
        <SearchField
          value={search.value}
          label={t`Search Notes`}
          placeholder={t`Search`}
          variant="light"
          findCommand={Find}
          testID={`${testID}-search`}
          onChange={search.onChange}
        />
      </SearchBox>
      <IconButton
        label={create.title}
        icon={squarePen}
        isDisabled={!create.isEnabled}
        shortcut={create.shortcut}
        testID={`${testID}-new`}
        onPress={() => create.invoke()}
      />
    </Toolbar>
  );
};
