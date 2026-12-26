// Back named after the page it goes to (T545, pattern D): "‹ Wi‑Fi". A long name is cut at 136 pt. The
// name changes at once, not with the cross-fade: a Button's label is a text and cannot hold a CrossFade
// (known since T532; a task only if the owner leans to this pattern).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Back, useCommand } from "@rouge-kit/commands";
import { Button, Row } from "@rouge-kit/components";
import { chevronLeft } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { HeaderLook } from "./headerLook.ts";

//
// Props.
//

interface ParentButtonProps {
  readonly look: HeaderLook;
  readonly parentTitle: string;
  /** In the window's bar, where a button's background is the toolbar's (white in light). */
  readonly isInToolbar: boolean;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  shrink-0
  max-w-[136px]
`;

//
// Component.
//

export const ParentButton: FC<ParentButtonProps> = props => {
  const { look, parentTitle, isInToolbar, testID } = props;
  const back = useCommand(Back);
  const isPlain = look.backFill === "plain";

  return (
    <Layout role="none">
      <Button size={look.controlSize} variant={isPlain || isInToolbar ? "light" : "base"} isBare={isPlain} icon={chevronLeft} label={t`Back to ${parentTitle}`} shortcut={back.shortcut} isDisabled={!back.isEnabled} testID={testID} onPress={() => back.invoke()}>
        {parentTitle}
      </Button>
    </Layout>
  );
};
