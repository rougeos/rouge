// The photos to choose from as wallpapers, to scroll through (T2788): nothing to press, no knobs.
import { entry } from "@rouge-kit/canvas";
import { listedPhotos } from "./listedPhotos.ts";
import { WallpaperGallery } from "./wallpaperGallery.tsx";

export const PhotosToChooseFrom = entry("Wallpapers: photos to choose from", () => (
  <WallpaperGallery photos={listedPhotos()} testID="wallpaper-gallery" />
), { group: "Prototypes/Wallpapers", size: "content", padding: 48 });
