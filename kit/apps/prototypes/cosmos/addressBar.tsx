// With the tabs across the top: Back, Forward and Reload, an address that stays, and the bookmarks.
// A toolbar like the one above it, so that its controls are as large. A draft belongs
// to this profile's tab (T2240): the owner keys the bar by both.
import { useState, type FC, type ReactNode, type Ref } from "react";
import { Column, CommandIconButton, NavigationButtons, TextInput, Toolbar } from "@rouge-kit/components";
import { globe, house, pin, pinOff, rotateCw } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Reload, SavedPageAgain, TogglePin } from "./commands.ts";

//
// Props.
//

interface AddressBarProps {
  readonly address: string;
  /** The pinned tab has gone on from its saved page. */
  readonly isAway: boolean;
  readonly isPinned: boolean;
  readonly fieldRef: Ref<HostNode>;
  /** At the end: the bookmarks. */
  readonly children: ReactNode;
  /** Goes to what was typed; false where there is no such page. */
  readonly onGo: (value: string) => boolean;
}

//
// Style.
//

const Layout = tiwi(Column)`
  shrink-0
  px-2
  pb-2
`;

const Field = tiwi(Column)`
  flex-1
`;

//
// Component.
//

export const AddressBar: FC<AddressBarProps> = props => {
  const { address, isAway, isPinned, fieldRef, children, onGo } = props;
  const [draft, setDraft] = useState<string>();
  const [isUnknown, setIsUnknown] = useState(false);
  const reset = () => {
    setDraft(undefined);
    setIsUnknown(false);
  };

  return (
    <Layout role="none">
      <Toolbar label={t`Page`}>
        <NavigationButtons testID="cosmos-navigation" />
        <CommandIconButton command={Reload} icon={rotateCw} testID="cosmos-reload" />
        <Field
          role="none"
          onFocusWithin={hasFocus => {
            if (!hasFocus) {
              reset();
            }
          }}
        >
          <TextInput
            ref={fieldRef}
            label={t`Address`}
            placeholder={t`Search or Enter Address`}
            leading={globe}
            variant="light"
            spelling="off"
            value={draft ?? address}
            error={isUnknown ? t`There is no sample page at this address.` : undefined}
            initialSelection={{ start: 0, end: address.length }}
            testID="cosmos-address"
            onChange={value => {
              setDraft(value);
              setIsUnknown(false);
            }}
            onSubmit={value => {
              if (onGo(value)) {
                reset();
              } else {
                setIsUnknown(true);
              }
            }}
            onCancel={reset}
          />
        </Field>
        {isAway && <CommandIconButton command={SavedPageAgain} icon={house} testID="cosmos-saved" />}
        <CommandIconButton command={TogglePin} icon={isPinned ? pinOff : pin} testID="cosmos-pin" />
        {children}
      </Toolbar>
    </Layout>
  );
};
