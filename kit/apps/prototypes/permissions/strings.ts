// The first-start dialog's words, English and a German draft (to see that longer texts fit). The
// app's own reason is in cases.ts: it is the app's text, never ours.
export type Word = "files" | "camera" | "microphone" | "location" | "notifications";

export interface PermissionStrings {
  readonly openTitle: string;
  readonly moreTitle: string;
  readonly from: (source: string) => string;
  readonly publishedBy: (publisher: string) => string;
  readonly confirmed: string;
  readonly warning: string;
  readonly words: Record<Word, string>;
  readonly appSays: (reason: string) => string;
  readonly asksTo: (name: string, source: string) => string;
  readonly asksNothing: (name: string, source: string) => string;
  readonly nowAsksTo: (name: string) => string;
  readonly filesNextTime: (name: string) => string;
  readonly noPermissions: string;
  readonly failed: string;
  readonly dontOpen: string;
  readonly open: string;
  readonly notNow: string;
  readonly done: string;
  readonly wantsMicrophone: (name: string) => string;
  readonly dontAllow: string;
  readonly allow: string;
}

export const english: PermissionStrings = {
  openTitle: "Open This App?",
  moreTitle: "This App Asks for More",
  from: source => `From ${source}`,
  publishedBy: publisher => `Published by ${publisher}, confirmed`,
  confirmed: "Publisher confirmed",
  warning: "Nobody has confirmed who publishes this app.",
  words: {
    files: "See and change all your files",
    camera: "Record video with the camera",
    microphone: "Record sound with the microphone",
    location: "Know where you are",
    notifications: "Send you notifications",
  },
  appSays: reason => `The app says: “${reason}”`,
  asksTo: (name, source) => `${name}, from ${source}, asks to:`,
  asksNothing: (name, source) => `${name}, from ${source}, asks for no permissions.`,
  nowAsksTo: name => `${name} now also asks to:`,
  filesNextTime: name => `${name} can use your files the next time you open it.`,
  noPermissions: "Asks for no permissions",
  failed: "Not saved. Try again.",
  dontOpen: "Don’t Open",
  open: "Open",
  notNow: "Not Now",
  done: "Done",
  wantsMicrophone: name => `${name} wants to record sound with the microphone`,
  dontAllow: "Don’t Allow",
  allow: "Allow",
};

export const german: PermissionStrings = {
  openTitle: "Diese App öffnen?",
  moreTitle: "Diese App möchte mehr",
  from: source => `Von ${source}`,
  publishedBy: publisher => `Herausgegeben von ${publisher}, bestätigt`,
  confirmed: "Herausgeber bestätigt",
  warning: "Niemand hat bestätigt, wer diese App herausgibt.",
  words: {
    files: "Alle Ihre Dateien ansehen und ändern",
    camera: "Mit der Kamera Videos aufnehmen",
    microphone: "Mit dem Mikrofon Ton aufnehmen",
    location: "Wissen, wo Sie sind",
    notifications: "Ihnen Mitteilungen senden",
  },
  appSays: reason => `Die App sagt: „${reason}“`,
  asksTo: (name, source) => `${name} von ${source} möchte:`,
  asksNothing: (name, source) => `${name} von ${source} möchte keine Berechtigungen.`,
  nowAsksTo: name => `${name} möchte jetzt außerdem:`,
  filesNextTime: name => `${name} kann Ihre Dateien beim nächsten Öffnen verwenden.`,
  noPermissions: "Möchte keine Berechtigungen",
  failed: "Ihre Auswahl wurde nicht gesichert. Versuchen Sie es noch einmal.",
  dontOpen: "Nicht öffnen",
  open: "Öffnen",
  notNow: "Nicht jetzt",
  done: "Fertig",
  wantsMicrophone: name => `${name} möchte mit dem Mikrofon Ton aufnehmen`,
  dontAllow: "Nicht erlauben",
  allow: "Erlauben",
};
