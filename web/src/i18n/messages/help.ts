import {createRouteTranslations} from "../localeProvider";

const en = {
  "help.eyebrow": "Start-up help",
  "help.form.label": "Code shown on screen",
  "help.form.hint":
    "Enter the code from the bottom of the screen, such as A-1.20261224.2900 or E.",
  "help.form.placeholder": "A-1.20261224.2900",
  "help.form.submit": "Look up code",
  "help.form.clear": "Clear code",
  "help.form.otherHeading": "Check another code",

  "help.summary.codeLabel": "Code",
  "help.summary.versionLabel": "System version",
  "help.summary.screenLabel": "Screen shown",
  "help.summary.screen.cannotStart": "This computer could not start.",
  "help.summary.screen.installation": "The installation did not finish.",

  "help.reassurance.nothingDeleted": "Nothing has been deleted.",
  "help.reassurance.detail":
    "Your files and settings remain on the disk. Failed starts do not erase your data.",

  "help.code.a.title": "This computer could not start",
  "help.code.a.lead":
    "Every installed version ran out of tries, so the computer stopped to wait for you.",
  "help.code.a.whatHappenedTitle": "What happened",
  "help.code.a.whatHappenedBody":
    "The system tried starting several times and could not finish. No specific error was recorded before it stopped, which most often happens after a system update.",

  "help.code.b.title": "This computer could not start",
  "help.code.b.lead":
    "The system stopped in emergency mode, or a part needed to start failed.",
  "help.code.b.whatHappenedTitle": "What happened",
  "help.code.b.whatHappenedBody":
    "Start-up stopped because the system entered emergency mode or a required part failed. You can return to the previous working version from the menu on screen without losing your files.",

  "help.code.c.title": "This computer could not start",
  "help.code.c.lead":
    "No sign-in or setup screen could be shown, or the computer found part of an account it does not know.",
  "help.code.c.whatHappenedTitle": "What happened",
  "help.code.c.whatHappenedBody":
    "The system started, but could not show the sign-in or setup screen, or encountered an unfamiliar account record. Choose Try the earlier version from the menu on screen to return to a working system without losing your files.",

  "help.code.d.title": "This computer could not start",
  "help.code.d.lead":
    "The first stage of start-up failed and the system could not be opened.",
  "help.code.d.whatHappenedTitle": "What happened",
  "help.code.d.whatHappenedBody":
    "Early start-up could not open the operating system. Choose Try the earlier version from the menu on screen without losing your files, or note the code if the problem returns.",

  "help.code.e.title": "The installation did not finish",
  "help.code.e.lead":
    "This computer has no system on it yet. You can run the installer again using the USB stick.",
  "help.code.e.whatHappenedTitle": "What happened",
  "help.code.e.whatHappenedBody":
    "Installation stopped before the new system was complete. What was on the chosen disk before may already be erased. You can install again on the same disk; you do not need to format it first.",

  "help.steps.title": "What to do on your computer",
  "help.steps.keyboardHint":
    "Use the arrow keys to highlight a choice, then press Enter.",
  "help.steps.cannotStart.step1.action": "Try the earlier version",
  "help.steps.cannotStart.step1.detail":
    "Start with this if it appears in the menu. It boots the previous working version of the system while keeping your files intact. If only one version is installed, this option will not be listed.",
  "help.steps.cannotStart.step2.action": "Try again",
  "help.steps.cannotStart.step2.detail":
    "Starts the newest installed version one more time. Choose this if the failure happened after a sudden power loss or if no earlier version is listed.",
  "help.steps.cannotStart.step3.action": "Turn off",
  "help.steps.cannotStart.step3.detail":
    "Powers off the computer safely. The screen also turns the computer off automatically after 5 minutes without a key press.",

  "help.steps.installation.step1.action":
    "Plug the installation USB stick back in",
  "help.steps.installation.step1.detail":
    "Connect the USB stick you used to install {brand} before restarting.",
  "help.steps.installation.step2.action": "Restart",
  "help.steps.installation.step2.detail":
    "Highlight Restart and press Enter to start the installer again. It begins from the start and asks you to confirm the disk again. If this screen comes back, the computer started from its own disk again. Leave the USB stick in and choose it in the computer's start-up menu.",
  "help.steps.installation.step3.action": "Turn off",
  "help.steps.installation.step3.detail":
    "Choose Turn off if you do not have the USB stick with you right now. The computer also turns off automatically after 5 minutes.",

  "help.unknown.title": "Code not recognized",
  "help.unknown.body":
    '"{code}" does not match a known start-up code. Check for common typos such as 0 and O, a missing hyphen, or extra characters, then try again below.',
  "help.unknown.truncatedNote":
    "The code in the address was longer than expected and was shortened.",
  "help.unknown.generalHeading": "General recovery steps",

  "help.empty.title": "Start-up help",
  "help.empty.lead":
    "Enter the code shown at the bottom of your computer screen to see what happened and what to choose next.",
  "help.empty.screensHeading": "Which screen are you seeing?",
  "help.empty.cannotStartSummary":
    "Nothing has been deleted. Use the arrow keys to select Try the earlier version (if shown) or Try again, then press Enter.",
  "help.empty.cannotStartLink": "View steps for code A",
  "help.empty.installationSummary":
    "This computer has no system on it yet. Plug in the installation USB stick, highlight Restart, and press Enter to install again.",
  "help.empty.installationLink": "View steps for code E",

  "help.moreHelp.title": "If the computer still will not start",
  "help.moreHelp.withCode":
    "Write down the code {code} before turning the computer off. Include it when you ask for help or open an issue on GitHub.",
  "help.moreHelp.withoutCode":
    "Write down the full code shown at the bottom of the screen before turning the computer off. Include it when you ask for help or open an issue on GitHub.",
  "help.moreHelp.repoLink": "Open an issue on GitHub",
  "help.moreHelp.guideLink": "Read the User Guide",

  "help.privacy.note":
    "The QR code only contains the failure code and system version. It includes no serial number or personal information.",
} as const;

export type HelpKey = keyof typeof en;
export const useHelpTranslations = createRouteTranslations({en});
