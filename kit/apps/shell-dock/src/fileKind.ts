// What kind of file a name says it is, for its icon and for whether it is worth asking for a picture
// (T774). What the file is, only the picture helper decides, from its content.
import type { FileKind } from "@rouge-kit/components";
import type { PictureFormat } from "@rouge-kit/pictures";

//
// Constants.
//

const ENDINGS: Readonly<Record<FileKind, string>> = {
  text: "txt md rtf odt doc docx pages log",
  pdf: "pdf",
  image: "jpg jpeg png webp avif gif jxl tif tiff bmp svg heic heif ico psd",
  video: "mp4 m4v mov mkv webm avi mpg mpeg ogv",
  audio: "mp3 m4a aac flac wav ogg oga opus aiff",
  sheet: "csv ods xls xlsx numbers",
  slides: "odp ppt pptx key",
  code: "ts tsx js jsx mjs json css html htm rs py sh c h cpp go java rb toml yaml yml xml",
  archive: "zip gz tgz tar xz zst bz2 7z rar iso img deb rpm dmg",
};

const KINDS = new Map(Object.entries(ENDINGS).flatMap(([kind, endings]) => endings.split(" ").map(ending => [ending, kind as FileKind])));

/** The pictures that are asked for, which are those that Files shows (apps/files, fileKinds.ts). */
const FORMATS: Readonly<Record<string, PictureFormat>> = { jpg: "jpeg", jpeg: "jpeg", png: "png", avif: "avif", svg: "svg" };

/** What browsers put after the name of a file that is not whole yet. */
const ARRIVING = /\.(part|partial|crdownload|download|opdownload)$/i;

//
// Functions.
//

/** By its name a download that is under way. */
export const isArriving = (name: string): boolean => ARRIVING.test(name);

/** One that is not whole yet has the kind that it will be. Undefined for one of no kind that we know. */
export const fileKind = (name: string): FileKind | undefined => KINDS.get(ending(name.replace(ARRIVING, "")));

/** The format that its picture is read as; undefined: none is asked for. */
export const pictureFormat = (name: string): PictureFormat | undefined => FORMATS[ending(name)];

const ending = (name: string): string => {
  const dot = name.lastIndexOf(".");
  return dot <= 0 ? "" : name.slice(dot + 1).toLowerCase();
};
