// The launcher's field: a magnifier and a large text input with no border, which is the top of the
// panel and not a control in it. It has the focus from the start, and nothing else in the panel ever
// takes it. The keys in `keys` go to the panel before the field's own editing.
import type { FC } from "react";
import { Icon, Row } from "@rouge-kit/components";
import { search } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { KeyDownEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface LauncherFieldProps {
  readonly text: string;
  readonly keys: string[];
  /** The test id of the selected app, which a screen reader follows. */
  readonly activeID: string | undefined;
  readonly testID: string;
  readonly onChangeText: (text: string) => void;
  readonly onKey: (e: KeyDownEvent) => void;
  /** The panel has the keyboard no more. */
  readonly onBlur: () => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  shrink-0
  h-14
  gap-3
  px-4
  text-secondary
`;

const Input = tiwi.input`
  grow
  min-w-0
  bg-transparent
  border-0
  outline-none
  text-[22px]
  leading-[26px]
  text-primary
  placeholder:text-placeholder
  selection:bg-selection
`;

//
// Component.
//

export const LauncherField: FC<LauncherFieldProps> = props => {
  const { text, keys, activeID, testID, onChangeText, onKey, onBlur } = props;

  return (
    <Layout role="none">
      <Icon icon={search} size={22} stroke={1.75} />
      <Input
        autoFocus
        role="textbox"
        aria-label={t`Search`}
        aria-activedescendant={activeID}
        placeholder={t`Search`}
        value={text}
        keys={keys}
        testID={testID}
        onChangeText={onChangeText}
        onKeyDown={onKey}
        onBlur={onBlur}
      />
    </Layout>
  );
};
