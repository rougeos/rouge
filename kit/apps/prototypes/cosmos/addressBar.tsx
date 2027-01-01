// With the tabs across the top: Back, Forward and Reload, and an address that stays. A draft belongs
// to this profile's tab (T2240): the owner keys the bar by both.
import { useState, type FC, type Ref } from "react";
import { Column, CommandIconButton, NavigationButtons, Row, TextInput } from "@rouge-kit/components";
import { bookmark, bookmarkCheck, globe, house, pin, pinOff, rotateCw } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Reload, SavedPageAgain, ToggleBookmark, TogglePin } from "./commands.ts";

//
// Props.
//

interface AddressBarProps {
  readonly address: string;
  /** The pinned tab has gone on from its saved page. */
  readonly isAway: boolean;
  readonly isBookmarked: boolean;
  readonly isPinned: boolean;
  readonly fieldRef: Ref<HostNode>;
  /** Goes to what was typed; false where there is no such page. */
  readonly onGo: (value: string) => boolean;
}

//
// Style.
//

const Layout = tiwi(Row)`
  shrink-0
  items-center
  gap-2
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
  const { address, isAway, isBookmarked, isPinned, fieldRef, onGo } = props;
  const [draft, setDraft] = useState<string>();
  const [isUnknown, setIsUnknown] = useState(false);
  const reset = () => {
    setDraft(undefined);
    setIsUnknown(false);
  };

  return (
    <Layout role="none">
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
      <CommandIconButton command={ToggleBookmark} icon={isBookmarked ? bookmarkCheck : bookmark} testID="cosmos-bookmark" />
      <CommandIconButton command={TogglePin} icon={isPinned ? pinOff : pin} testID="cosmos-pin" />
    </Layout>
  );
};
