// Automatic, light or dark (T372): three pictures of this desktop as it will be, with its wallpaper
// and accent, that share the row's whole width. Automatic is one desktop, light on its left half and
// dark on its right. Nothing changes under the pointer.
import { useRef, type FC } from "react";
import { useViewSize, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Pressable, Row } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";
import type { AppearanceSettings } from "@rouge-kit/system";
import { DesktopPicture, type DesktopPictureProps } from "./desktopPicture.tsx";

//
// Constants.
//

const GAP = 12;
// The chosen one's ring: 2 points, and 2 of room inside it.
const RING = 4;
// A section's row in the window as it opens; used until the row is measured.
const FIRST_WIDTH = 548;

//
// Props.
//

export interface ModeChooserProps {
  readonly label: Text;
  /** Undefined is automatic. */
  readonly value: AppearanceSettings["colorScheme"];
  readonly desktop: DesktopPictureProps["desktop"];
  readonly accent: string;
  readonly testID: string;
  readonly onChange: (value: AppearanceSettings["colorScheme"]) => void;
}

//
// Style.
//

// What is measured: the row as it is given, whatever the pictures in it are.
const Room = tiwi(Column)`
  w-full
  min-w-0
`;

// The pictures start and end where the row's text does: the room for their rings is outside.
const Layout = tiwi(Row)`
  -mx-1
  gap-3
`;

const Choice = tiwi(Pressable)`
  flex
  flex-col
  flex-1
  min-w-0
  items-center
  gap-1.5
  rounded-[11px]
  corner-continuous
  focus-visible:ring-2
  ring-focus-ring
`;

const Frame = tiwi.view`
  p-0.5
  rounded-[11px]
  corner-continuous
  border-2
  border-transparent

  ${{
    chosen: "border-accent",
  }}
`;

const Picture = tiwi.view`
  relative
  rounded-lg
  corner-continuous
  overflow-hidden
`;

const Half = tiwi.view`
  absolute
  overflow-hidden
`;

const Name = tiwi.text`
  text-xs
  text-primary
  text-center
  whitespace-normal
`;

//
// Component.
//

export const ModeChooser: FC<ModeChooserProps> = props => {
  const { label, value, desktop, accent, testID, onChange } = props;
  const room = useRef<HostNode>(null);
  const width = (useViewSize(room)?.width ?? FIRST_WIDTH) + 2 * RING;
  const modes = [
    { id: "auto", scheme: undefined, name: t`Automatic` },
    { id: "light", scheme: "light", name: t`Light` },
    { id: "dark", scheme: "dark", name: t`Dark` },
  ] as const;
  const w = Math.floor((width - 2 * GAP) / modes.length) - 2 * RING;
  const h = Math.round(w * 0.64);
  const unit = w / 174;

  return (
    <Room ref={room} role="none">
      <Layout role="radiogroup" aria-label={label} focusGroup focusFollows testID={testID}>
        {modes.map(({ id, scheme, name }) => {
          const choose = () => onChange(scheme);
          return (
            <Choice key={id} label={name} isPressed={scheme === value} isSelected={scheme === value} keys={["Enter"]}
              testID={`${testID}-${id}`} onPress={choose} onKeyDown={choose}>
              <Frame role="none" $chosen={scheme === value}>
                <Picture role="none" style={{ w, h }}>
                  <DesktopPicture desktop={desktop} w={w} h={h} unit={unit} isDark={id === "dark"} accent={accent} />
                  {id === "auto" ? (
                    <Half role="none" style={{ abs: [w / 2, 0], w: w / 2, h }}>
                      <Half role="none" style={{ abs: [-w / 2, 0], w, h }}>
                        <DesktopPicture desktop={desktop} w={w} h={h} unit={unit} isDark accent={accent} />
                      </Half>
                    </Half>
                  ) : null}
                </Picture>
              </Frame>
              <Name>{name}</Name>
            </Choice>
          );
        })}
      </Layout>
    </Room>
  );
};
