// The shared components of app/src/ui.tsx, written as styled components (Tiwi's form). Same
// props, same rendering; compare with ui.tsx, which builds the same classes inline with cn().
import { tiwi } from "tiwi-rune";
import type { ReactNode } from "react";

const ButtonBox = tiwi.view`
  flex items-center justify-center h-8 px-3 rounded-lg
  transition duration-150 active:scale-95
  focus-visible:ring-2 ring-accent disabled:opacity-40

  ${{
    variant: {
      plain: "bg-surface hover:bg-raised border border-line text-ink",
      primary: "bg-accent hover:bg-violet-600 text-white",
      danger: "bg-rose-500 hover:bg-rose-600 text-white",
    },
    $defaultVariants: { variant: "plain" },
  }}
`;

const ButtonLabel = tiwi.text`text-sm font-medium`;

export function Button({ label, onPress, testID, variant, disabled, className }: {
  label: string;
  onPress?: () => void;
  testID?: string;
  variant?: "plain" | "primary" | "danger";
  disabled?: boolean;
  className?: string;
}) {
  return (
    <ButtonBox testID={testID} role="button" aria-label={label} disabled={disabled}
      onPress={disabled ? undefined : onPress} $variant={variant} className={className}>
      <ButtonLabel>{label}</ButtonLabel>
    </ButtonBox>
  );
}

const CardBox = tiwi.view`
  flex flex-col gap-3 p-4 rounded-xl
  bg-surface border border-line shadow-sm
`;

const CardTitle = tiwi.text`text-xs font-semibold tracking-wide text-muted`;

export function Card({ title, children, className }: { title?: string; children: ReactNode; className?: string }) {
  return (
    <CardBox className={className}>
      {title ? <CardTitle>{title}</CardTitle> : null}
      {children}
    </CardBox>
  );
}

const FieldInput = tiwi.input`
  h-9 px-3 rounded-lg bg-canvas border border-line
  text-sm text-ink focus:border-accent
`;

export function Field(props: { value: string; onChangeText: (v: string) => void; placeholder?: string; testID?: string; label?: string; onSubmit?: (v: string) => void; className?: string }) {
  return (
    <FieldInput testID={props.testID} aria-label={props.label ?? props.placeholder} value={props.value}
      onChangeText={props.onChangeText} onSubmit={props.onSubmit} placeholder={props.placeholder}
      className={props.className} />
  );
}

/** Body text; extended below and in the screens. */
export const Body = tiwi.text`text-sm text-ink`;
export const Muted = tiwi(Body)`text-muted`;
