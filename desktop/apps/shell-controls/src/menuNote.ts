import type { MenuItem } from "@rouge-kit/components";

/** A line of a status menu that says something and takes no press. */
export const menuNote = (value: string, label: string): MenuItem => ({ value, label, isDisabled: true });

/** The least width of the menus whose names come and go as they are open, Wi-Fi's and Bluetooth's,
 *  under the bar and under a tile (T2748): a network's name of some 27 letters, or a device's of some
 *  20 with its battery, changes nothing. */
export const DEVICE_MENU_WIDTH = 280;
