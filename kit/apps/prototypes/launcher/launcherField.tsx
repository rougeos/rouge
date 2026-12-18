// The launcher's query field (T143): a magnifier and a large, borderless text input that is the
// top of the panel, not a control in it, as in every launcher read for launcher.md. The library's
// search field is a toolbar control (20 to 28 pt, a border, Escape that only clears), so this one
// is the prototype's own. It gives the launcher the arrows, Return, Escape and Tab
// (LAUNCHER_KEYS) before its own editing; everything else is typing.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { search } from "@rouge-kit/icons";
import type { KeyDownEvent } from "@rouge-kit/react";
import { Icon, Row } from "@rouge-kit/components";
import { LAUNCHER_KEYS } from "./useLauncher.ts";
import type { LauncherDesign } from "./launcherResults.tsx";

//
// Constants.
//

const ICON_SIZE: Record<LauncherDesign, number> = { center: 22, menu: 16, top: 18 };

//
// Props.
//

interface LauncherFieldProps {
  readonly design: LauncherDesign;
  readonly value: string;
  readonly label: string;
  /** The live launcher's field takes the focus when it appears; the pictures' do not. */
  readonly shouldAutoFocus?: boolean;
  readonly testID: string;
  readonly onChangeText: (text: string) => void;
  readonly onKey: (e: KeyDownEvent) => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  shrink-0
  text-secondary

  ${{
    design: {
      center: `
        h-14
        gap-3
        px-4
      `,
      menu: `
        h-10
        gap-2
        px-3
      `,
      top: `
        h-12
        gap-2.5
        px-4
      `,
    },
  }}
`;

const Input = tiwi.input`
  grow
  min-w-0
  bg-transparent
  border-0
  outline-none
  text-primary
  placeholder:text-placeholder
  selection:bg-selection

  ${{
    design: {
      center: `
        text-[22px]
        leading-7
      `,
      menu: `
        text-base
      `,
      top: `
        text-lg
      `,
    },
  }}
`;

//
// Component.
//

export const LauncherField: FC<LauncherFieldProps> = props => {
  const { design, value, label, shouldAutoFocus, testID, onChangeText, onKey } = props;

  return (
    <Layout role="none" $design={design}>
      <Icon icon={search} size={ICON_SIZE[design]} stroke={1.75} />
      <Input
        role="textbox"
        aria-label={label}
        placeholder={label}
        value={value}
        autoFocus={shouldAutoFocus}
        keys={LAUNCHER_KEYS}
        testID={testID}
        $design={design}
        onChangeText={onChangeText}
        onKeyDown={onKey}
      />
    </Layout>
  );
};
