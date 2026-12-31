//! Shared memory only: two XRGB8888 buffers in a memfd, filled by the CPU.

use wayland_client::protocol::{wl_buffer::WlBuffer, wl_shm};

use crate::{Args, Result, Stats, window::Window};

struct Pool {
    size: (u32, u32),
    ptr: *mut u8,
    len: usize,
    fd: libc::c_int,
    buffers: Vec<WlBuffer>,
}

impl Pool {
    fn new(win: &mut Window, size: (u32, u32)) -> Result<Pool> {
        let shm = win.shm.clone().ok_or("the compositor offers no wl_shm")?;
        let stride = size.0 as usize * 4;
        let one = stride * size.1 as usize;
        let len = one * 2;
        let fd = unsafe { libc::memfd_create(c"rouge-gfx-shm".as_ptr(), libc::MFD_CLOEXEC) };
        if fd < 0 {
            return Err(format!("memfd_create: {}", std::io::Error::last_os_error()));
        }
        if unsafe { libc::ftruncate(fd, len as libc::off_t) } != 0 {
            return Err(format!("ftruncate: {}", std::io::Error::last_os_error()));
        }
        let ptr = unsafe { libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, fd, 0) };
        if ptr == libc::MAP_FAILED {
            return Err(format!("mmap: {}", std::io::Error::last_os_error()));
        }
        let bfd = unsafe { std::os::fd::BorrowedFd::borrow_raw(fd) };
        let pool = shm.create_pool(bfd, len as i32, &win.qh, ());
        let buffers = (0..2)
            .map(|i| {
                pool.create_buffer((i * one) as i32, size.0 as i32, size.1 as i32, stride as i32, wl_shm::Format::Xrgb8888, &win.qh, i)
            })
            .collect();
        pool.destroy();
        win.state.released = vec![true, true];
        Ok(Pool { size, ptr: ptr as *mut u8, len, fd, buffers })
    }

    fn fill(&mut self, idx: usize, c: [u8; 3]) {
        let one = self.len / 2;
        let px = u32::from_le_bytes([c[2], c[1], c[0], 0xff]).to_le_bytes();
        let s = unsafe { std::slice::from_raw_parts_mut(self.ptr.add(idx * one), one) };
        for p in s.chunks_exact_mut(4) {
            p.copy_from_slice(&px);
        }
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        for b in &self.buffers {
            b.destroy();
        }
        unsafe {
            libc::munmap(self.ptr as *mut _, self.len);
            libc::close(self.fd);
        }
    }
}

pub fn run(win: &mut Window, args: &Args) -> Result<()> {
    println!("shm: buffer format XRGB8888, two buffers, drawn by the CPU");
    let mut stats = Stats::new("shm", args.seconds);
    let mut pool: Option<Pool> = None;
    while !stats.done() && !win.state.closed {
        let size = win.buffer_size();
        if pool.as_ref().map(|p| p.size) != Some(size) {
            drop(pool.take()); // the old buffers are destroyed first
            pool = Some(Pool::new(win, size)?);
            println!("shm: buffer {}x{} at scale {:.3}", size.0, size.1, win.scale());
        }
        let p = pool.as_mut().unwrap();
        let Some(idx) = win.state.released.iter().position(|r| *r) else {
            win.dispatch_timeout(100)?;
            continue;
        };
        win.state.released[idx] = false;
        p.fill(idx, args.color);
        win.surface.attach(Some(&p.buffers[idx]), 0, 0);
        win.surface.damage_buffer(0, 0, size.0 as i32, size.1 as i32);
        win.request_frame();
        win.surface.commit();
        stats.frame();
        // `still`: one picture, then nothing but the compositor's events, so
        // that it costs nothing while it stays.
        if args.mode == "still" {
            while !win.state.frame_done && !win.state.closed {
                win.dispatch_timeout(100)?;
            }
            println!("still: shown at {}x{}", size.0, size.1);
            while !win.state.closed {
                win.dispatch_timeout(-1)?;
            }
        }
        // Paced by the compositor's frame callbacks; a window it does not
        // draw gets none, so the wait is bounded.
        while !win.state.frame_done && !stats.done() && !win.state.closed {
            win.dispatch_timeout(100)?;
        }
    }
    stats.finish();
    Ok(())
}
