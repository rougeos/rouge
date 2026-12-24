// The Tasks app's toolbar: its name and count, the filter, New Task and the search.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { useCommand, useCommandHandler } from "@rouge-kit/commands";
import { IconButton, SearchField, SegmentedControl, Toolbar, ToolbarSpace, ToolbarTitle } from "@rouge-kit/components";
import { squarePen } from "@rouge-kit/icons";
import { NewTask } from "./commands.ts";
import type { Filter } from "./store.ts";
import { plural, t, type Text } from "@rouge-kit/intl";
import type { TasksState } from "./tasks-state.ts";

//
// Constants.
//

const FILTERS: { value: Filter; label: Text }[] = [
  { value: "all", label: t`All` },
  { value: "in-progress", label: t`In Progress` },
  { value: "queued", label: t`Queued` },
  { value: "done", label: t`Done` },
];

//
// Props.
//

interface TasksToolbarProps {
  readonly state: TasksState;
  readonly testID: string;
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

export const TasksToolbar: FC<TasksToolbarProps> = props => {
  const { state, testID } = props;
  const isReports = state.view === "reports";
  // A task needs an area: without a list of areas there is nothing to choose from.
  const canCreate = state.areas.length > 0;
  useCommandHandler(NewTask, () => state.setNewOpen(true), { isEnabled: canCreate });
  // The button is drawn from the same value as the command's state: behind the dialog, where the
  // command is out of reach, it stays as it is.
  const newTask = useCommand(NewTask);
  return (
    <Toolbar label={t`Tasks`} testID={`${testID}-toolbar`}>
      <ToolbarTitle title={t`Tasks`} subtitle={t`${plural(state.total, { one: "# task", other: "# tasks" })}`} testID={`${testID}-title`} />
      <ToolbarSpace />
      {/* The filter and the search are the tasks': in Reports they wait, drawn. */}
      <SegmentedControl label={t`Show`} value={state.filter} options={FILTERS} isDisabled={isReports} testID={`${testID}-filter`} onChange={state.setFilter} />
      <IconButton icon={squarePen} label={newTask.title} isDisabled={!canCreate} onPress={() => newTask.invoke()} testID={`${testID}-new`} />
      <SearchBox role="none"><SearchField variant="light" value={state.search} isDisabled={isReports} testID={`${testID}-search`} onChange={state.setSearch} /></SearchBox>
    </Toolbar>
  );
};

