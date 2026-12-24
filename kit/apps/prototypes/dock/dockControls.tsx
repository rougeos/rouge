// The switches of the dock's round (T780): one question each, at most two answers, the agent's pick
// first. Above the screen, so that they cover nothing of what is judged.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, type Text } from "@rouge-kit/intl";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import { WALLPAPER_CHOICES } from "../materials/tint-switches.ts";
import { FOLDER_LAYOUTS, MARKS, MINIMIZED_PLACES, PRESENCES, SECOND_PRESSES, SIZES, TINTS, type DockChoices } from "./dock-choices.ts";

//
// Props.
//

interface DockControlsProps {
  readonly choices: DockChoices;
  readonly onChange: (change: Partial<DockChoices>) => void;
}

interface QuestionProps<V extends string> {
  readonly label: Text;
  readonly options: { value: V; label: Text }[];
  readonly value: V;
  readonly testID: string;
  readonly onChange: (value: V) => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  flex-wrap
  gap-4
`;

const Cell = tiwi(Column)`
  items-start
  gap-1
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

function Question<V extends string>(props: QuestionProps<V>) {
  const { label, options, value, testID, onChange } = props;
  return (
    <Cell>
      <Label>{label}</Label>
      <SegmentedControl label={label} options={options} value={value} size="small" testID={testID} onChange={onChange} />
    </Cell>
  );
}

export const DockControls: FC<DockControlsProps> = props => {
  const { choices, onChange } = props;
  return (
    <Layout>
      <Question label={t`Size`} options={SIZES} value={choices.size} testID="dock-choose-size" onChange={size => onChange({ size })} />
      <Question label={t`The dock is`} options={PRESENCES} value={choices.presence} testID="dock-choose-presence" onChange={presence => onChange({ presence })} />
      <Question label={t`Pressing the app in front`} options={SECOND_PRESSES} value={choices.secondPress} testID="dock-choose-second" onChange={secondPress => onChange({ secondPress })} />
      <Question label={t`Mark of a running app`} options={MARKS} value={choices.mark} testID="dock-choose-mark" onChange={mark => onChange({ mark })} />
      <Question label={t`A minimized window goes to`} options={MINIMIZED_PLACES} value={choices.minimized} testID="dock-choose-minimized" onChange={minimized => onChange({ minimized })} />
      <Question label={t`A pinned folder opens as`} options={FOLDER_LAYOUTS} value={choices.folder} testID="dock-choose-folder" onChange={folder => onChange({ folder })} />
      <Question label={t`Wallpaper tint on the dock`} options={TINTS} value={choices.tint} testID="dock-choose-tint" onChange={tint => onChange({ tint })} />
      <Question label={t`Wallpaper`} options={WALLPAPER_CHOICES} value={choices.wallpaper} testID="dock-choose-wallpaper" onChange={wallpaper => onChange({ wallpaper })} />
    </Layout>
  );
};
