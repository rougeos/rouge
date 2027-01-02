# Thumbnails of wallpapers

**State: proposal, nothing built** (T372).

The owner, 2026-12-30: "We might want to generate thumbnails of wallpapers that we store in cache
so that we don't resize live when opening this page."

## What opening the page costs today

`Image` decodes each file on the renderer's own threads, straight to the size of its box
([images.md](../images.md)). That is off the frame's path, but it is done again at each opening,
and a strip asks for every picture in it, also those scrolled out of sight.

Measured with the 35 photos of the prototype (about 2,560 pixels wide, 42 MB of JPEG), each in a box
of 144 by 90 points at scale 2, drawn off screen on the development Mac, three runs each. The
machine was busy (load average 24 at the end), so the times are rough.

| What is opened | First picture | All 35 | Memory of the process |
| --- | --- | --- | --- |
| The photos as they are | 68 to 95 ms | 0.8 to 1.2 s | 119 to 131 MB more |
| Thumbnails of 288 by 180 pixels made beforehand | 23 to 31 ms | 36 to 52 ms | 27 to 29 MB more |

Not measured: our own system, and its software painter. Pictures as large as a camera makes them
would cost more than these.

## The proposal

One way for Files and for wallpapers. Files already keeps thumbnails
([D507](../../../decisions/D507-files-thumbnail-storage.md),
[D513](../../../decisions/D513-app-data-cache-and-temporary-folders.md),
[D558](../../../decisions/D558-files-thumbnail-budget.md)): its store (`apps/files/src/thumbnailStore.ts`)
and its queue move to `@rouge-kit/pictures`, and each app keeps a file of its own.

- **What makes them.** `readPixels`, the sandboxed picture helper that Files uses
  ([pictures.md](pictures.md)). A picture that a person adds is one that nobody vouches for.
- **Sizes.** The strip's box, 144 by 90 points, at the screen's scale: 144 by 90 pixels at 1x,
  288 by 180 at 2x, and 216 by 135 at 1.5x. Filled and cropped, as drawn. The one or two large
  previews at the top of the page are decoded from the file, as today.
- **Where.** `thumbnails.sqlite` in Settings' cache folder. History and backups skip it.
- **When one is made.** The first time its place in a strip comes into sight, a few at a time, and
  nothing at sign-in.
- **When one is made anew.** When the file is not the one it was made from (its size, its times or
  its place on the disk changed), or when another scale asks for another size.
- **How it is cleared.** The oldest go first past 32 MB, about 150 pictures at 2x. The whole file can
  be deleted at any time, and it is empty after a restore.
- **Before one is there.** The box in the picture's main color, from the list that ships with the
  pictures, or gray for a person's own. Nothing moves when the picture arrives.

## Left to settle

- The pictures that ship with the system could bring their thumbnails, made when the image is
  built: no wait the first time, for a few megabytes on the image.
- 32 MB is a guess. Files' 100 MB is for every folder a person opens.
- On macOS and in the canvas there is no helper, so the prototype keeps decoding the files.
