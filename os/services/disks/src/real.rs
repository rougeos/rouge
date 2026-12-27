// SPDX-License-Identifier: MIT
//! The computer: udisks and the login service (bus.rs), the kernel (device.rs)
//! and the files (file.rs), as the rules ask for them.

use std::any::Any;
use std::collections::BTreeMap;
use std::fs::File;
use std::rc::Rc;

use rouge_peer::log;
use tokio::sync::Notify;
use tokio::task::spawn_blocking;

use crate::base::{Base, Count, Disk, Errors, Fault, Flushed, People, Volume};
use crate::bus::{self, Bus};
use crate::device::{self, Device};
use crate::file::{Files, since_start};
use crate::messages::State;

pub struct Real {
    bus: Bus,
    device: Device,
    files: Files,
    changed: Rc<Notify>,
}

impl Real {
    pub async fn new(files: Files) -> Result<Real, String> {
        let changed = Rc::new(Notify::new());
        Ok(Real { bus: Bus::new(changed.clone()).await?, device: Device::real(), files, changed })
    }
}

impl Base for Real {
    type Held = File;

    async fn changed(&self) {
        self.changed.notified().await;
    }

    async fn disks(&self) -> Result<Vec<Disk>, Fault> {
        let objects = self.bus.objects().await?;
        let mounts = self.device.mounts().map_err(|e| Fault::Lost(format!("what is mounted: {e}")))?;
        Ok(bus::disks(&objects, &self.device, &mounts))
    }

    async fn people(&self) -> Result<People, Fault> {
        self.bus.people().await
    }

    // On a thread of their own: a disk that fails can keep them waiting.

    async fn hold(&self, disk: &Disk) -> Option<File> {
        let (device, seq) = (disk.device.clone(), disk.seq);
        spawn_blocking(move || device::hold(&device, seq)).await.ok()?
    }

    async fn flush(&self, disk: &Disk, is_alone: bool) -> Flushed {
        let (device, seq) = (disk.device.clone(), disk.seq);
        spawn_blocking(move || device::flush(&device, seq, is_alone)).await.unwrap_or(Flushed::Failed)
    }

    async fn write_out(&self) {
        // SAFETY: it takes nothing and gives nothing.
        let _ = spawn_blocking(|| unsafe { libc::sync() }).await;
    }

    async fn hold_sleep(&self) -> Option<Box<dyn Any>> {
        self.bus.hold_sleep().await.map(|hold| Box::new(hold) as Box<dyn Any>)
    }

    /// The open device keeps its number after the disk has gone, so the name is
    /// asked too. While it is held, no other disk can have that.
    fn is_there(&self, disk: &Disk, held: &File) -> bool {
        device::is_still(held, disk.seq) && self.device.seq(&disk.device) == Some(disk.seq)
    }

    async fn look_again(&self, volume: &Volume) -> Result<(), Fault> {
        self.bus.look_again(&volume.path).await
    }

    async fn open(&self, volume: &Volume, person: &str, is_read_only: bool) -> Result<String, Fault> {
        self.bus.open(&volume.path, person, is_read_only).await
    }

    async fn close(&self, volume: &Volume) -> Result<(), Fault> {
        self.bus.close(&volume.path).await
    }

    async fn switch_off(&self, switch: &str) -> Result<(), Fault> {
        self.bus.switch_off(switch).await
    }

    async fn open_tray(&self, tray: &str) -> Result<(), Fault> {
        self.bus.open_tray(tray).await
    }

    fn count(&self, disk: &Disk) -> Option<Count> {
        self.device.count(&disk.device)
    }

    fn written(&self, disk: &Disk) -> u64 {
        self.device.written(&disk.device)
    }

    fn is_writing(&self, disk: &Disk) -> bool {
        self.device.is_writing(&disk.device)
    }

    fn is_read_only(&self, folder: &str) -> Option<bool> {
        self.device.mounts().ok()?.iter().find(|m| m.folder == folder).map(|m| m.is_read_only)
    }

    fn last_event(&self) -> u64 {
        self.device.last_event()
    }

    /// The milliseconds since the computer's start: nobody makes a thousand
    /// numbers a second for as long as a process runs.
    fn first_number(&self) -> u64 {
        since_start() + 1
    }

    fn remember(&self, errors: &BTreeMap<u64, Errors>) {
        if let Err(e) = self.files.remember(errors) {
            log!("rouge-disks: the file of the errors: {e}");
            std::process::exit(1);
        }
    }

    fn remembered(&self) -> Option<BTreeMap<u64, Errors>> {
        self.files.remembered().inspect_err(|e| log!("rouge-disks: the file of the errors: {e}")).ok()
    }

    fn say(&self, uid: u32, state: Option<&State>) {
        if let Err(e) = self.files.say(uid, state) {
            log!("rouge-disks: the file of {uid}: {e}");
            std::process::exit(1);
        }
    }
}
