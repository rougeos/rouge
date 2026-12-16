// Types for the run-time merge (runtime.mjs).
export declare function twm(...parts: unknown[]): object | undefined;
export declare function twreg(table: Record<string, object>): void;
/** Compiled away by the build step; this only runs if it missed one. */
export declare function tw(strings: TemplateStringsArray, ...values: unknown[]): object | undefined;
