// Light, dark, or the one that fits the time of day (T372): three pictures of this desktop as it will
// be, with its own wallpaper and accent, that share the row's whole width (owner, 2026-12-28: "The
// light/dark appearance previews are kind of bad, and we leave tons of white space to the right").
// Automatic is one desktop, light on its left half and dark on its right. Nothing changes under the
// pointer.
import { useRef, type FC } from "react";
import type { HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Pressable, Row } from "@rouge-kit/components";
import { DesktopPicture } from "./desktopPicture.tsx";
import { strings } from "./strings.ts";
import { useRowWidth } from "./useRowWidth.ts";

//
// Constants.
//

const GAP = 12;
// The chosen one's ring: 2 points, and 2 of room inside it.
const RING = 4;

const MODES = [
  { value: "light", label: strings.light },
  { value: "dark", label: strings.dark },
  { value: "auto", label: strings.automatic },
] as const;

//
// Props.
//

interface ModeChooserProps {
  readonly label: string;
  readonly value: string;
  readonly wallpaper: string;
  readonly accent: string;
  readonly testID: string;
  readonly onChange: (value: string) => void;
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
`;

//
// Component.
//

export const ModeChooser: FC<ModeChooserProps> = props => {
  const { label, value, wallpaper, accent, testID, onChange } = props;
  const room = useRef<HostNode>(null);
  const width = useRowWidth(room) + 2 * RING;
  const w = Math.floor((width - 2 * GAP) / MODES.length) - 2 * RING;
  const h = Math.round(w * 0.64);
  const desktop = (isDark: boolean) => <DesktopPicture wallpaper={wallpaper} w={w} h={h} unit={w / 174} isDark={isDark} accent={accent} />;

  return (
    <Room ref={room} role="none">
      <Layout role="radiogroup" aria-label={label} testID={testID}>
        {MODES.map((m) => (
          <Choice key={m.value} label={m.label} testID={`${testID}-${m.value}`} onPress={() => onChange(m.value)}>
            <Frame role="none" $chosen={m.value === value}>
              <Picture role="none" style={{ w, h }}>
                {desktop(m.value === "dark")}
                {m.value === "auto" ? (
                  <Half role="none" style={{ abs: [w / 2, 0], w: w / 2, h }}>
                    <Half role="none" style={{ abs: [-w / 2, 0], w, h }}>{desktop(true)}</Half>
                  </Half>
                ) : null}
              </Picture>
            </Frame>
            <Name>{m.label}</Name>
          </Choice>
        ))}
      </Layout>
    </Room>
  );
};
