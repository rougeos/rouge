import type { MenuEntry } from "@rouge-kit/components";

/** A line of a status menu that says something and takes no press. */
export const menuNote = (value: string, label: string): MenuEntry => ({ value, label, isDisabled: true });
