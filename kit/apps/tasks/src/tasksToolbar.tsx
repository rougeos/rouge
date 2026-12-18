// The Tasks app's toolbar: its name and count, the filter, New Task and the search.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { IconButton, SearchField, SegmentedControl, Toolbar, ToolbarSpace, ToolbarTitle } from "@rouge-kit/components";
import { squarePen } from "@rouge-kit/icons";
import type { Filter } from "./store.ts";
import { strings } from "./strings.ts";
import type { TasksState } from "./tasks-state.ts";

//
// Constants.
//

const FILTERS: { value: Filter; label: string }[] = [
  { value: "all", label: strings.all },
  { value: "in-progress", label: strings.inProgress },
  { value: "queued", label: strings.queued },
  { value: "done", label: strings.done },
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
  return (
    <Toolbar label={strings.appName} testID={`${testID}-toolbar`}>
      <ToolbarTitle title={strings.appName} subtitle={strings.count(state.total)} testID={`${testID}-title`} />
      <ToolbarSpace />
      <SegmentedControl label={strings.show} value={state.filter} onChange={state.setFilter} options={FILTERS} testID={`${testID}-filter`} />
      {/* A task needs an area: without a list of areas there is nothing to choose from. */}
      <IconButton icon={squarePen} label={strings.newTask} isDisabled={!state.areas.length} onPress={() => state.setNewOpen(true)} testID={`${testID}-new`} />
      <SearchBox role="none"><SearchField variant="light" value={state.search} onChange={state.setSearch} testID={`${testID}-search`} /></SearchBox>
    </Toolbar>
  );
};

