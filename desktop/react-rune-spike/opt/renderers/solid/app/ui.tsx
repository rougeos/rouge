// app/src/ui.tsx in Solid: the same classes and props. Props are read through `props.x` (not
// destructured) so they stay reactive; `children` is resolved where it is placed.
import { Show, type JSX } from "solid-js";
import { cn } from "../../../../app/src/cn";

export function Button(props: { label: string; onPress?: () => void; testID?: string; variant?: "plain" | "primary" | "danger"; disabled?: boolean; className?: any }) {
  const variant = () => props.variant ?? "plain";
  return (
    <view
      testID={props.testID}
      role="button"
      aria-label={props.label}
      disabled={props.disabled}
      onPress={props.disabled ? undefined : props.onPress}
      className={cn(
        "flex items-center justify-center h-8 px-3 rounded-lg transition duration-150 active:scale-95 focus-visible:ring-2 ring-accent disabled:opacity-40",
        variant() === "primary" && "bg-accent hover:bg-violet-600 text-white",
        variant() === "plain" && "bg-surface hover:bg-raised border border-line text-ink",
        variant() === "danger" && "bg-rose-500 hover:bg-rose-600 text-white",
        props.className,
      )}
    >
      <text className="text-sm font-medium">{props.label}</text>
    </view>
  );
}

export function Card(props: { title?: string; children: JSX.Element; className?: any }) {
  return (
    <view className={cn("flex flex-col gap-3 p-4 rounded-xl bg-surface border border-line shadow-sm", props.className)}>
      <Show when={props.title}><text className="text-xs font-semibold tracking-wide text-muted">{props.title}</text></Show>
      {props.children}
    </view>
  );
}

export function Field(props: { value: string; onChangeText: (v: string) => void; placeholder?: string; testID?: string; label?: string; onSubmit?: (v: string) => void; className?: any }) {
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
