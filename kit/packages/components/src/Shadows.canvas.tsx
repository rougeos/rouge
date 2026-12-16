// Shadows: each token on a plain box, spaced so no two shadows meet, for test/shadows-vs-browser.mjs
// to compare with a browser's rendering of the same CSS values.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column, Text } from "./layout.tsx";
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
