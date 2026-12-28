// The icons of the sample apps, for the canvas: our approved icons in turn, as the pictures that
// AppIcon draws, since a canvas decodes no file.
import { approvedIcon, type ApprovedApp } from "@rouge-kit/components/canvas-icons";
import type { DecodedImage } from "@rouge-kit/react";

const APPS: readonly ApprovedApp[] = ["Files", "Browser", "Mail", "Messages", "Calendar", "Notes", "Photos", "Music", "Videos", "Terminal", "Settings", "Passwords", "Agents", "Store"];

/** The same number gives the same picture. */
export function sampleIcon(number: number): DecodedImage {
  return approvedIcon(APPS[number % APPS.length]!);
}
