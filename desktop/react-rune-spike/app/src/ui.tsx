// Shared components, written as an outside developer would: function components, Tailwind classes.
import { cn } from "./cn";
import type { ReactNode } from "react";

export function Button({ label, onPress, testID, variant = "plain", disabled, className }: {
  label: string;
  onPress?: () => void;
  testID?: string;
  variant?: "plain" | "primary" | "danger";
  disabled?: boolean;
  className?: string;
}) {
  return (
    <view
      testID={testID}
      role="button"
      aria-label={label}
      disabled={disabled}
      onPress={disabled ? undefined : onPress}
      className={cn(
        "flex items-center justify-center h-8 px-3 rounded-lg transition duration-150 active:scale-95 focus-visible:ring-2 ring-accent disabled:opacity-40",
        variant === "primary" && "bg-accent hover:bg-violet-600 text-white",
        variant === "plain" && "bg-surface hover:bg-raised border border-line text-ink",
        variant === "danger" && "bg-rose-500 hover:bg-rose-600 text-white",
        className,
      )}
    >
      <text className="text-sm font-medium">{label}</text>
    </view>
  );
}

export function Card({ title, children, className }: { title?: string; children: ReactNode; className?: string }) {
  return (
    <view className={cn("flex flex-col gap-3 p-4 rounded-xl bg-surface border border-line shadow-sm", className)}>
      {title ? <text className="text-xs font-semibold tracking-wide text-muted">{title}</text> : null}
      {children}
    </view>
  );
}

export function Field(props: { value: string; onChangeText: (v: string) => void; placeholder?: string; testID?: string; label?: string; onSubmit?: (v: string) => void; className?: string }) {
  return (
    <input
      testID={props.testID}
      aria-label={props.label ?? props.placeholder}
      value={props.value}
      onChangeText={props.onChangeText}
      onSubmit={props.onSubmit}
      placeholder={props.placeholder}
      className={cn("h-9 px-3 rounded-lg bg-canvas border border-line text-sm text-ink focus:border-accent", props.className)}
    />
  );
}
