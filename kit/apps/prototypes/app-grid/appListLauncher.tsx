// The app grid launcher's fourth candidate (D, T204), after KDE's Kickoff, Windows 11's "All"
// list and macOS 26's Apps view in its list form: no grid, a plate over the dock, 720 by 560, with
// a search field across its top and, under it, the automatic categories in a sidebar beside every
// app in one alphabetical list. The list is the library's List, a template list, so a hundred and
// fifty apps (or a thousand) cost the rows in view; the category and the text filter it together.
// The field has the keyboard when it opens: typing filters, Return opens the list's selected app
// (the first match until the arrows move it), Escape clears the text, then leaves. Tab goes to
// the sidebar and the list; in the list, Up and Down move, Return opens, Escape leaves. A press
// outside the plate leaves. Nothing changes on hover (the library's rows).
import { useMemo, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { search } from "@rouge-kit/icons";
import type { KeyDownEvent } from "@rouge-kit/react";
import { Column, List, Row, Sidebar, TextInput } from "@rouge-kit/components";
import { CATEGORY_ORDER, filterApps, type AppSet, type Category, type LauncherApp } from "./apps.ts";
import { strings } from "./strings.ts";

//
// Props.
//

interface AppListLauncherProps {
  readonly set: AppSet;
  /** Cases only: what it opens with. */
  readonly initialQuery?: string;
  readonly testID: string;
  readonly onOpen: (app: LauncherApp) => void;
  readonly onClose: () => void;
}

//
// Style.
//

// The press area that leaves: under the plate, its sibling, so that a press on the plate between
// its parts does not leave.
const Backdrop = tiwi.view`
  absolute
  inset-0
`;

const Plate = tiwi(Column)`
  absolute
  bottom-[84px]
  start-[360px]
  w-[720px]
  h-[560px]
  gap-3
  p-3
  rounded-[18px]
  corner-continuous
  bg-frosted-2
  backdrop-blur-popup
  border-hairline
  border-line-1
  shadow-floating
`;

const Body = tiwi(Row)`
  grow
  min-h-0
  gap-3
`;

const Side = tiwi(Column)`
  w-[232px]
  shrink-0
`;

const Main = tiwi(Column)`
  grow
  min-w-0
  min-h-0
`;

//
// Component.
//

export const AppListLauncher: FC<AppListLauncherProps> = props => {
  const { set, initialQuery = "", testID, onOpen, onClose } = props;
  const [query, setQuery] = useState(initialQuery);
  const [category, setCategory] = useState<Category | "all">("all");
  const [picked, setPicked] = useState<string | undefined>(undefined);
  const shown = useMemo(() => filterApps(set.apps.filter(a => category === "all" || a.category === category), query), [set, category, query]);
  const selected = shown.find(a => a.id === picked) ?? shown[0];
  const sections = useMemo(() => [{
    id: "categories",
    items: [
      { id: "all", label: strings.everything, badge: set.apps.length },
      ...CATEGORY_ORDER.map(c => ({ id: c, label: strings.category[c], badge: set.apps.filter(a => a.category === c).length })).filter(i => i.badge > 0),
    ],
  }], [set]);

  const filter = (text: string) => {
    setQuery(text);
    setPicked(undefined);
  };

  const escape = () => {
    if (query !== "") {
      filter("");
    } else {
      onClose();
    }
  };

  const open = () => {
    if (selected) {
      onOpen(selected);
    }
  };

  return (
    <>
      <Backdrop role="none" focusable={false} testID={`${testID}-backdrop`} onPress={onClose} />
      <Plate role="dialog" aria-label={strings.apps} focusable={false} testID={testID}>
        <TextInput
          label={strings.searchApps}
          placeholder={strings.search}
          value={query}
          spelling="off"
          leading={search}
          isClearable
          shouldAutoFocus
          size="large"
          testID={`${testID}-search`}
          onChange={filter}
          onSubmit={open}
          onCancel={escape}
        />
        <Body role="none">
          <Side role="none">
            <Sidebar
              label={strings.categories}
              sections={sections}
              selected={category}
              onSelect={id => {
                setCategory(id as Category | "all");
                setPicked(undefined);
              }}
              testID={`${testID}-categories`}
            />
          </Side>
          <Main
            role="none"
            keys={["Enter", "Escape"]}
            onKeyDown={(e: KeyDownEvent) => (e.key === "Enter" ? open() : onClose())}
          >
            <List
              label={strings.allApps}
              items={shown.map(a => ({ id: a.id, title: a.name, subtitle: strings.category[a.category], icon: a.icon }))}
              selected={selected ? [selected.id] : []}
              emptyText={strings.noMatch(query)}
              className="grow"
              testID={`${testID}-list`}
              onSelectionChange={ids => setPicked(ids[0])}
            />
          </Main>
        </Body>
      </Plate>
    </>
  );
};
