---
id: T2968
title: Windows: an app's own dialog opens hidden behind its window, and the app looks frozen (VS Code)
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2027-01-01T18:10Z
parent: T826
---

## Goal

On the test PC (image 35), VS Code's dialogs open behind its main window. Its Open Folder dialog showed only its lower edge. A small question after a changed setting was covered whole.

While such a dialog waits, the main window takes no press and no key and cannot be moved, and a press on its icon in the Dock changes nothing. A person sees a frozen app with no way out but to quit it.

Likely cause, from the compositor's code: `opens_in_front` compares the client's connection. VS Code (Electron) draws its GTK dialogs on a second connection, with the app id `code` instead of `com.visualstudio.code` and no parent named. So it counts as a window that nobody asked for.

## Done when

- [x] In VS Code from Flathub, Ctrl+K Ctrl+O and the question after a setting that needs a restart both open in front of its window, with the keyboard
- [x] A press on the app's icon in the Dock brings such a dialog forward too
- [x] A window of another app still does not come in front unasked

## Log

- 2026-12-31T16:32Z started
- 2026-12-31T16:35Z Rule for the second connection committed on kit/t2968-own-dialog: windows of one program or app (kernel or sandbox, never the window's own app id) count as one for the keyboard. Check step own_dialog added; hosted runs next.
- 2026-12-31T16:58Z First hosted runs: the check is red without the rule. The rule by the app's id alone also broke existing checks (a second copy of an app must open behind), so it is narrowed to one process in one app. New runs on both processors.
- 2026-12-31T17:22Z First half done on kit/t2968-own-dialog: a second connection of the same process takes the keyboard. Hosted checks green on arm64 and x86_64, red with the rule out. The Dock half is not built: its rule goes to the coordinator first. Not seen on a real computer with VS Code.
- 2026-12-31T17:23Z The first half is read by the coordinator, accepted and joined into build 87 on the Mac (45ba1727d1): a dialog from a second connection of the same process, in the same sandbox, opens in front with the keyboard. A second copy of an app does not.
  - Next: a press on the app's icon brings a covered dialog back, the dialog opens on its app's screen, and the keyboard goes back as it closes.
  - To confirm on the test PC: that VS Code's dialog comes from the same process as its window.
- 2026-12-31T17:25Z Seen on the test PC (image 35, VS Code 1.151.1): its window and its Open Folder dialog come from one process, over three connections that are all open before the dialog appears. So the rule in build 87 fits this dialog. The question after a changed setting was not looked at.
- 2026-12-31T17:25Z Confirmed by OS on the test PC with VS Code 1.151.1 from Flathub: its three connections, the Open Folder dialog's among them, are all of its one main process. The rule fits. The dialog's connection is there from the app's start, which the rule does not mind: it looks at who a window belongs to, not at when it connected.
  - Left for a real computer: the dialog in front, seen on an image with build 87; the question after a changed setting.
- 2026-12-31T17:26Z Dock icon, two screens and closing built and pushed (1c691383e0); hosted runs on both processors going.
- 2026-12-31T18:33Z Dock icon, a dialog's screen and closing done at 1d1085a3fd. Hosted arm64 and x86_64: green; red without the Dock rule, without its other-connection limit, and with the old screen rule. Neighbour checks and unit tests green. Keyboard goes back to the window under the dialog as it closes, and that window takes keys. Not seen on a real computer.
- 2026-12-31T18:36Z Read whole by the coordinator, accepted and joined into build 87 (538424b461, pushed). Its last whole runs on both processors are going: kit 53018120466, desktop 53018124087.
  - Left: VS Code itself on an image with 87, with its question after a changed setting.
- 2026-12-31T19:58Z On main with the desktop's 87th build (8c1d063d72), green on both processors.
  - Left: VS Code from Flathub on image 38; the checks use stand-in apps.
- 2027-01-01T07:00Z Seen on the test PC with image 37, by the base system's coordinator: in VS Code from Flathub, Ctrl+K Ctrl+O opens the folder dialog in front, with the keyboard, and Escape gives the keyboard back. Left for image 38: the question after a setting that needs a restart, the press in the Dock, and another app's window that must not come forward.
- 2027-01-01T11:54Z Tried on the test PC with image 39, VS Code from Flathub:
  - The question after a setting that needs a restart opens in front of its window and has the keyboard.
  - With Tasks pressed in front of both, a press on VS Code's icon in the Dock brings the question forward with the keyboard.
  - But only the question comes: VS Code's own window stays behind Tasks. After Escape the keyboard is with Tasks, not with VS Code.
  - The folder dialog (Ctrl+K Ctrl+O) was right already on image 37.
- 2027-01-01T11:55Z The cause of the last half: the Dock asks for the app's window that was used last, which is the question, and that one comes alone. The rule now given to an agent: the window it was made over comes right beneath it, so that the keyboard goes back to it after Escape.
  - It is for desktop 92, on kit/t2968-with-window.
- 2027-01-01T11:57Z Last half written on kit/t2968-with-window: the icon in the Dock brings the app's window right beneath its question. Command-Tab brings both already and stays as it is. Hosted checks next.
- 2027-01-01T13:02Z Workflow desktop on kit/t2968-with-window (53137609034) green on arm64 and x86_64. Short jobs that take the rule out, to see the step go red, are running.
- 2027-01-01T13:16Z Last half done at kit/t2968-with-window 1eae861259. Green on arm64 and x86_64 with both painters; red with the rule taken out, and red with the newest window picked in place of the one used last. Command-Tab already brought both windows, so the rule is the Dock's alone. Not seen with VS Code on a real computer.
- 2027-01-01T13:18Z Read by the coordinator and joined into desktop 92 (984e55502a). Left: VS Code's own question from the Dock, tried on an installed system with 92
- 2027-01-01T15:07Z On main with desktop 92 (466f14c760). Left: seen once on image 42
- 2027-01-01T17:27Z Image 42, x86_64 hosted (run 53171630113), VS Code from Flathub: Control-K Control-O and the restart question open in front with the keyboard, and with Settings taken to the front a press on VS Code in the dock brings each forward with the keyboard. A question raised while another app is in front is being checked in a further run.
- 2027-01-01T17:31Z Seen on image 42, in VS Code: both dialogs open in front of its window, and a press on its icon in the dock brings them forward. Still being looked at: that another app's window does not come in front unasked
- 2027-01-01T17:31Z checked: In VS Code from Flathub, Ctrl+K Ctrl+O and the question after a setting that needs a restart both open in front of its window, with the keyboard
- 2027-01-01T17:31Z checked: A press on the app's icon in the Dock brings such a dialog forward too
- 2027-01-01T17:53Z Image 42: a window raised by VS Code while another app is in front does not take the keyboard (run 53174756811, a file dialog). VS Code's own restart question cannot be raised unasked: it asks nothing while it is not in front (runs 53171630113, 53173147095).
- 2027-01-01T17:53Z checked: In VS Code from Flathub, Ctrl+K Ctrl+O and the question after a setting that needs a restart both open in front of its window, with the keyboard
- 2027-01-01T17:53Z checked: A press on the app's icon in the Dock brings such a dialog forward too
- 2027-01-01T17:53Z checked: A window of another app still does not come in front unasked
- 2027-01-01T18:10Z checked: A window of another app still does not come in front unasked
- 2027-01-01T18:10Z done

## Result

Seen on image 42 with VS Code: its dialogs open in front of its window with the keyboard, a press on its icon in the dock brings them forward, and another app's window does not come in front unasked.
