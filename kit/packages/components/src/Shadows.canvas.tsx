// Shadows: each token on a plain box, spaced so no two shadows meet, for test/shadows-vs-browser.mjs
// to compare with a browser's rendering of the same CSS values.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column, Text } from "./layout.tsx";
import { WindowFrame } from "./Window.tsx";
const Line = tiwi.view`flex flex-row items-start gap-[280px]`;

const Pad = tiwi.view`px-[140px] pt-[60px] pb-[180px]`;
const Box = tiwi.view`w-24 h-16 rounded-xl bg-surface-1 ${{
  token: { xs: "shadow-xs", sm: "shadow-sm", lg: "shadow-lg", floating: "shadow-floating", dialog: "shadow-dialog" },
}}`;
export const SHADOW_TOKENS = ["xs", "sm", "lg", "floating", "dialog"] as const;

// Shadows: choose. The same menu-like popup (12 px continuous corners, surface-1, a 0.5 px line-2
// hairline, 28 px rows) under four shadows, for the owner to pick the popup's. Each label gives
// the exact CSS. A: the token popups use today; B: the floating token (the motion entry's
// dropdown uses it, the likely one judged too strong); C and D: lighter, in the manner of
// classic macOS menus, a soft short shadow with the hairline doing the separating. Each shadow is
// a literal variant of the template (classes handed over at run time are not compiled).
const CHOICES = [
  ["A · shadow-lg (menus today)", "0 10 15 −3 black 10%, 0 4 6 −4 black 10%", "a"],
  ["B · shadow-floating (floating panels)", "0 24 72 black 28%, 0 8 24 black 16%", "b"],
  ["C · soft and short", "0 4 12 black 12%, 0 1 3 black 8%", "c"],
  ["D · faint", "0 2 8 black 8%", "d"],
] as const;
const Stage = tiwi.view`flex flex-row items-start gap-12 px-12 pt-12 pb-32`;
const Choice = tiwi.view`flex flex-col gap-3 w-64`;
const Popup = tiwi.view`flex flex-col w-48 p-1 rounded-xl corner-continuous bg-surface-1 border-hairline border-line-2 ${{
  shadow: {
    a: "shadow-lg",
    b: "shadow-[0_24px_72px_rgb(0_0_0/0.28),0_8px_24px_rgb(0_0_0/0.16)]",
    c: "shadow-[0_4px_12px_rgb(0_0_0/0.12),0_1px_3px_rgb(0_0_0/0.08)]",
    d: "shadow-[0_2px_8px_rgb(0_0_0/0.08)]",
  },
}}`;
const Item = tiwi.view`flex flex-row items-center h-7 px-2`;
export const ShadowChoice = entry("Shadows: choose", () => (
  <Stage>
    {CHOICES.map(([name, css, cls]) => (
      <Choice key={name}>
        <Column $gap="1">
          <Text $weight="medium">{name}</Text>
          <Text $tone="secondary">{css}</Text>
        </Column>
        <Popup $shadow={cls} role="menu" aria-label={name}>
          {["Rename", "Duplicate", "Move to…", "Delete"].map((t) => <Item key={t}><Text>{t}</Text></Item>)}
        </Popup>
      </Choice>
    ))}
  </Stage>
), { group: "Components/Popup surface", size: "content" });

export const ShadowTokens = entry("Shadow tokens", () => (
  <Pad>
    <Line>
      {SHADOW_TOKENS.map((t) => <Box key={t} $token={t} role="image" aria-label={`shadow@${t}`} />)}
    </Line>
  </Pad>
), { group: "Components/Foundations", size: "content" });

// Window shadows in dark, before and after (T127). After: the window frame as it draws itself now
// (Window.tsx: shadow-window-dark when active, shadow-window-dark-inactive when not, under dark;
// light unchanged). Before: the same frame's shape and edge under the old shadows (shadow-dialog
// active, shadow-lg inactive, the same in both appearances). Over a dark and a mid backdrop, so the
// outline and the lift show where a dark window meets a dark wallpaper, and where it meets a light
// one. test/shadows-window.mjs reads the pixels outside each window's bottom edge.
const Backdrop = tiwi.view`flex flex-row gap-[120px] px-[100px] pt-[60px] pb-[130px] ${{ tone: { dark: "bg-[#1e1e1e]", mid: "bg-[#6b7280]" } }}`;
const OldWindow = tiwi.view`flex flex-col items-center pt-3 w-60 h-36 rounded-window corner-continuous bg-chrome ring-[0.5px] ring-line-2 ${{ shadow: { active: "shadow-dialog", inactive: "shadow-lg" } }}`;
const Caption = tiwi.text`text-xs text-secondary`;
export const WindowShadows = entry("Window shadows: dark, before and after", () => (
  <view className="flex flex-col">
    {(["dark", "mid"] as const).map((tone) => (
      <Backdrop key={tone} $tone={tone} testID={`shadow-backdrop-${tone}`}>
        {([true, false] as const).map((active) => (
          <view key={String(active)} className="flex flex-row gap-[120px]">
            <view className="flex flex-col gap-2">
              <Caption>{`Before, ${active ? "active" : "inactive"}`}</Caption>
              <OldWindow $shadow={active ? "active" : "inactive"} testID={`shadow-before-${active ? "active" : "inactive"}-${tone}`}>
                <Text $weight="semibold">Before</Text>
              </OldWindow>
            </view>
            <view className="flex flex-col gap-2">
              <Caption>{`After, ${active ? "active" : "inactive"}`}</Caption>
              <WindowFrame title="After" active={active} width={240} height={144} layout="unified" testID={`shadow-after-${active ? "active" : "inactive"}-${tone}`} />
            </view>
          </view>
        ))}
      </Backdrop>
    ))}
  </view>
), { group: "Components/Foundations", size: "content" });
