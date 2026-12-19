---
id: T260
title: A machine without a TPM: its identity, its machine area, and the seam for a variant's own keeper of the secret
status: in-progress
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-19T11:43Z
---

## Goal

The Mac hardware coordinator's first need (2026-12-19, its message after stage 1b): a machine with no TPM, Apple Silicon first, must have a machine identity, a machine area and accounts that sign in, and a hardware variant must be able to plug in its own keeper of the machine's secret (on a Mac, the Secure Enclave) without the OS coordinator in the loop. Today a machine without a TPM starts and is reachable (test D3), and its machine area is not opened. Stage one is a proposal with trials in a VM without a TPM: what breaks today and where; the seam (who asks for the machine's secret, in what form, what a backend must promise); the machine ID without a TPM; what each choice protects against and what it does not; what is the owner's to decide (above all what a product image may promise, or refuse to do, on a machine with no hardware keeper). Nothing is built into the image before the form is chosen

## Done when

- [ ] A proposal with trials: what happens today without a TPM, the seam's form, the machine ID, the threats each option answers, and the owner's questions
- [ ] The form chosen by the coordinator, the owner's questions asked
- [ ] Built, tested in every build with a VM that has no TPM, and written in the variant guide so that a variant adds its backend alone

## Log

- 2026-12-19T11:43Z started
