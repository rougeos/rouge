// SPDX-License-Identifier: MIT
//! The computer: udisks and the login service (bus.rs), the kernel (device.rs)
//! and the files (file.rs), as the rules ask for them.

use std::fs::File;
use std::os::unix::fs::FileExt;
use std::rc::Rc;

use rouge_peer::log;
use tokio::sync::Notify;
use tokio::task::spawn_blocking;
use tokio::time::{Duration, Instant, sleep};

use crate::asleep::{self, Sleep};
use crate::base::{Base, Disk, Fault, NotOut, People, Still, Volume};
use crate::bus::{self, Bus};
use crate::device::{self, Device};
use crate::file::{Files, since_start};
use crate::messages::State;
use crate::records::{Count, Records};
use crate::views::View;

pub struct Real {
    bus: Bus,
    device: Device,
    files: Files,
    changed: Rc<Notify>,
    /// This start of the computer.
    boot: String,
}

impl Real {
    pub async fn new(files: Files, boot: String) -> Result<Real, String> {
        let changed = Rc::new(Notify::new());
        Ok(Real { bus: Bus::new(changed.clone()).await?, device: Device::real(), files, changed, boot })
    }
}

/// When the views of a disk that has gone are looked for.
const CLEARING: [Duration; 5] = [Duration::ZERO, Duration::from_millis(500), Duration::from_secs(2), Duration::from_secs(10), Duration::from_secs(60)];

/// On a thread of its own.
async fn apart(ask: impl FnOnce() -> Result<(), Fault> + Send + 'static) -> Result<(), Fault> {
    spawn_blocking(ask).await.unwrap_or_else(|e| Err(Fault::Lost(e.to_string())))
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

    async fn flush(&self, disk: &Disk) -> Result<File, NotOut> {
        let (device, seq) = (disk.device.clone(), disk.seq);
        spawn_blocking(move || device::flush(&device, seq)).await.unwrap_or(Err(NotOut::Failed))
    }

    /// The open device keeps its number after the disk has gone, so the name is
    /// asked too. While it is held, no other disk can have that.
    fn is_there(&self, disk: &Disk, held: &File) -> bool {
        device::is_still(held, disk.seq) && self.device.seq(&disk.device) == Some(disk.seq)
    }

    fn seq(&self, device: &str) -> Option<u64> {
        self.device.seq(device)
    }

    async fn sleep(&self, disk: &Disk) -> Sleep {
        // (One that is open for writing was found awake.)
        let is_to_look = |v: &&Volume| v.is_ntfs() && v.mounts.iter().all(|m| m.is_read_only);
        let of: Vec<String> = disk.volumes.iter().filter(is_to_look).filter_map(|v| Some(v.path.rsplit('/').next()?.to_owned())).collect();
        let look = |device: &String| device::reader(device).map_or(Sleep::NotKnown, |file| asleep::look(&|at, into| file.read_exact_at(into, at)));
        spawn_blocking(move || of.iter().map(look).max()).await.ok().flatten().unwrap_or(Sleep::NotKnown)
    }

    async fn look_again(&self, volume: &Volume) -> Result<(), Fault> {
        self.bus.look_again(&volume.path).await
    }

    async fn open(&self, volume: &Volume, person: &str, is_read_only: bool) -> Result<String, Fault> {
        self.bus.open(&volume.path, person, is_read_only).await
    }

    async fn view(&self, disk: &Disk, volume: &Volume, person: &str, number: u64) -> Result<String, Fault> {
        let view = View { person: person.to_owned(), seq: disk.seq, place: volume.place, number };
        let folder = format!("/run/media/{person}/{}-{}-p{}-v{number}", self.boot, disk.seq, volume.place);
        apart(move || view.make()).await.map(|()| folder)
    }

    async fn close(&self, volume: &Volume, view: Option<&str>) -> Result<(), Fault> {
        match view {
            None => self.bus.close(&volume.path).await,
            // Never udisks: it knows of none, and would close one for want of its own.
            Some(folder) => match View::of(folder) {
                Some(view) => apart(move || view.take_away()).await,
                None => Err(Fault::Refused("that is no view".into())),
            },
        }
    }

    /// Views of disks that are not there any more. The kernel keeps them, and nobody can write
    /// to them. It can take a moment until everything of such a disk has gone.
    async fn clear(&self) {
        for wait in CLEARING {
            sleep(wait).await;
            let mounts = self.device.mounts().unwrap_or_default();
            let left: Vec<View> = mounts.iter().filter_map(|m| View::of(&m.folder)).filter(|v| self.device.has(v.seq) == Some(false)).collect();
            if left.is_empty() {
                return;
            }
            for view in left {
                let _ = apart(move || view.take_away()).await;
            }
        }
    }

    async fn switch_off(&self, switch: &str) -> Result<(), Fault> {
        self.bus.switch_off(switch).await
    }

    async fn open_tray(&self, tray: &str) -> Result<(), Fault> {
        self.bus.open_tray(tray).await
    }

    fn errors(&self, disk: &Disk) -> Count {
        self.device.errors(&disk.device)
    }

    fn still(&self, disk: &Disk) -> Option<Still> {
        self.device.still(&disk.device)
    }

    fn written(&self, disk: &Disk) -> Option<u64> {
        self.device.written(&disk.device)
    }

    fn moved(&self, volume: &Volume) -> Option<u64> {
        // udisks calls it as the kernel does.
        self.device.moved(volume.path.rsplit('/').next()?)
    }

    fn is_writing(&self, disk: &Disk) -> bool {
        self.device.is_writing(&disk.device)
    }

    fn is_read_only(&self, folder: &str) -> Option<bool> {
        self.device.mounts().ok()?.iter().find(|m| m.folder == folder).map(|m| m.is_read_only)
    }

    fn last_event(&self) -> Option<u64> {
        self.device.last_event()
    }

    fn slept(&self) -> Option<Instant> {
        self.bus.slept()
    }

    /// The microseconds since the computer's start: nobody makes a million
    /// numbers a second for as long as a process runs.
    fn first_number(&self) -> u64 {
        since_start() + 1
    }

    fn remember(&self, records: &Records) {
        if let Err(e) = self.files.remember(records) {
            log!("rouge-disks: the file of the errors: {e}");
            std::process::exit(1);
        }
    }

    fn remembered(&self) -> Option<Records> {
        self.files.remembered().inspect_err(|e| log!("rouge-disks: the file of the errors: {e}")).ok()
    }

    fn say(&self, uid: u32, state: Option<&State>) {
        if let Err(e) = self.files.say(uid, state) {
            log!("rouge-disks: the file of {uid}: {e}");
            std::process::exit(1);
        }
    }
}
