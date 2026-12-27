// A file or a folder that an operation of this package opened, as the app has it.
import type { NativeOpenedFile } from "@rouge-kit/react/platform";

/** A file or a folder open for reading, which whoever opened it closes. A `FileHandle` is one too. */
export interface OpenFile {
  /** Its descriptor, valid until `close`; -1 after it. Keep the object for as long as the number is
   *  used: a file whose object is dropped is closed. */
  readonly fd: number;
  /** Closes it. A second call does nothing. */
  readonly close: () => Promise<void>;
}

// A forgotten `close` is said in development, as Node says it of its own handles. The native module
// closes the file by itself.
const forgotten = process.env.NODE_ENV === "production" ? undefined : new FinalizationRegistry<string>(caller => {
  process.emitWarning(`${caller}: an open file was dropped without close(); close each file it opens`);
});

/** `caller` names the operation in the warning. */
export function openFile(native: NativeOpenedFile, caller: string): OpenFile {
  forgotten?.register(native, caller, native);
  return {
    get fd() {
      return native.fd;
    },
    close: () => {
      forgotten?.unregister(native);
      return native.close();
    },
  };
}
