// Types for the run-time half of tailwind-rune (plain JavaScript in the React layer).
declare module "tailwind-rune/runtime" {
  export function twm(...parts: unknown[]): object | undefined;
  export function twreg(table: Record<string, object>): void;
  /** Compiled away by the build step; this only runs if it missed one. */
  export function tw(strings: TemplateStringsArray, ...values: unknown[]): object | undefined;
}
