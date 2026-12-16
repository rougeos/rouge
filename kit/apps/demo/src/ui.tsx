// Shared components, written as an outside developer would: function components styled with
// Tiwi-style styled components (`tiwi.view\`...\``), variants as `$` props.
import { tiwi } from "@rouge-kit/style";
import type { ReactNode } from "react";

/** Layout helpers used across the screens. */
export const Row = tiwi.view`flex`;
export const Column = tiwi.view`flex flex-col`;

const ButtonBox = tiwi.view`
  flex items-center justify-center h-8 px-3 rounded-lg transition duration-150 focus-visible:ring-2 ring-accent disabled:opacity-40
  ${{
    variant: {
      plain: "bg-surface hover:bg-raised active:bg-line border border-line text-ink",
      primary: "bg-accent hover:bg-violet-600 active:bg-violet-700 text-white",
      danger: "bg-rose-500 hover:bg-rose-600 active:bg-rose-700 text-white",
    },
    $defaultVariants: { variant: "plain" },
  }}
`;
const ButtonLabel = tiwi.text`text-sm font-medium`;

export function Button({ label, onPress, testID, variant = "plain", disabled, className }: {
  label: string;
  onPress?: () => void;
  testID?: string;
  variant?: "plain" | "primary" | "danger";
  disabled?: boolean;
  className?: string;
}) {
  return (
    <ButtonBox
      testID={testID}
      role="button"
      aria-label={label}
      disabled={disabled}
      onPress={disabled ? undefined : onPress}
      $variant={variant}
      className={className}
    >
      <ButtonLabel>{label}</ButtonLabel>
    </ButtonBox>
  );
}

const CardBox = tiwi.view`flex flex-col gap-3 p-4 rounded-xl bg-surface border border-line shadow-sm`;
const CardTitle = tiwi.text`text-xs font-semibold tracking-wide text-muted`;

export function Card({ title, children, className }: { title?: string; children: ReactNode; className?: string }) {
  return (
    <CardBox className={className}>
      {title ? <CardTitle>{title}</CardTitle> : null}
      {children}
    </CardBox>
  );
}

const FieldBox = tiwi.input`h-9 px-3 rounded-lg bg-canvas border border-line text-sm text-ink focus:border-accent`;

export function Field(props: { value: string; onChangeText: (v: string) => void; placeholder?: string; testID?: string; label?: string; onSubmit?: (v: string) => void; className?: string }) {
  return (
    <FieldBox
      testID={props.testID}
      aria-label={props.label ?? props.placeholder}
      value={props.value}
      onChangeText={props.onChangeText}
      onSubmit={props.onSubmit}
      placeholder={props.placeholder}
      className={props.className}
    />
  );
}

/** Text in the screens' two inks and sizes. */
export const Label = tiwi.text`
  text-sm text-ink
  ${{ tone: { muted: "text-muted", ink: "text-ink" }, size: { xs: "text-xs", sm: "text-sm", base: "text-base" } }}
`;
