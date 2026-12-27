# Copy and paste in a dev environment (T1031, T1008)

**Status: decided on 2026-12-27 ([D435](../../../decisions/D435-an-environments-programs-never-read-the-clipboard.md)),
but for one point at the end. Nothing of it is built.** It comes with the environments and with Terminal (T826).

The owner, 2026-12-26, answering T1008: "We WILL NOT allow programs outside of a sandbox. […] We will allow terminals to
run command line tools in dev environments. Think about how these dev environments, and the programs within them, should
get clipboard access."

So the way built for T1008, for programs in no sandbox, is not used. This page is about programs in an environment only.

The owner, 2026-12-27, on whether a program there may read what was last copied when the person did not paste it: "Never.
[…] Wait... it's fine if it doesn't work for scripts, for graphical apps should still work like other apps, where they
can paste after user interaction."

**(M)** measured by us; **(S)** read in the maker's own text or code; **(W)** reported on the web, not checked; **(A)**
assumed.

## In short

- **An environment gets no way of its own to the desktop's clipboard.** What is copied goes in and out through the window
  the person is working in: Terminal, or an app linked to the environment.
- **It travels on the terminal's own line,** by a sequence that terminals have long had for it (OSC 52). Recent editors
  and tmux use it by themselves **(M)**.
- **The tools that scripts call,** such as `wl-copy` and `pbcopy`, are there in every environment, as small programs of
  ours that use the same line.
- **A program may copy. It never reads what was copied by asking for it.** The person pastes. There is no question to
  answer and no switch in Settings.
- **An app with a window pastes like every app:** right after a key or a click in it (D247).

## What a person sees

| In the environment | Copies | Pastes |
| --- | --- | --- |
| The person, with the mouse and the keys | as in every app | as in every app |
| Neovim, tmux | yes, if recent; see below **(M)** | what the person pastes. Its own copies: see "Still open" |
| A script that calls `wl-copy`, `xclip`, `xsel` or `pbcopy` | yes **(M)** | |
| A script that calls `wl-paste`, `xclip -o`, `xsel -o` or `pbpaste` | | no: it ends at once and says why |
| A program on a server, over SSH from the environment | yes, if it uses the sequence | no |
| A program with no terminal: a service, a job left behind | no: it fails at once and says why **(M)** | no |
| An app linked to the environment, such as an editor with a window | as in every app | right after a press in it (D247) |
| Later (D409): a window that a program in the environment opens | as in every app | the same |
| An agent's environment | its own clipboard, never the person's (spec 05) | the same |

An editor's own paste key, such as Neovim's `"+p`, does not bring what was copied in another app. The person presses the
desktop's paste keys instead.

**Older editors.** Neovim 0.13 needs nothing set up. Debian 13's (0.10) copies by itself only over SSH, and Ubuntu
24.04's (0.9) only inside tmux. A setting of the editor mends 0.10 **(S)**. The image of a first environment should hold
recent ones.

## The rules in Terminal

1. **A copy is taken from the session that has the keyboard.** From any other, Terminal shows "work wants to copy 3
   lines" in that session, with a Copy button.
2. **A program that asks for what was copied gets an empty answer, at once.** Never silence: when nothing answers, Neovim
   stands still for 10 seconds. With an empty answer it goes on at once **(M)**.
3. **The person's own paste always works,** also for what a password manager marked as a password.
4. **Text first.** A newer sequence of kitty's also carries pictures that a program copies **(S)**, and Terminal and our
   tools can add it later. Command-line agents read a copied picture with `wl-paste` or `xclip` **(W)**, and get nothing.
   How a person gives them a picture is part of Terminal's design.

When Terminal shows environments on other computers (D420), the same rules hold.

## The tools

Small programs of ours, the same in every environment whatever distribution it holds. Each is shown there read-only as a
file of its own in `/usr/local/bin`, where shells look before the distribution's own folders.

A folder of our own, put first in the path, does not hold **(M)**: Debian's login shells set the path anew, and `sudo`
sets its own in both Ubuntu and Debian. A file in `/etc/profile.d` mends the login shells and not `sudo`.

`wl-copy` and `wl-paste` were tried as stand-ins, in rootless containers on our image **(M)**. In Ubuntu 24.04, Debian
13, Fedora 43 and Alpine 3.21, `bash`, `sh`, `zsh` and `fish` as login shells and `sudo` all found ours first, also with
the distribution's own `wl-copy` installed.

- They use the terminal they were started in. To copy, they can also use that of the program that started them, such as
  an editor.
- Inside tmux they use tmux's own commands. The plain sequence is lost there, while the tool reports success.
- With no terminal they end at once with a message. So does a command run by `su -`, and `sudo` inside tmux, from where
  tmux cannot be reached. Nothing hangs.
- **The half that reads never asks.** `wl-paste`, `xclip -o`, `xsel -o` and `pbpaste` end at once, in tmux too, with a
  failure and a message: "Programs here cannot read what was copied. Paste it yourself." The stand-in that was tried
  still asked the terminal.

The real tools also fail at once when there is no desktop to connect to **(M)**, so a distribution's own `wl-copy` does no
harm.

## A linked app

An editor linked to an environment is an app like any other, and its own copy and paste stay as they are. In its terminal
its own rules hold, not ours: VS Code lets a program copy, and read without asking; Zed lets it copy only **(S)**. What
VS Code can hand on is limited by what the desktop gives VS Code: only right after a press in it (D247).

## What to know

- **Why never:** programs in one environment are not walled off from each other. A yes given for Neovim would also hold
  for a package that was installed there, and for a server reached from it.
- **Windows from an environment come later** (D409), with a connection of their own. The tools must keep to the terminal
  then: ChromeOS gives its Linux such a connection, and there the real `wl-copy` is reported to hang **(W)**.
- **Not tried:** a Terminal of ours, which does not exist yet (a stand-in took its place), an editor's own window, and
  the tools other than `wl-copy` and `wl-paste`.

## Ways not taken

- **The desktop's clipboard protocol, given to environments by name.** Every program in one could then read each copy, at
  any time, with no press and no window.
- **Only the person's own copy and paste.** Safest, but `"+y` in an editor and every script that copies would fail.
- **A question for each environment, or a yes without asking.** The page recommended the question. The owner chose never.

## Still open: an editor that puts back its own copy

An editor can be set to send its every copy to the desktop, and to ask for it again when it pastes. With an empty answer
it then cannot put back what it copied itself a moment ago. Tried with Neovim 0.13 and a stand-in for Terminal **(M)**:

| Neovim | The keys | With an empty answer | With the session's own copy |
| --- | --- | --- | --- |
| as it comes | `dd`, `p`: move a line | right | right |
| as it comes | `"+yy`, `"+p`: copy a line to the desktop, put it back | nothing is put | right |
| `clipboard=unnamedplus`, with OSC 52 chosen by hand | `dd`, `p` | **the line is gone;** undo brings it back | right |
| the same | `yy`, `p` | nothing is put | right |
| `clipboard=unnamedplus` alone | `dd`, `p` | right, and nothing reaches the desktop | right |

Inside tmux each of these that was tried is right with an empty answer, as tmux gives back its own last copy.

The rule is the empty answer (D435). Another one is proposed here, and is not decided: it is put to the owner with
Terminal's design.

**Proposed:** Terminal keeps, for each session, the last text that a program in that session copied, and answers with that
and nothing else.

- It is never what the person copied, nor what came from another app or another session. The answer is the same whether or
  not something else was copied since, so it does not tell that either.
- The text is forgotten when the session ends.
- What it gives away: after `ssh` in the same session, a program on that server can read what an editor at home copied
  last there. Terminal cannot see where the one ends and the other begins.

Without it, the rule stays as simple as it is, and people with that setting have to change it.

## The order of work

1. The tools, with the environments themselves (T826).
2. The rules, with Terminal.
3. Pictures.
