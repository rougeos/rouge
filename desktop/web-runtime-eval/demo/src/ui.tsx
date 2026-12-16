// Shared components, written as a web developer would: function components, Tailwind classes, DOM elements.
import type { ReactNode } from "react";

export const cn = (...v: (string | false | null | undefined)[]) => v.filter(Boolean).join(" ");

export function Button({ label, onPress, testID, variant = "plain", disabled, className }: {
  label: string;
  onPress?: () => void;
  testID?: string;
  variant?: "plain" | "primary" | "danger";
  disabled?: boolean;
  className?: string;
}) {
  return (
    <button
      data-testid={testID}
      disabled={disabled}
      onClick={onPress}
      className={cn(
        "flex items-center justify-center h-8 px-3 rounded-lg text-sm font-medium transition duration-150 active:scale-95 focus-visible:ring-2 ring-accent disabled:opacity-40",
        variant === "primary" && "bg-accent hover:bg-violet-600 text-white",
        variant === "plain" && "bg-surface hover:bg-raised border border-line text-ink",
        variant === "danger" && "bg-rose-500 hover:bg-rose-600 text-white",
        className,
      )}
    >
      {label}
    </button>
  );
}

export function Card({ title, children, className }: { title?: string; children: ReactNode; className?: string }) {
  return (
    <section className={cn("flex flex-col gap-3 p-4 rounded-xl bg-surface border border-line shadow-sm", className)}>
      {title ? <h2 className="text-xs font-semibold tracking-wide text-muted">{title}</h2> : null}
      {children}
    </section>
  );
}

export function Field(props: { value: string; onChangeText: (v: string) => void; placeholder?: string; testID?: string; label?: string; onSubmit?: (v: string) => void; className?: string }) {
  return (
    <input
      data-testid={props.testID}
      aria-label={props.label ?? props.placeholder}
      value={props.value}
      onChange={(e) => props.onChangeText(e.target.value)}
      onKeyDown={(e) => { if (e.key === "Enter") props.onSubmit?.(props.value); }}
      placeholder={props.placeholder}
      className={cn("h-9 px-3 rounded-lg bg-canvas border border-line text-sm text-ink outline-none focus:border-accent", props.className)}
    />
  );
}
