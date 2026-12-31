# rouge-bus

A connection to the session's bus for a program that reads much of what others send: the desktop's portal (`desktop/portal`) and the shell's helper (`desktop/system`).

Each message is measured by its first bytes, before anything of it is kept. The program gives the longest it keeps, of an answer and of any other message, and how many messages may wait (`Limits`). What is past its limit comes without its arguments and is known as cut (`is_cut`). The program may also take a message before the bus library sees it (`Takes`).

The session's bus must be a socket with a path.

`cargo test --locked` runs its checks.
