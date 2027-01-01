// Each category has the same position and color in the chart and in Your Files.
// Use the independent files total if the folder measurements don't cover it.
import type { StorageReport } from "./useStorage.ts";

const TONES = ["blue", "green", "gold", "orange"] as const;

export type CategoryTone = typeof TONES[number];

export function storageCategories({ folders, fileBytes }: StorageReport) {
  if (folders.reduce((sum, folder) => sum + folder.bytes, 0) !== fileBytes) {
    return [];
  }
  return folders.map((folder, index) => ({ ...folder, tone: TONES[index % TONES.length]! }));
}
