# Copy and paste in a dev environment (T1031, T1008)

**Status: a proposal. Nothing of it is built, and the owner has not chosen.**

The owner, 2026-12-26, answering T1008: "We WILL NOT allow programs outside of a sandbox. […] We will allow terminals to
run command line tools in dev environments. Think about how these dev environments, and the programs within them, should
get clipboard access."

So the way built for T1008, for programs in no sandbox, is not used. This page is about programs in an environment only.

**(M)** measured by us; **(S)** read in the maker's own text or code; **(W)** reported on the web, not checked; **(A)**
assumed.

## In short

- **An environment gets no way of its own to the desktop's clipboard.** What is copied goes in and out through the window
  the person is working in: Terminal, or an app linked to the environment.
- **It travels on the terminal's own line,** by a sequence that terminals have long had for it (OSC 52). Recent editors
  and tmux use it by themselves **(M)**.
- **The tools that scripts call,** such as `wl-copy` and `pbcopy`, are there in every environment, as small programs of
  ours that use the same line.
- **Copying needs no question. Reading does:** may a program read what was last copied when the person did not paste it?
  That is the owner's to say, at the end.

## What a person sees

| In the environment | Copies | Pastes |
| --- | --- | --- |
| The person, with the mouse and the keys | as in every app | as in every app, never asked |
| Neovim, tmux | yes, if recent; see below **(M)** | after a yes |
| A script that calls `wl-copy`, `wl-paste`, `xclip`, `xsel`, `pbcopy` or `pbpaste` | yes **(M)** | after a yes **(M)** |
| A program on a server, over SSH from the environment | yes, if it uses the sequence | after the same yes |
| A program with no terminal: a service, a job left behind | no: it fails at once and says why **(M)** | the same |
| An agent's environment | its own clipboard, never the person's (spec 05) | the same |

**Older editors.** Neovim 0.13 needs nothing set up. Debian 13's (0.10) copies by itself only over SSH, and Ubuntu
24.04's (0.9) only inside tmux. In the tmux of both, Neovim pastes what was last copied in tmux, not on the desktop
**(M)**. A setting of the editor mends 0.10 **(S)**. The image of a first environment should hold recent ones.

## The rules in Terminal

1. **A copy is taken from the session that has the keyboard.** From any other, Terminal shows "work wants to copy 3
   lines" in that session, with a Copy button.
2. **A program is given what was copied only after a yes, and only right after the person pressed a key in that
   session.** Terminal is ours, so this holds there whatever is answered for other apps (T781).
3. **What a password manager marked as a password is never given to a program that asks.** The person can still paste it.
4. **A no is answered at once, with nothing.** When the terminal is silent, Neovim stands still for 10 seconds. With an
   empty answer it goes on at once **(M)**.
5. **Text first.** Command-line agents read a copied picture with `wl-paste` or `xclip` **(W)**. A newer sequence of
   kitty's carries pictures too **(S)**, and Terminal and our tools can add it later.

When Terminal shows environments on other computers (D420), the same rules hold. The yes is kept for each environment on
each computer.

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
- With no terminal, or no answer, they end with a message, after 2 seconds at most. So does a command run by `su -`, and
  `sudo` inside tmux, from where tmux cannot be reached. Nothing hangs.

The real tools also fail at once when there is no desktop to connect to **(M)**, so a distribution's own `wl-copy` does no
harm.

## A linked app

An editor linked to an environment is an app like any other, and its own copy and paste stay as they are. In its terminal
its own rules hold, not ours: VS Code lets a program copy, and read without asking; Zed lets it copy only **(S)**. What
VS Code can hand on is limited only by what VS Code is given itself, and that is T781's question.

## What to know before choosing

- **A yes is for the whole environment.** Programs in one environment are not walled off from each other. A yes given for
  Neovim also holds for a package that was installed there, and for a server reached from it.
- **Windows from an environment come later** (D409), with a connection of their own. The tools must keep to the terminal
  then: ChromeOS gives its Linux such a connection, and there the real `wl-copy` is reported to hang **(W)**.
- **Not tried:** a Terminal of ours, which does not exist yet (a stand-in took its place), an editor's own window, and
  the tools other than `wl-copy` and `wl-paste`.

## Ways not taken

- **The desktop's clipboard protocol, given to environments by name.** Every program in one could then read each copy, at
  any time, with no press and no window.
- **Only the person's own copy and paste.** Safest, but `"+y` in an editor and every script that copies would fail.

## For the owner

May a program in a dev environment read what you last copied, when you have not pasted it yourself?

Your own copy and paste in Terminal always work. As proposed, programs there may also copy without asking. This is only
about a program that reads by itself, such as an editor with a paste key of its own, or a script.

What you copied may be a password or a private message, from any app. A yes for your editor is also a yes for every
package installed in that environment. Whatever you choose, it works only in the session you are typing in, right after
you press a key, and never for what a password manager marked as a password.

1. **Ask me once for each environment, and keep the answer** (recommended): "Let programs in work read what you copy?" It
   can be changed in Settings. The cost is one question.
2. **Never.** Nothing to answer, but such an editor's own paste key and such scripts get nothing.
3. **Always, without asking.** Everything works at once, and any package there can read what you copied while you type.

iTerm2 and Ghostty ask, Windows Terminal does not allow it, and VS Code allows it without asking **(S)**.

## The order of work

1. The tools, with the environments themselves (T826).
2. The rules, with Terminal. The question to the person comes with them.
3. Pictures.
