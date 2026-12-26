// Messages', Notes' and a mail app's sidebars side by side at one width, as they are passed to the
// list today and with the one standard row (T1593).
import { useState, type FC } from "react";
import { SegmentedControl, SelectionLookContext } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { CONVERSATIONS, MAIL, NOTES } from "./items.ts";
import { SidebarPane } from "./sidebarPane.tsx";

//
// Props.
//

interface SidebarCompareProps {
  /** The sidebars' width: Messages' 280, or a narrow one. */
  readonly width: number;
  readonly defaultRow?: "today" | "standard";
  readonly defaultLines?: "pick" | "1" | "2";
  readonly defaultFocus?: "focused" | "unfocused";
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-4
`;

const Switches = tiwi.view`
  flex
  flex-row
  gap-4
`;

const Panes = tiwi.view`
  flex
  flex-row
  gap-4
`;

//
// Component.
//

export const SidebarCompare: FC<SidebarCompareProps> = props => {
  const { width, defaultRow = "standard", defaultLines = "pick", defaultFocus = "focused" } = props;
  const [row, setRow] = useState(defaultRow);
  const [lines, setLines] = useState(defaultLines);
  const [focus, setFocus] = useState(defaultFocus);
  const isToday = row === "today";
  const isFocused = focus === "focused";
  // The pick: one line under the title, and in Mail the body's first words under the subject.
  const subtitleLines = lines === "2" ? 2 : 1;
  const mailLines = lines === "1" ? 1 : 2;

  return (
    <Page role="none">
      <Switches role="none">
        <SegmentedControl label="Rows" options={[{ value: "today", label: "Today" }, { value: "standard", label: "Standard" }]} value={row} onChange={setRow} testID="side-row" />
        <SegmentedControl label="Preview lines" options={[{ value: "pick", label: "Pick" }, { value: "1", label: "1 Line" }, { value: "2", label: "2 Lines" }]} value={lines} isDisabled={isToday} onChange={setLines} testID="side-lines" />
        <SegmentedControl label="Selection" options={[{ value: "focused", label: "Focused" }, { value: "unfocused", label: "Not Focused" }]} value={focus} onChange={setFocus} testID="side-focus" />
      </Switches>
      <SelectionLookContext.Provider value={{ focus: isFocused }}>
        <Panes role="none">
          <SidebarPane name="Messages" items={CONVERSATIONS} selected="theo" width={width} isToday={isToday} subtitleLines={subtitleLines} isTodayOnTitle testID="side-messages" />
          <SidebarPane name="Notes" items={isToday ? NOTES.map(({ accessory, ...note }) => note) : NOTES} selected="kitchen" width={width} isToday={isToday} subtitleLines={subtitleLines} todayRowHeight={46} isTodayInset testID="side-notes" />
          <SidebarPane name="Mail" items={MAIL} selected="ada" width={width} isToday={isToday} subtitleLines={mailLines} testID="side-mail" />
        </Panes>
      </SelectionLookContext.Provider>
    </Page>
  );
};
