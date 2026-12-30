---
id: T2294
title: Development image: two offline root keys issue the key in GitHub, all made afresh
status: done
owner: dev-keys
area: os
created: 2026-12-28
updated: 2026-12-30T14:39Z
parent: T1546
priority: high
---

## Goal

The development image (`rouge-dev`) is signed the way people's images will be (D440): two offline root keys that exist nowhere but with the owner, and one signing key in GitHub that a root has issued.

The lead coordinator passed on the owner's yes on 2026-12-28: the same model as for production, with roots of the development image's own (D107), and the first key made afresh. No image has to accept both the old and the new keys, because the test PC is the only computer that runs this image.

Two things change:

- What the firmware trusts: the test keys that seal the image and sign its start file.
- What an update must be signed by (D429): today two keys listed in the image. D440 left open whether an offline key can issue this one too.

The owner runs one script once, in a terminal without an agent. Agents write it and try it with throwaway keys, and never see a private half.

## Choice

One command, as you asked. In Terminal, from the project's folder:

`os/tools/dev-keys simple ~/rouge-dev-keys`

It takes a few seconds and asks nothing. Then:

(1) Add `~/rouge-dev-keys/PRIVATE-rouge-dev-keys.txt` to 1Password.
(2) Delete that file: `rm ~/rouge-dev-keys/PRIVATE-rouge-dev-keys.txt`
(3) Answer "done" here. I take the public half, which is in the same folder, and move the test PC over.

It also puts three new signing keys into the project's settings on GitHub, with your `gh` login. Today's keys stay until the test PC has moved.

Until you delete the file, any program on your Mac can read it, agents included. For these test keys that is fine; the keys for people's computers will be made another way.

## Answer

- 2026-12-29T09:51Z wrote: Done.

## Done when

- [x] A page says how each of the two signatures is issued by an offline root, how a signing key is replaced and an old one refused, and what the test PC needs to move; read by the coordinator
- [x] One script makes the two roots and the first signing key, puts the latter into GitHub's secrets without writing it anywhere, and is tried from end to end with throwaway keys
- [x] A branch's rehearsal seals, signs and reads back an image with keys of the new layout, and an image signed by a key that no root issued is refused
- [x] The owner has run the script, the first image signed by the new key is published and runs on the test PC, and the old keys are gone from GitHub and from disk

## Log

- 2026-12-28T04:38Z Placed after the seventeenth joint branch, with the image names (T2074) if they are answered by then: both change the same files. Stage 1 is a page and a script, with throwaway keys only.
- 2026-12-28T04:39Z started
- 2026-12-28T04:39Z Stage 1 started: reading what is bound to today's keys and what the pinned signing tools support; worktree base/dev-keys from main.
- 2026-12-28T04:48Z The page is with the coordinator (build/t2294/page.md). Nothing on the test PC is bound to today's signing keys, so no account or data is lost. The pinned skopeo can check a signature by a certificate from our own root; tried with throwaway keys. Signing needs cosign.
- 2026-12-28T04:50Z The page is read and accepted by the coordinator: an offline root can issue the image's signature as well as the one for start-up, with the programs our image has. Nothing on the test PC is bound to the old keys but the policy of the version it runs.
- 2026-12-28T04:50Z checked: A page says how each of the two signatures is issued by an offline root, how a signing key is replaced and an old one refused, and what the test PC needs to move; read by the coordinator
- 2026-12-28T04:50Z started
- 2026-12-28T05:04Z base/dev-keys pushed (no run): the owner's script and its one-screen page, signing without cosign, and the workflow, policy and test changes. The certificates on the branch are stand-ins until the owner runs the script.
- 2026-12-28T05:36Z Both faults of the script repaired, with a rehearsal for each (a refused first and second secret; a second run over a finished set).
  - Read by two outside harnesses; what was repaired is in the branch, the rest is with the coordinator.
  - Split: base/dev-keys-script (the script and its page, pushed) and base/dev-keys (the move, on top of it).
- 2026-12-28T06:32Z The script for the owner is read whole, and its rehearsal ran through on the Mac with throwaway keys.
  - Images get roots of their own, which the computer's start-up never trusts: a key that signs images cannot start a computer.
  - It lands with the seventeenth joint branch. Until then the owner has nothing to do.
- 2026-12-28T08:12Z blocked: The script and the move are written, read and accepted. They wait for two runs of the image names (T2074), whose ARM parts are still being built; then the script goes to main with the seventeenth, and the owner gets the one step that is theirs.
- 2026-12-28T09:37Z The rehearsal of the move found a fault in reading the signed images back: it started the ARM image's own program on an x86_64 machine. It is repaired on the branch, not yet pushed.
  - Asked for with it: the reading back runs in a job of its own, which never had the signing key.
  - The image names (T2074) and the seventeenth are not affected.
- 2026-12-28T09:58Z The read-back of a signed image has a job of its own, dev read-back, with no environment and no right to write; the tags wait for it. Committed on base/dev-keys, not pushed. The source checks pass (37 of 37); no run has had it yet.
- 2026-12-28T11:40Z The image's roots and the image signing key are RSA-4096 now, the keys that a firmware reads stay at 2048; the rehearsal checks every length.
- 2026-12-28T11:41Z checked: A page says how each of the two signatures is issued by an offline root, how a signing key is replaced and an old one refused, and what the test PC needs to move; read by the coordinator
- 2026-12-28T11:42Z The keys no firmware reads are RSA-4096 in the script (the image's roots and leaf), on base/dev-keys-script at 055f338e6; the rehearsal checks each length. The sign, accept and refuse check is waiting for the build lock.
- 2026-12-28T11:49Z The check that an image signed with the longer keys is accepted, and one with another key refused, has not run yet: its first start was from the wrong branch. The seventeenth joint branch holds the change and does not land before that check has passed.
- 2026-12-28T12:09Z With RSA-4096 for every key no firmware reads, the rehearsal's full check passed: images signed, taken and refused as expected for both generations, and the withdrawal notice accepted. The script needs no further change.
- 2026-12-28T12:10Z The check of the longer keys passed, on throwaway keys of the new lengths: an image signed with the right key is taken and any other is refused, before and after a change of keys, and the start-up keys are never good for an image. Nothing in the script had to change. It lands with the seventeenth image.
- 2026-12-28T13:01Z The owner's instruction is read as a newcomer would; clearer words are proposed to the coordinator.
- 2026-12-28T13:48Z The owner's instruction is rewritten for someone new to a terminal. The script's false 'nothing was written' is repaired (3e58dac72, not pushed); its rehearsal passed, also merged with the seventeenth.
- 2026-12-28T14:05Z main with the seventeenth is merged into base/dev-keys (af514f58b, not pushed); rehearsal and source checks pass on the result.
- 2026-12-28T14:13Z After the owner has run the script, in this order:
  - The three secrets are there.
  - The certificates take the place of the stand-ins.
  - A rehearsal.
  - The landing.
- 2026-12-28T14:13Z On the branch, not pushed: a run on main says in its first minute when a secret that signs is missing. The script refuses the command line pasted as a passphrase.
- 2026-12-28T14:20Z A second reading's points are in the owner's instruction. For the next landing: a run of the script that stops waits for Return before it leaves.
- 2026-12-28T14:22Z The owner's instruction is final after a third reading; passphrases are typed, never pasted. It goes to the owner after the landing.
- 2026-12-28T19:13Z The wording of the keys' script is on main (c679471ad). Left: the owner runs it once, then the image is signed by the new key.
- 2026-12-28T19:14Z Two more repairs of the keys' script are on main (c679471ad): a run that stops waits for Return, and a refused command line says what to type. Left: the owner runs it once.
- 2026-12-28T19:16Z The script is on main with the twenty-first (c679471ad). The owner has the one step that is theirs in their inbox; nothing waits on it, today's keys go on.
- 2026-12-28T19:16Z asked: Please make the new keys that sign the development versions of Rouge: a few lines to copy into Terminal, about 15 minutes with choosing the passphrases, once. "I" here is the coordinator of the base system, an agent. A † marks a step that we have not tried ourselves: your screen may look or word it a little differently; tell me if it does. **Why.** The test PC accepts only versions signed with a key it knows. An agent made today's keys, on your Mac, so an agent could have seen them. The new ones are made by a program that you start yourself. **What you are trusting.** The program is a file in a folder on this Mac that agents can change, so "no agent sees the new keys" holds only if the file is the program it should be. It is one file that you can read (`os/tools/dev-keys`), and step 6 compares it with the copy in our public project on GitHub. Agents can change that copy too, but every change there is recorded where anyone can see it. There is no hurry. Until you do it, everything goes on with today's keys. **What it does** - It makes two master keys, one on each of two USB sticks. Each is locked with a passphrase that you choose. On the screen the program calls them `root 1` and `root 2`. - Either one is enough. If you lose a stick or forget its passphrase, the other still works. If you lose both, we make a new set and I set the test PC up again. - It puts three signing keys into the project's settings on GitHub, where our builds use them. They are new entries (`DEV_DB_KEY`, `DEV_MODULE_KEY`, `DEV_SIGN_KEY`); today's entries have other names and are not touched. - It changes nothing on the test PC. I switch it over afterwards. **Have ready** - Two USB sticks. What is on them stays; each gets one new folder, `rouge`, with one small file. - Two different passphrases, one for each stick, of at least 16 characters each (five or six plain words, easy to type). Keep them in a password manager, or on paper apart from the sticks. Nobody can recover one. Never send one to anyone, also not here. **Get ready** (1) Plug in both sticks. Click the Finder icon (the smiling face) in the Dock. In the menu at the top of the screen, choose Go, then Computer. Click once on the first stick, press Return, type `ROOT1`, press Return. Do the same for the other with `ROOT2`. This erases nothing. If a stick cannot be renamed, tell me. † (2) Open Terminal: hold the Command key and press the space bar, type `Terminal`, press Return. A window with a line of text and a cursor opens. Use this window for everything below, and no window inside an AI app. (3) How to give it a line: copy the line from here (Command-C), click the Terminal window, paste (Command-V), press Return. One line at a time. (4) Give it `gh auth status`. When it says `Logged in` with your own account, go on. If it says `command not found`, stop and tell me. If you are not logged in, give it `gh auth login` and answer its questions (the suggested answers are right: press Return). It may show a short code: type that code into the browser page it opens, and sign in there. † (5) Go into the folder of the project on this Mac (not one on a stick). This line finds it; it may take a minute, and then says `FOUND` or `NOT FOUND`: † `cd "$(find ~ -maxdepth 6 \( -name Library -o -name Desktop -o -name Documents -o -name Downloads -o -name Pictures -o -name Movies -o -name Music -o -name .Trash \) -prune -o -path '*/rouge/os/tools/dev-keys' -print 2>/dev/null | head -1 | sed 's|/os/tools/dev-keys$||')"; test -f os/tools/dev-keys && echo FOUND || echo NOT FOUND` If it says `NOT FOUND`, stop and tell me. (6) Check that it is the right folder and the right program. Do this just before step 7, with nothing in between. Give it these two lines, one at a time. If one does not answer as said, stop and tell me. `pwd` The answer ends in `/rouge`. `curl -fsSL https://raw.githubusercontent.com/rougeos/rouge/main/os/tools/dev-keys | diff - os/tools/dev-keys && echo SAME` The answer is the one word `SAME`. **Make the keys** (7) Give it this line: `os/tools/dev-keys new /Volumes/ROOT1/rouge /Volumes/ROOT2/rouge ~/rouge-dev-public` If macOS asks whether Terminal may use files on a removable disk, allow it. † If it says `mkdir: /Volumes/ROOT1: Permission denied` (or the same with `ROOT2`) and asks nothing more, no stick has exactly that name. Plug it in, or name it as in step 1, then give the line again. For any other line that starts with `mkdir`, tell me. (8) It asks three things for the first stick. **Type the passphrase each time, from your paper or from your password manager's window. Do not copy or paste it:** any program on this Mac can read what is copied, agents included, and it may be passed on to your phone. Press Return after each. **Nothing shows as you type, not even dots.** **Type a passphrase only when the last line of the window starts with `Passphrase` or is `Again:`, also after a stop or a closed window.** Look first. If the program has stopped, what you type is shown, and kept in a history file that programs on this Mac can read. - `Passphrase for root 1:` type the first passphrase. - `Again:` the same once more. - `Passphrase for root 1 once more, to check that the file opens:` and once more. (9) Then the same three for `root 2`, typing the second passphrase. Some seconds may pass between questions. (10) It ends with `Done`. In Finder, press the eject sign beside `ROOT1` and `ROOT2`, pull the sticks out, and keep them in two different places. † (11) Answer in this task by typing the word done. I take the new folder `rouge-dev-public` from your home folder; nothing in it is secret. **If something goes wrong.** You cannot break anything by stopping. Keep both sticks plugged in. Each time you give the line of step 7 again, give the `SAME` line of step 6 just before it. - **It says `NOT FINISHED`:** under it is a list of lines that begin with `rm` or `gh`. Give Terminal each of them, one at a time (they delete only what this try made; the `gh` lines name only the new entries, never today's). If one answers that the thing is not there, that is fine. Then give it the line of step 7 again. - **It stops and does not say `NOT FINISHED`, about a passphrase** (too short, or typed differently): no key was made. Give it the line of step 7 again. If it says `That is the command line, not your passphrase`, something was pasted: type the passphrase instead. - **It says `another run is at work`, and you have no other Terminal window doing this:** under it, on a line of its own, is a line that begins with `rmdir`. Give Terminal that line, then the line of step 7. - **You closed the window half way:** open Terminal again, do steps 5, 6 and 7, one right after the other, and follow what it says. - **To stop it yourself:** hold the Control key (not Command) and press C. - **If a passphrase was typed or pasted anywhere else, so that you can read it:** tell me that it happened, never the passphrase, and use a new one. If the program had already said `Done`, delete nothing and wait for me. - **Anything else:** copy what the window says (never a passphrase with it), paste it here, and delete nothing.
- 2026-12-28T19:16Z The script is on main with the twenty-first (c679471ad). The owner has the one step that is theirs in their inbox; nothing waits on it, today's keys go on.
- 2026-12-29T05:42Z priority: high
- 2026-12-29T07:08Z answered: Yeah I'm not doing ANY of this. This is for the dev keys, give me a simple command to generate on disk and I'll add to 1Password.
- 2026-12-29T07:12Z asked: One command, as you asked. In Terminal, from the project's folder: `os/tools/dev-keys simple ~/rouge-dev-keys` It takes a few seconds and asks nothing. Then: (1) Add `~/rouge-dev-keys/PRIVATE-rouge-dev-keys.txt` to 1Password. (2) Delete that file: `rm ~/rouge-dev-keys/PRIVATE-rouge-dev-keys.txt` (3) Answer "done" here. I take the public half, which is in the same folder, and move the test PC over. It also puts three new signing keys into the project's settings on GitHub, with your `gh` login. Today's keys stay until the test PC has moved. Until you delete the file, any program on your Mac can read it, agents included. For these test keys that is fine; the keys for people's computers will be made another way.
- 2026-12-29T09:51Z answered: Done.
- 2026-12-29T09:55Z The owner has made the keys and put the private file away; only the public folder was read here.
  - The real certificates are on base/dev-keys (7d0ac5275c) in place of the stand-ins, with today's main. Each signing key is issued by its own root, and the roots for images cannot start a computer.
  - The source checks pass; the script's rehearsal with throwaway keys ran through.
  - Run 52495570169 rehearses sealing, signing and refusing on the branch.
  - Then: the landing, an image signed by the new keys, the test PC. The old keys go last.
- 2026-12-29T11:41Z Waits for its rehearsal run, which builds the images with throwaway keys. A fault of the tool on Linux is repaired and goes up when that run has ended.
- 2026-12-29T12:45Z Image 25 is on main. The keys' rehearsal stopped at a check that only worked on a Mac; repaired, brought up to today's main and running again.
- 2026-12-29T14:25Z The rehearsal with the new keys runs in GitHub: images and tests. It lands alone when it is green.
- 2026-12-29T14:44Z checked: One script makes the two roots and the first signing key, puts the latter into GitHub's secrets without writing it anywhere, and is tried from end to end with throwaway keys
- 2026-12-29T14:44Z On main. A branch's rehearsal sealed, signed and read back both images with keys of the new layout, and the image's own policy accepted them. Main's run now signs with the real ones for the first time; then the test PC moves over.
- 2026-12-29T15:54Z The first image signed with the new keys is published, and every test of its run is green. The last step, which reads the published image back as a computer would, stopped on a fault of the checking tool: it wrote one setting twice, and only for the real name, so the rehearsal could not show it. It is repaired and being tried on the published image. Until it is through, computers are still offered the earlier image.
- 2026-12-29T15:59Z The published images are accepted by the rule inside them, on both architectures, and the index carries a signature of the new keys. The repaired check is on main; its run moves the version that computers are offered. Then the test PC changes over.
- 2026-12-29T17:42Z The repaired publishing step is in main's run, which is in its tests. One unrelated check there failed by chance and is run again at the end. After that the test computer moves to the new keys.
- 2026-12-29T19:22Z Coordinator: main's run with images 27 and 28 (52582834591) is still building. The new keys reach the test PC and the Mac when it is green.
- 2026-12-29T21:02Z Waiting for main's own full run (52582834591, images 27 and 28), which is still testing. The test PC moves to the new keys only after it is green.
- 2026-12-29T21:22Z Coordinator: main's run read the published development image back with the keys of the image, and it passed. The job failed all the same, at the step that writes its page: it looks for a list that only a branch's rehearsal makes. So the name `latest` was not moved, and nothing changes for computers that have the image.
  - The step is repaired and is being tried; it lands with image 29. The test PC changes over after main's next green run.
- 2026-12-29T23:02Z Coordinator: waits for image 29 on main and that run's green result; then the test PC moves to the new keys. Image 29's publishing rehearsal is at its last step.
- 2026-12-29T23:02Z blocked: Waits for image 29 on main and a green run of it; then the test PC moves to the new keys.
- 2026-12-30T02:47Z Main's run of image 29 ended red by a fault of one test (T2688) and one test that fails now and then (T2672). The first is repaired on main; the new full run is 52665600751. The test PC waits for it to be green.
- 2026-12-30T04:07Z main's full run with image 29 is green in all 79 jobs, and the image is published with the new keys (1.20261230.9686). The test PC, still on the old keys, refused it as it should: "This update could not be shown to come from us, so it was not installed. Nothing on this computer changed." It was given the new rules by hand, in memory only, and updates now.
- 2026-12-30T04:10Z checked: A branch's rehearsal seals, signs and reads back an image with keys of the new layout, and an image signed by a key that no root issued is refused
- 2026-12-30T04:10Z checked: The owner has run the script, the first image signed by the new key is published and runs on the test PC, and the old keys are gone from GitHub and from disk
- 2026-12-30T04:10Z The test PC runs 1.20261230.9686, the first image signed with the new keys. The restart took 57 s, nothing failed, and its people, machine area and host key are as before.
  - It accepts new versions by its own new rules now, and refuses an older image that the old key signed.
  - The four old secrets are gone from GitHub, and the old keys from the disk. Left: that refusal is said with a vague sentence instead of the plain one. It is being repaired for image 31.
- 2026-12-30T04:28Z The updater now knows the certificate policy's refusals and says its one sentence (exit 4); each was provoked with throwaway keys on the pinned skopeo.
  - The update tests' signed images now use the same policy form; their run in Actions is still to come.
- 2026-12-30T04:31Z The updater now says every refusal by the new signing rules in its one plain sentence, and the update tests use rules of the same form as the images. In image 31.
- 2026-12-30T05:35Z The Mac's image is built and signed with the new keys (run 52677125616). The laptop moves to it as soon as it is awake; the Mac's coordinator does that.
- 2026-12-30T07:16Z The M1 laptop has moved to the new keys too: its old rules refused the new image as they should, the new ones took it, and after the restart no service failed. Both computers are through. Left: the updater's plain words for a refusal, in image 31.
- 2026-12-30T14:39Z done

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392). The test PC runs with the new keys since image 29.
