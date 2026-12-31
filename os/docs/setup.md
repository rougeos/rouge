# The first start's setup: what its program is given

For whoever writes the program (task T1757). The requests to the account service are in [spec 26 section 6.9](../../specs/26-account-service.md); what the computer remembers of the choices is in [computer-answers.md](computer-answers.md). TEST/dev image only for now.

## When it runs

On a computer with no account, in the sign-in screen's place, on terminal 1. The TEST image has neither where the text login is asked for in their place ([dev-image.md](dev-image.md)). A TEST machine that was given a developer's key has no setup. A computer that is neither new nor has an account has failed to start ([cannot-start.md](cannot-start.md)); the TEST image shows the text login with one line.

## The program

- Path `/usr/libexec/rouge-setup/program`, no arguments, run by the compositor as the user `rouge-setup`, started again if it ends. It will be a script that starts Apps' program, `/usr/lib/rouge/apps/onboarding` (`os/elements/apps/onboarding.bst`), which the TEST image holds. Until that program signs a person in on an image, the TEST image has a stand-in with no window at this path; the image test G52 walks the real program (`os/tests/setup-walk-guest.py`).
- Tests that steer the setup run the stand-in (`os/files/test-setup-standin`, TEST image only, at `/usr/libexec/rouge-test/setup-standin`): a drop-in given to the machine has the unit start it in the program's place, made from the unit's own `ExecStart=` line (`setup_starts` in `os/tests/integrity_session.py`), and the credential `rouge.test.setup` says what it enters. The program and the unit know nothing of tests.
- Environment:

| Variable | What |
| --- | --- |
| `ROUGE_SETUP` | `computer` on the installed computer, `stick` on the installer's stick, which starts a program of its own, `/usr/libexec/rouge-installer/program` ([install.md](install.md), "The stick's screen") |
| `ROUGE_SETUP_PROGRESS` | the progress folder; there is no `STATE_DIRECTORY` |
| `HOME`, `XDG_RUNTIME_DIR` | a folder in memory, and the session's |
| `WAYLAND_DISPLAY`, `WAYLAND_SOCKET` | the compositor |

- It may set, with `org.freedesktop.locale1`, `timedate1` and `hostname1` (or `localectl`, `timedatectl`, `hostnamectl --static`, with `--no-ask-password`): the language, the keyboard, the time zone and the computer's name (with the name, systemd's policy also gives the running name and the machine's information). Of systemd's settings nothing else is allowed to it.
- It may list the Wi-Fi networks near by and join one through the system's network service ([its README](../services/network/README.md)), as long as the setup is what is at the screen. A network it joins is saved for the whole computer: it is joined by itself from the next start on, before anybody signs in, and the service gives its password back to nobody (T898; test NW18).
- Every line the socket can say is in [`os/accounts/first-account.jsonl`](../accounts/first-account.jsonl), one a line with its name; the service's tests hold it to the code, so read it in yours. `state` waits its turn behind a creation or a sign-in under way, and is closed with no answer where it had none within 5 s: ask again.
- The unit allows no core dump (`LimitCORE=0`) and sets no `KIT_` variable.
- The first-account socket is made a moment after the account service's own: connect again for a few seconds if it is not there.

## Asking the state

The program asks `state` when it starts, and after a connection that closes once `confirm` has been sent (while confirming or signing in). Before `confirm` a closed connection means that nothing was made, and the program goes straight back to its form; a `create` sent at once may answer `busy` while the undoing runs.

## The suggestions

`/run/rouge/setup/suggestions.json` is there before the program starts, unless the system could not make it in 8 s (4 s to read the stick's file and 4 s to check it): no file means `{"version":1}`.

```json
{"version":1,
 "language":"de_DE.UTF-8",
 "keyboard":{"layout":"de","variant":"nodeadkeys"},
 "timeZone":"Europe/Berlin",
 "accessibility":{"largerText":true,"moreContrast":false,"lessMotion":true}}
```

- Each key is on its own and may be missing, also inside `accessibility`: missing is unknown, and `false` is not the same. With nothing to suggest it is `{"version":1}`.
- `layout` and `variant` may be lists with commas, as `locale1` has them; a `variant` of `""` is the plain layout.
- Every value has been checked against this image's own lists. They are a preselection and no more: they come from the installer's stick by way of a partition that anybody with the disk can write.
- No network name, no secret, no free text, so no computer name.

## The privacy answers

`create` takes an optional `privacy`: any of `location`, `usage`, `errors` (true or false; leave out what was not asked) and `place` (`city`, `name`, `latitude`, `longitude`), the city typed by hand, not with `location` true. The account is made with them or not at all, and with its personal setup due ([spec 26](../../specs/26-account-service.md), 3 and 6.9).

## The progress folder

`$ROUGE_SETUP_PROGRESS`, the program's own, 1 MiB at most, kept over a restart and a power cut. **No password, no recovery key, no network secret goes there.** It is emptied once the account is there.

## The end

The program does not end the setup. After `confirm` answered `done` it asks for the sign-in on the same connection (spec 26 section 6.9), and whatever comes of it the system then stops the setup under it: the person is in their session, or at the sign-in screen. Its last picture stays until the session's first frame. It may be told `{"answer":"failed","at":…}` first: at `frame` where the session showed no picture in 3 s. The account is there all the same, and the person signs in at the sign-in screen. It shows nothing of its own for a failed sign-in and never tries again. It therefore keeps the password, in memory only, until that line is sent.

A power cut brings the setup again as long as there is no account, and never once there is one. A sleep loses nothing: the recovery key is still on the screen, and the times of 6.9 do not run while the computer sleeps.
