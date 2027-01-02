# Kinds of keys: where the system signs, checks and agrees on keys

Why: on 30 December 2026 five American agencies advised leaving P-256 and Ed25519 (task T3084).

Read on 2027-01-01.

## 1. The statement at its source

**Read:** the joint statement of ODNI, ONCD, NSA, CISA and NIST ([CISA copy](https://www.cisa.gov/news-events/news/usg-follow-joint-statement-post-quantum-cryptography), [NIST copy](https://www.nist.gov/news-events/news/2026/12/usg-follow-joint-statement-post-quantum-cryptography)), [NIST's note](https://csrc.nist.gov/News/2026/accelerating-cryptographic-algorithm-transition), [NIST's status table](https://csrc.nist.gov/projects/crypto-transitions/timelines) (its [CSV](https://csrc.nist.gov/csrc/media/Projects/crypto-transitions/data/crypto-status.csv)) and the [statement of 2 December](https://www.whitehouse.gov/wp-content/uploads/2026/12/Encryption-Statement.pdf).
**Not read:** NSA's own release and its advisory (CSA) on defense.gov, both HTTP 403. Nothing here rests on CNSA 2.0 details.

**Of whom.** Advice to "the private sector", for "sensitive information or systems": "we strongly encourage and advocate for accelerated migration". National security systems go to CNSA 2.0 (or 1.0 until then). It is not a law for a product like ours; NIST's dates bind where a law or contract adopts them.

**What the statement says** (it gives no dates):
- "should be migrated to PQC on an accelerated timeline": DSA, old Diffie-Hellman groups, pairing curves, and "Prime Field Elliptic Curves other than P-384 or P-521 (such as EC DH P-256, EC DSA P-256, or Ed25519)".
- The first three "should be mitigated immediately". Elliptic curves "should be quickly transitioned".
- No attack on a deployed system is claimed. 2 December: advances "do not present an immediate and widespread threat".

**Dates** (NIST's table, which replaces SP 800-131A and IR 8547):

| Algorithm, for new signatures and new key agreement | Now to 2027 | 2028 | 2029 to 2032 | 2033 on |
|---|---|---|---|---|
| P-256, Ed25519 | deprecated | disallowed | disallowed | disallowed |
| RSA 2048 and larger, P-384, P-521, Ed448 | acceptable | acceptable | deprecated | disallowed (NIST: "planned") |
| ML-KEM, ML-DSA, SLH-DSA | acceptable | acceptable | acceptable | acceptable |

- Checking old signatures stays allowed as "legacy use".
- **RSA-3072 and 4096 get no more time than 2048.** One row covers "2048 bits and up".
- **X25519** is not in NIST's table. The statement's words cover it (a 255-bit prime field curve). In a hybrid with ML-KEM it is fine: a disallowed scheme "can still be one input to an approved composite (hybrid) key-establishment technique".
- **Hybrid signatures**, likewise: Ed25519 "can still be one component of a dual signature" with an approved one.
- **Hashes:** SHA-256, 384, 512 stay acceptable. AES is untouched.
- **LMS, XMSS:** acceptable, "not intended for general-purpose applications" (they have state). ML-DSA-65 and ML-KEM-768 are NIST's defaults. All SLH-DSA sets are acceptable.

**The news reports** are mostly right. Corrections: 2032 for RSA and P-384 is only "planned"; tables giving P-256 until 2035 show the superseded draft; "RSA is not mentioned" holds for the statement, not for NIST's table; "asked everybody" (our first reading) is "advised the private sector".

## 2. The list

"Update" = an OS update can change it on a computer already with a person.

| What | Kind today (source) | Who chooses | Protects | Update? |
|---|---|---|---|---|
| Secure Boot db: offline keys, boot signing key | RSA-2048 (`os/tools/dev-keys:315-328,424`) | firmware makers set what works | what starts | only by a signed append to db |
| KEK (two) | RSA-2048 (`dev-keys:424`) | as above | who may change db and dbx | only with PK, or with firmware that has UEFI 2.12 |
| Platform key, one per computer | RSA-2048, private half discarded (`os/files/test-install/rouge-enroll:68-70,259`) | we, within firmware | KEK | **no** (firmware setup only) |
| Microsoft keys kept in db | RSA (spec 21 §6.1, from memory) | Microsoft | option ROMs, Windows | not ours |
| UKI, systemd-boot, stop screen | RSA-2048 db-issued (`os/tools/seal-image:198-213,343-347`) | firmware | start chain | yes, within what db accepts |
| Signed PCR policy (`.pcrsig`) | **not built** (spec 08 §8); systemd 261 verifies with RSASSA only ([tpm2-util.c:4252-4268](https://github.com/systemd/systemd/blob/v261/src/shared/tpm2-util.c)) | systemd and the TPM | sealed secrets | the key is named in each sealed object: re-enrol |
| Update (image) signature | roots and leaf RSA-4096, SHA-256 (`dev-keys:331,427`; `os/files/image-policy/policy.json`) | we; library: containers/image 5.42.1 in skopeo 1.25.2 | what is installed as the next OS | yes (policy and roots are in the image) |
| Two P-256 files `image-policy/TEST-dev-{1,2}.pub` | P-256; no element installs them (`os/elements/rouge/image-policy.bst`) | we | nothing now | leftovers; delete |
| Withdrawal notices (dbx) | SHA-256 of certificate (`rouge_signer.py`) | UEFI | old releases | yes |
| Kernel modules | RSA-4096, SHA-512; certificate inside the kernel (`dev-keys:335`) | we | loaded code | yes, both ship together |
| composefs / fs-verity | SHA-512 hash, no key (spec 08 §8) | bootc | every OS file | yes |
| TPM: machine ID, machine area key | keyed-hash HMAC-SHA256 primary, symmetric (`os/docs/sealing.md:25`) | we | accounts' store | nothing to change |
| TPM endorsement key templates | P-384, RSA-2048 (`dracut/90rouge-tpm2-hwdb`) | TPM maker | not used by our sealing | not ours |
| Account folders, recovery keys | LUKS2 AES-XTS, Argon2id, random keys (`os/accounts/src/luks.rs:93,165`) | we | the person's files | symmetric, fine |
| Account hand-over locks | **HPKE with X25519** (`os/accounts/src/seal.rs:3,33`; spec 26 §18.4) | we | a locked third key, administrators' copies, on disk | yes, but each lock must be remade |
| Secrets portal, backups (restic, designed) | random bytes; symmetric | we | app secrets, backups | fine |
| Our app source | OpenPGP, two keys, type not yet chosen (`os/tools/app-publish`; D406) | we; Flatpak/GnuPG 2.4.9 | our apps and their catalog | yes (keys are in the image) |
| Flathub, Flatport | RSA-4096 OpenPGP (public key files, decoded) | they | their apps | yes (the image carries the key) |
| Dictation model manifests | ML-DSA-65, the kind named in the signature and key files (`os/services/dictation/src/signed.rs`); key folder empty (`os/elements/rouge/dictation-rights.bst`) | we | code run on the accelerator | yes |
| Install stick writer's check | **Ed25519 proposed**, not built (spec 17, "Bootable USB") | we | the image written to a stick | the writer runs on other systems: copies age |
| Installer copying the image | same policy as updates (`rouge-install:1246-1266`) | we | installed OS | new stick |
| TLS, our online check | TLS 1.3, system OpenSSL 3.5.10, default groups start with X25519MLKEM768 ([t1_lib.c:204](https://github.com/openssl/openssl/blob/openssl-3.5.10/ssl/t1_lib.c)); own pinned roots (`os/services/online/src/tls.rs`); no server yet | we | "is it online" | yes |
| TLS elsewhere | OpenSSL 3.5.10; skopeo built by Go 1.27.5 (hybrid by default); GnuTLS 3.8.14, NSS 3.112.5 defaults not verified; web engine's own | upstreams, servers | downloads, web | yes; certificates are the servers' |
| SSH (development image, lab) | host and lab keys Ed25519 (`os/files/test-dev/rouge-dev:84`, `lab/ssh.sh:61`); OpenSSH 10.7, hybrid key exchange by default | we | developer access | yes |
| fwupd firmware updates | LVFS's and makers' signatures | they | firmware | not ours |
| VPN (WireGuard is X25519) | fixed by protocol; VPN apps are sandboxed (D412) | not ours | traffic | not ours |
| Wi-Fi, Bluetooth | standards' own; not ours | | | |
| Passkeys | none of ours built | sites, authenticators | | not ours |
| Build: inputs, GHCR digests | SHA-256; no provenance attestation found in `.github` | GitHub | supply chain | n/a |
| Commit signing | SSH Ed25519 (HEAD's signature) | we, GitHub | history; no computer checks it | anytime |
| Mac variant's start chain | Apple's signature (kind not established here); the machine secret's keeper is P-256 | Apple | start, machine secret | not ours |

## 3. Proposal

**Rule for all:** no new Ed25519 or P-256 key in anything a product computer trusts; every verifier takes a list, and the image says which entries must hold.

### Before the first product image

1. **Update signature: make a second kind possible, preferably required.** Keep RSA-4096 as the first. Add ML-DSA-65.
   - Today: containers/image cannot. Its sigstore library (1.10.11) [verifies RSA, ECDSA, Ed25519](https://github.com/sigstore/sigstore/blob/v1.10.11/pkg/signature/verifier.go); an [ML-DSA change was closed unmerged](https://github.com/podman-container-tools/container-libs/pull/1192) (September 2026). ECDSA P-384 keys would work but gain nothing over RSA.
   - OpenSSL 3.5.10 in the image has ML-DSA. So: a detached signature over the manifest digest, checked by `rouge-update` beside the policy. Both must hold. Medium (signing job, ceremony, generations as in D440, tests). A typed `bootc switch` (root) would be held to the first only.
   - Agility lever already there: `os/files/update/steps`, versions no computer may skip. A change of kind goes through one. When containers/image learns ML-DSA, its policy's requirements (all must hold) replace our check.
2. **Dictation manifests:** done (T3086), before a key was provisioned: ML-DSA-65 through OpenSSL, no Ed25519; key and signature files name their kind and key id, and the context string names the purpose (`os/services/dictation/README.md`).
3. **Install stick writer:** specify ML-DSA-65 (plus RSA if wanted), not Ed25519. No code exists. Small on paper; the Rust verifier on Windows and macOS is not chosen (not verified).
4. **App source keys:** make the product keys RSA-4096, not Ed25519 or P-256. No code. Post-quantum is not possible: GnuPG 2.4.9 has no such signatures (from knowledge, not re-read). Keys are in the image, so a later change is an update.
5. **Account locks:** move from X25519 to a hybrid with ML-KEM-768, with the suite written into each record. OpenSSL 3.5.10's HPKE offers [only elliptic-curve KEMs](https://github.com/openssl/openssl/blob/openssl-3.5.10/include/openssl/hpke.h), so we would combine ML-KEM and X25519 ourselves (needs its own review). Small to medium. If not now: at least store the suite, so that a second one can be read. Nothing says X25519 is broken; the change is cheap only while nobody has a record.
6. **Signed PCR policy, when built:** RSA is the only choice (systemd's code), 2048 bits the size every TPM takes (from knowledge). Design the sealed objects so that the updater can re-seal under a second authority. No TPM change is possible today: [TPM spec 1.85](https://trustedcomputinggroup.org/wp-content/uploads/Trusted-Platform-Module-2.0-Library-Part-0-Introduction_Version-185_pub.pdf) has ML-DSA and ML-KEM; chips in people's computers do not (volume availability not verified).
7. **Firmware keys: keep RSA-2048.** UEFI 2.11 text [names RSA-2048 only](https://uefi.org/specs/UEFI/2.11/32_Secure_Boot_and_Driver_Signing.html). [Microsoft's PQC requirements](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/pqc-uefi-secure-boot-requirements-windows-devices) need UEFI 2.12 (unpublished), a composite ML-DSA-87 + P-384, optional on new machines from 2027. Nothing else would start a computer today. The way forward on an installed one: a maker's firmware update, then a db append signed by our KEK; a new KEK needs 2.12's KEK-signed KEK append, because we discard PK. So: **hold the KEK private halves as carefully as the offline keys**, and do not drop them. Before the ceremony, look once at a PK of ours instead of the discarded one: older machines may never get 2.12 (guess).

### Can wait (an update changes it)

- Module key (kernel 7.3.8 already [offers ML-DSA](https://github.com/gregkh/linux/blob/v7.3.8/certs/Kconfig); the 4,096-byte certificate slot would have to grow).
- Roots of our online service and its server certificate (choose P-384 or RSA when the server is set up; browsers are dropping P-256 authorities in 2027 per [Feisty Duck](https://feistyduck.com/newsletter/issue_144_goodbye_ec-256), not checked at the sources).
- SSH: accept the new composite key types (`rouge-dev:38`, `rouge-install:244` list none); OpenSSH 10.7 has [ML-DSA composites](https://www.openssh.org/releasenotes.html). Test host and lab keys.
- Delete the two unused P-256 public files. Test fixtures that make P-256 certificates are harmless.
- RSA everywhere above: acceptable through 2028, deprecated from 2029, planned end 2033. Put a review on the board for 2028.

### Not ours

Firmware's algorithms and Microsoft's keys; TPM algorithms; Apple's start chain; Flathub's and Flatport's keys; LVFS; web servers' certificates; VPN, Wi-Fi, Bluetooth, passkeys; GitHub and GHCR.

## 4. What we do

- **Nothing that is fixed in a computer at its installation uses P-256 or Ed25519.** The keys of Secure Boot are RSA-2048, because computers start with nothing else today.
- **The update signature stays RSA-4096 for the first product image** and may get a second signature of the new kind with a later update that no computer may skip (`os/files/update/steps`). Whether the first product image should already ask for both is decided with the making of the product keys; the work it needs is under "Before the first product image", 1.
- **Changed while it costs nothing, as nobody has such a key or record yet:** the manifests of the dictation models, and the kind of key written into each account lock (T3086).
- **For whoever writes them:** the program that writes an install stick and the product keys of our app source do not start with Ed25519 or P-256.
- Read again in 2028, or when containers/image, GnuPG or UEFI 2.12 can do the new kinds.

## Not verified

NSA's release and advisory; real firmware and TPMs; whether Go's certificate path in containers/image would take ML-DSA; GnuPG, GnuTLS and NSS post-quantum support; whether offline hardware tokens can hold ML-DSA keys (guess: not the ones in spec 21 §6.3, so a locked file as the development roots use); the systemd and OpenSSL readings are of upstream tags, not of our built image; nothing was run.
