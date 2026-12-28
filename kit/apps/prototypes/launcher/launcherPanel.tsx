// The quick launcher's panel (T143), in each candidate's form: the field at its top and, once
// there is something to show, the results under a hairline (and, in A, the selected row's preview
// beside them). It draws what it is given: the state and the keys are useLauncher's, so the same
// panel shows the live launcher and the fixed cases.
//
// Ours, to judge in the canvas: A 680 pt wide (Spotlight's of 2014 to 2024), the field 56 pt with
// 22 pt text, the results 360 pt beside the preview, a 14 pt radius; B 440 pt hanging from the
// menu bar at its end, the field 40 pt with 16 pt text, square at the top as a menu from the bar;
// C 640 pt under the middle of the menu bar, the field 48 pt with 18 pt text. All on the popup
// material (bg-material over backdrop-material, a line-1 hairline) with the floating panel's shadow.
// It appears complete in its first frame and grows with its rows, without motion.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { KeyDownEvent } from "@rouge-kit/react";
import { Column, Row } from "@rouge-kit/components";
import { LauncherField } from "./launcherField.tsx";
import { LauncherPreview } from "./launcherPreview.tsx";
import { LauncherResults, type LauncherDesign } from "./launcherResults.tsx";
import { itemsOf, type LauncherAnswer } from "./useLauncher.ts";
import { strings } from "./strings.ts";

//
// Props.
//

interface LauncherPanelProps {
  readonly design: LauncherDesign;
  readonly text: string;
  readonly answer: LauncherAnswer;
  readonly selectedId: string | undefined;
  readonly shouldAutoFocus?: boolean;
  readonly testID: string;
  readonly onChangeText: (text: string) => void;
  readonly onKey: (e: KeyDownEvent) => void;
  readonly onPress: (id: string) => void;
}

//
// Style.
//

const Surface = tiwi(Column)`
  overflow-hidden
  bg-material
  backdrop-material
  border-hairline
  border-line-1
  corner-continuous
  shadow-floating

  ${{
    design: {
      center: `
        w-[680px]
        rounded-2xl
      `,
      menu: `
        w-[440px]
        rounded-b-xl
        border-t-0
      `,
      top: `
        w-[640px]
        rounded-b-2xl
        border-t-0
      `,
    },
  }}
`;

const Divider = tiwi.view`
  w-full
  h-[0.5px]
  shrink-0
  bg-line-1
`;

const Body = tiwi(Row)`
  w-full
  items-stretch
`;

const ResultsColumn = tiwi.view`
  w-[360px]
  shrink-0
`;

const Upright = tiwi.view`
  w-[0.5px]
  shrink-0
  bg-line-1
`;

const Empty = tiwi(Row)`
  w-full
  items-center
  justify-center

  ${{
    design: {
      center: "h-24",
      menu: "h-12",
      top: "h-16",
    },
  }}
`;

const EmptyText = tiwi.text`
  text-sm
  text-secondary
`;

//
// Component.
//

export const LauncherPanel: FC<LauncherPanelProps> = props => {
  const { design, text, answer, selectedId, shouldAutoFocus, testID, onChangeText, onKey, onPress } = props;
  const items = itemsOf(answer.sections);
  const isEmpty = items.length === 0;
  // "No Results" only once every source has answered; before that, nothing under the field.
  const saysNone = isEmpty && answer.isComplete && text.trim() !== "";
  const results = (
    <LauncherResults
      key={design}
      design={design}
      label={strings.results}
      seq={answer.seq}
      sections={answer.sections}
      selectedId={selectedId}
      testID={`${testID}-results`}
      onPress={onPress}
    />
  );

  return (
    <Surface role="dialog" aria-label={strings.launcher} testID={testID} $design={design}>
      <LauncherField
        design={design}
        value={text}
        label={strings.search}
        shouldAutoFocus={shouldAutoFocus}
        testID={`${testID}-field`}
        onChangeText={onChangeText}
        onKey={onKey}
      />
      {isEmpty && !saysNone ? null : <Divider role="none" />}
      {saysNone ? (
        <Empty role="none" $design={design}><EmptyText testID={`${testID}-none`}>{strings.noResults}</EmptyText></Empty>
      ) : isEmpty ? null : design === "center" ? (
        <Body role="none">
          <ResultsColumn role="none">{results}</ResultsColumn>
          <Upright role="none" />
          <LauncherPreview item={items.find((i) => i.id === selectedId)} />
        </Body>
      ) : results}
    </Surface>
  );
};
