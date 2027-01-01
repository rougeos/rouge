use super::*;
const M: u64 = 1 << 20;
const G: u64 = 1 << 30;

fn h(size: u64, free: u64) -> Have {
    Have { size, free, max: 1000 * G }
}

#[test]
fn a_folder_is_full_when_its_bookkeeping_is() {
    // Measured on a 4 GiB folder (task T2494): the last new file, and a
    // little before it.
    let at = |unallocated, total, used| Books { unallocated, total, used, reserve: 58 * M / 10, copies: 2 };
    assert!(books_full(&at(M, 262 * M, 2525 * M / 10)));
    assert!(!books_full(&at(M, 262 * M, 2473 * M / 10)));
    // Room on the device that a chunk can still be taken from.
    assert!(!books_full(&at(65 * M, 262 * M, 2525 * M / 10)));
    assert!(!books_full(&at(3560 * M, 256 * M, M)));
}

// Task T354: what a plan asks of folders one of which was not measured.
#[test]
fn a_folder_not_measured_is_asked_nothing_and_lowers_no_share() {
    let p = 100 * G;
    let fl = Floor::with(p, 0);
    let (a, b, c) = (h(40 * G, 30 * G), h(10 * G, G), h(20 * G, G));
    for free in [50 * G as i64, fl.reserve as i64 + G as i64, fl.reserve as i64 / 2, -(G as i64)] {
        let (all, _) = pass_plan(&fl, free, &[a, b, c], band(p));
        let (d, _) = pass_plan_measured(&fl, free, &[Some((Some(a), true)), Some((Some(b), false)), Some((Some(c), true))], band(p));
        assert_eq!(d, [all[0], 0, all[2]], "free {free}");
        let (d, _) = pass_plan_measured(&fl, free, &[Some((Some(a), true)), Some((None, false)), Some((Some(c), true))], band(p));
        assert_eq!(d, [0, 0, 0], "free {free}, one never measured");
        // One that has left is out of the plan, not unknown.
        let (without, _) = pass_plan(&fl, free, &[a, c], band(p));
        let (d, _) = pass_plan_measured(&fl, free, &[Some((Some(a), true)), None, Some((Some(c), true))], band(p));
        assert_eq!(d, [without[0], 0, without[1]], "free {free}, one gone");
    }
}

#[test]
fn a_folder_that_is_busy_at_the_second_look_is_asked_nothing() {
    let mut d = [-4, -4, 4, 4];
    second_reading(&mut d, &[-2, 0, 9, 0], &[true, false, true, false]);
    assert_eq!(d, [-2, 0, 4, 0]);
}

// Task T178: no figure is read after a commit that failed. `/proc` can be
// opened and read, and cannot be committed.
#[test]
fn a_commit_that_fails_gives_no_figures() {
    assert!(statfs_path("/proc").is_ok());
    let e = read_committed("/proc").unwrap_err();
    assert!(!e.is_empty(), "{e}");
}

/// Tests that hold or read the floors held run one at a time (the
/// holds are the process's).
static HOLDS_TEST: Mutex<()> = Mutex::new(());

fn holds_test() -> MutexGuard<'static, ()> {
    HOLDS_TEST.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn what_a_request_reads_of_the_partition_is_not_committed_for_it() {
    let made = changes().0;
    assert!(removing(|| Ok(true)).unwrap());
    assert!(changes().0 > made, "a removal counts as a change");
    let commits = COMMITS.get();
    assert!(partition_as_is().0, "it says that a change is not in the figures");
    assert_eq!(COMMITS.get(), commits);
    // The loop's way commits.
    let _ = partition_seen();
    assert_eq!(COMMITS.get(), commits + 1);
}

#[test]
fn a_sign_out_cuts_to_where_the_last_chunk_ends() {
    // The end of the chunks, in whole pieces.
    assert_eq!(cut_to(100 * G, 10 * G, 40 * G + 1), 40 * G + M);
    // Never under what is used plus the margin, nor under MIN_FS.
    assert_eq!(cut_to(100 * G, 40 * G, 40 * G), 40 * G + SIGNOUT_MARGIN);
    assert_eq!(cut_to(100 * G, 0, 10 * M), MIN_FS);
    // Never above the size: a full folder stays as it is.
    assert_eq!(cut_to(4 * G, 4 * G, 4 * G), 4 * G);
    assert_eq!(cut_to(4 * G, 4 * G - 10 * M, 4 * G - 64 * M), 4 * G);
}

#[test]
fn a_chunk_is_moved_only_where_the_kernel_takes_it() {
    let l = |last: u64, top: u64| Layout { last, top, last_used: Some(M) };
    // One chunk, its beginning rounded up to a piece.
    assert_eq!(shrink_to(100 * G, 10 * G, &l(99 * G + 5, 100 * G)), Some(99 * G + M));
    // Not under 1.75 times what is used (refused in the trials up to
    // 1.62 times), however much lies above.
    assert_eq!(shrink_to(100 * G, 40 * G, &l(70 * G, 100 * G)), Some(70 * G));
    assert_eq!(shrink_to(100 * G, 40 * G, &l(70 * G - M, 100 * G)), None);
    // A small use: what the cut itself leaves at least.
    assert_eq!(shrink_to(2 * G, 16 * M, &l(MIN_FS, 2 * G)), Some(MIN_FS));
    assert_eq!(shrink_to(2 * G, 160 * M, &l(MIN_FS, 2 * G)), None);
    // Less than WORTH to give back in all: nothing.
    assert_eq!(shrink_to(100 * G, 40 * G, &l(70 * G, 71 * G - M)), None);
    assert_eq!(shrink_to(100 * G, 40 * G, &l(70 * G, 71 * G)), Some(70 * G));
    // Not to the size it has, and no overflow on numbers no file system has.
    assert_eq!(shrink_to(99 * G, 10 * G, &l(99 * G, 100 * G)), None);
    assert_eq!(shrink_to(u64::MAX, u64::MAX, &l(u64::MAX - M, u64::MAX - 1)), None);
}

/// An answer of the tree search, as the kernel lays it out.
fn page(items: &[(u64, u64, u32, Vec<u8>)]) -> Vec<u8> {
    let mut b = vec![0u8; 104];
    b[64..68].copy_from_slice(&(items.len() as u32).to_le_bytes());
    for (o, offset, k, data) in items {
        b.extend(7u64.to_le_bytes());
        b.extend(o.to_le_bytes());
        b.extend(offset.to_le_bytes());
        b.extend(k.to_le_bytes());
        b.extend((data.len() as u32).to_le_bytes());
        b.extend(data);
    }
    b.resize(SEARCH_LEN, 0);
    b
}

#[test]
fn a_search_page_is_read_within_its_bounds() {
    let mut seen = Vec::new();
    let two = page(&[(1, 5, 204, vec![1; 48]), (1, 9, 204, vec![2; 48])]);
    let next = search_page(&two, 1, 204, 0, &mut |at, i| {
        seen.push((at, i.len()));
        Ok(())
    });
    assert_eq!((next, seen), (Ok(Some(10)), vec![(5, 48), (9, 48)]));
    let read = |b: &[u8], from: u64| search_page(b, 1, 204, from, &mut |_, _| Ok(()));
    assert_eq!(read(&page(&[]), 3), Ok(None));
    assert_eq!(read(&page(&[(1, u64::MAX, 204, vec![])]), 0), Ok(None));
    // Not after the one before (it would be read for ever), another
    // object or type, a length or a count past the answer, a short one.
    assert!(read(&two, 6).is_err());
    assert!(read(&page(&[(1, 9, 204, vec![]), (1, 9, 204, vec![])]), 0).is_err());
    assert!(read(&page(&[(2, 5, 204, vec![])]), 0).is_err());
    assert!(read(&page(&[(1, 5, 192, vec![])]), 0).is_err());
    let mut long = page(&[(1, 5, 204, vec![0; 48])]);
    long[132..136].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(read(&long, 0).is_err());
    let mut many = page(&[(1, 5, 204, vec![0; 48])]);
    many[64..68].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(read(&many, 0).is_err());
    assert!(read(&two[..80], 0).is_err());
}

#[test]
fn a_folder_that_came_or_went_makes_a_shortage_busy() {
    assert!(!moved_since((0, 4), (0, 4)));
    assert!(moved_since((1, 5), (1, 5)));
    assert!(moved_since((0, 4), (1, 5)));
    assert!(moved_since((0, 4), (0, 6)));
}

#[test]
fn a_folder_that_could_not_grow_is_spoken_of_once_after_a_restart_too() {
    assert_eq!(Refusal::default().line("u", "why"), None, "nothing to say without a mark");
    let mut seen = Refusal::default();
    seen.refused(true);
    let mut again = Refusal { mark: true, ..Refusal::default() };
    for (f, says) in [(&mut seen, "btrfs refused to shrink it, and"), (&mut again, "btrfs may have refused to shrink it (a shrink was stopped, or it was watched again), and")] {
        let l = f.line("u", "why").unwrap();
        assert!(l.contains(says) && l.contains("new files may be refused") && l.ends_with("(why)"), "{l}");
        assert_eq!(f.line("u", "why"), None, "said twice");
    }
}

#[test]
fn what_was_never_started_is_no_refusal() {
    // Not a btrfs: whether something is under way on it cannot be read.
    let e = resize("u", &File::open("/proc").unwrap(), G, Duration::from_secs(1), &|| false).unwrap_err();
    assert!(never_started(&e), "{e}");
    for e in ["resize to 512 MiB: ERROR: unable to resize '/x': No space left on device", "resize to 512 MiB: no answer after 10 s; cancelled"] {
        assert!(!never_started(e));
    }
}

#[test]
fn a_growth_is_seen_only_if_its_program_ran() {
    let not_run = Err(format!("{NOT_STARTED}an exclusive operation (resize) is under way on the folder's file system"));
    assert!(!grew(G, 2 * G, &not_run), "another's shrink that ended was taken for a growth");
    assert!(grew(G, 2 * G, &Ok(())) && grew(G, G + PIECE, &Err("resize to 1025 MiB: no answer after 10 s; cancelled".into())));
    assert!(!grew(G, G, &Ok(())) && !grew(2 * G, G, &Ok(())));
}

#[test]
fn a_folder_that_keeps_refusing_is_asked_less_and_less_often() {
    let mut f = Refusal::default();
    // One shrink tries many targets; it counts once.
    let waits = [(); 10].map(|_| {
        f.refused(true);
        f.refused(false);
        f.wait.as_secs() / 60
    });
    assert_eq!(waits, [10, 20, 40, 80, 160, 320, 640, 1280, 1440, 1440]);
}

#[test]
fn a_repair_spares_the_last_of_the_partition_and_a_floor_held() {
    let half = 2 * G;
    assert!(may_grow(4 * G, 0, half + PIECE, PIECE) && !may_grow(4 * G, 0, half + PIECE - 1, PIECE));
    // An update was promised 6 GiB: not one piece of it.
    assert!(!may_grow(4 * G, 6 * G, 6 * G, PIECE) && may_grow(4 * G, 6 * G, 6 * G + PIECE, PIECE));
    // Set aside already, by a repair that ended there: used always.
    assert!(may_grow(4 * G, 6 * G, 0, 0));
    assert!(!may_grow(4 * G, 0, half, 4096));
}

#[test]
fn an_adoption_is_tried_again_only_for_what_passes() {
    for e in ["Busy: the space lock is busy", "an exclusive operation (resize) is under way on the folder's file system"] {
        assert!(passes(e), "{e}");
    }
    assert!(!passes("the open file system (900 MiB) is larger than the image: not this folder's image"));
}

#[test]
fn each_pass_begins_one_folder_further_on() {
    let l = |pass| one_further(pass, vec!["a", "b", "c"]);
    assert_eq!([l(0), l(1), l(2), l(3)], [["a", "b", "c"], ["b", "c", "a"], ["c", "a", "b"], ["a", "b", "c"]]);
    assert!(one_further(7, Vec::<u8>::new()).is_empty());
}

#[test]
fn room_for_an_update_leaves_each_folder_its_headroom() {
    let p = 16 * G;
    let head = headroom(p);
    // 5 % of a 16 GiB partition, rounded up, above min_free; 2 GiB at most.
    assert_eq!(head, (p / 20).div_ceil(M) * M);
    assert_eq!(headroom(1000 * G), 2 * G);
    assert_eq!(headroom(2 * G), settings().min_free);
    // A folder of 8 GiB with 6 GiB free gives 6 GiB less its headroom,
    // less what the punch's rounding keeps (under a STEP).
    let (ok, give) = room_possible(2 * G + 100 * M, 2 * G, &[h(8 * G, 6 * G)], head);
    assert!(ok);
    assert!(give <= 6 * G - head && give + STEP > 6 * G - head, "{give}");
    // A folder whose files leave it only its headroom gives nothing:
    // the plain refusal.
    let (ok, give) = room_possible(2 * G + 100 * M, 2 * G, &[h(8 * G, head)], head);
    assert!(!ok);
    assert_eq!(give, 0);
    // Enough free already: nothing to give.
    assert!(room_possible(G, 2 * G, &[], head).0);
}

#[test]
fn a_held_floor_is_kept_from_the_folders_until_it_is_dropped() {
    let _t = holds_test();
    let p = 16 * G;
    let r = reserve(p);
    assert_eq!(kept(p), r);
    {
        let _h = hold_for_test(3 * G);
        let fl = Floor::now(p);
        assert_eq!(fl.kept(), 3 * G);
        // Above the floor, only what is above it may be given; nothing
        // grows into it.
        assert_eq!(pass_plan(&fl, 3 * G as i64, &[h(8 * G, G)], 0).0, vec![0]);
        assert_eq!(pass_plan(&fl, 4 * G as i64, &[h(8 * G, G)], 0).0, vec![G as i64]);
    }
    assert_eq!(kept(p), r);
}

// --- fix round 1 (T262): one check per finding, written before its fix.

#[test]
fn f2_while_held_the_loop_does_not_chase_the_updates_writes() {
    let p = 16 * G;
    let r = reserve(p) as i64;
    let fl = Floor::with(p, 3 * G);
    // bootc has written: the partition is between the reserve and the
    // floor. Nothing is taken back, nothing given.
    assert_eq!(fl.avail(r + 512 * M as i64), 0);
    assert_eq!(pass_plan(&fl, r + 512 * M as i64, &[h(8 * G, 4 * G)], 0).0, vec![0]);
    // Below the reserve: the ordinary rule.
    assert_eq!(fl.avail(r - 512 * M as i64), -(512 * M as i64));
    // Above the floor: only what is above it may be given.
    assert_eq!(fl.avail(4 * G as i64), (G) as i64);
    // No hold: as before.
    assert_eq!(Floor::with(p, 0).avail(r + 512 * M as i64), 512 * M as i64);
}

#[test]
fn f3_a_sign_in_during_a_hold_gets_what_it_needs() {
    let p = 16 * G;
    let fl = Floor::with(p, 3584 * M);
    // The case measured on 2026-12-21: the hold took all the folders
    // could give; the partition holds the floor and a little more.
    let free0 = 3650 * M as i64;
    let rooms = signin_rooms(&fl, free0);
    // A full folder (2 MiB free) needs min_free; nothing optional.
    let need = settings().min_free - 2 * M;
    assert_eq!(signin_growth(0, need, rooms), need);
    // Its optional share stays limited by the floor.
    assert!(signin_growth(G, 0, rooms) <= (free0 - fl.kept() as i64) as u64);
    // Without a hold, as before.
    let fl0 = Floor::with(p, 0);
    let rooms0 = signin_rooms(&fl0, free0);
    assert_eq!(signin_growth(G, need, rooms0), G);
}

#[test]
fn f4_a_plan_reads_the_holds_once() {
    let _t = holds_test();
    let p = 16 * G;
    let fl = {
        let _h = hold_for_test(3 * G);
        Floor::now(p)
    };
    // The hold is gone; the snapshot still says one thing.
    assert_eq!(fl.held, 3 * G);
    assert_eq!(fl.kept(), 3 * G);
    assert_eq!(Floor::now(p), Floor::with(p, 0));
}

#[test]
fn f5_the_take_back_only_shrinks_and_only_what_is_needed() {
    let keep = headroom(16 * G);
    let have = [h(8 * G, 6 * G), h(8 * G, G)];
    let t = take_back(G, &have, keep);
    // No folder grows.
    for (x, hv) in t.iter().zip(&have) {
        assert!(*x == 0 || *x < hv.size, "{t:?}");
    }
    // The one with most free gives; the other is not touched.
    assert_eq!(t[1], 0, "{t:?}");
    let got: u64 = t.iter().zip(&have).filter(|(x, _)| **x > 0).map(|(x, hv)| released(hv.size, *x)).sum();
    assert!(got >= G && got < G + STEP, "{got}");
}

#[test]
fn f6_rounding_does_not_refuse_room_that_exists() {
    let keep = headroom(16 * G);
    // An image end on a STEP boundary: a folder whose free space is its
    // headroom plus one STEP gives exactly that STEP.
    let size = 8 * G - DATA_OFFSET;
    let one = h(size, keep + STEP);
    assert!(room_possible(2 * G + STEP, 2 * G, &[one], keep).0);
    // Two folders with plenty: 160 MiB is reached in one take-back.
    let have = [h(size, 4 * G), h(size, 4 * G)];
    let t = take_back(160 * M, &have, keep);
    let got: u64 = t.iter().zip(&have).filter(|(x, _)| **x > 0).map(|(x, hv)| released(hv.size, *x)).sum();
    assert!(got >= 160 * M, "{t:?} gives {got}");
}

#[test]
fn f7_busy_and_failed_are_not_a_shortage() {
    assert_eq!(room_verdict(G, 2 * G, true, false, false), "Busy");
    assert_eq!(room_verdict(G, 2 * G, false, false, true), "Busy");
    assert_eq!(room_verdict(G, 2 * G, false, true, false), "Failed");
    assert_eq!(room_verdict(G, 2 * G, false, false, false), "NoRoom");
    assert_eq!(room_verdict(2 * G, 2 * G, true, true, true), "ok");
}

#[test]
fn f9_a_shrink_keeps_the_headroom_of_what_was_written_since() {
    // Planned with 2 GiB free; 512 MiB written since: the target moves up.
    let keep = headroom(16 * G);
    let (size, free_now) = (8 * G, 1536 * M);
    let to = clamp_shrink(size - (2 * G - keep), size, free_now, keep);
    assert_eq!(to, size - free_now + keep);
}

#[test]
fn f10_the_headroom_is_out_of_warning() {
    for gib in [10u64, 16, 24, 32, 64, 100, 1000] {
        let p = gib * G;
        assert_ne!(level(headroom(p), p), "warning", "{gib} GiB");
        assert_eq!(headroom(p) % PIECE, 0);
    }
}

#[test]
fn f11_free_exactly_at_the_need_is_taken_back_a_little_more() {
    assert!(take_back_wanted(2 * G, 2 * G));
    assert!(take_back_wanted(2 * G + STEP - 1, 2 * G));
    assert!(!take_back_wanted(2 * G + STEP, 2 * G));
}

#[test]
fn f15_a_hold_ends_at_its_ceiling_whatever_its_connection() {
    let _t = holds_test();
    let _h = hold_until_for_test(3 * G, Instant::now());
    assert_eq!(held(), 0);
}

// --- review round 2 (T262): one check per ruling, written before its fix.

/// A world for the take-back's passes: the partition's free space, and
/// donors that give what a shrink releases, nothing, or are busy.
struct World {
    free: u64,
    need: u64,
    have: Vec<Have>,
    /// Per donor: "gives", "nothing", "busy", "little" (64 MiB a shrink).
    kind: Vec<&'static str>,
}

fn run_world(w: &mut World, keep: u64, late: &dyn Fn() -> bool) -> Passes {
    let names: Vec<String> = (0..w.have.len()).map(|i| format!("d{i}")).collect();
    let w = std::cell::RefCell::new(w);
    take_back_passes(
        &names,
        keep,
        &mut || {
            let w = w.borrow();
            Ok(w.need.saturating_sub(w.free))
        },
        &mut |i| {
            let w = w.borrow();
            if w.kind[i] == "busy" { None } else { Some(Ok(w.have[i])) }
        },
        &mut |i, to| {
            let mut w = w.borrow_mut();
            let h = w.have[i];
            match w.kind[i] {
                "busy" => Shrunk::Busy("busy".into()),
                "nothing" => Shrunk::To(h.size),
                k => {
                    let to = if k == "little" { h.size - STEP } else { to };
                    w.free += released(h.size, to);
                    w.have[i] = Have { size: to, free: h.free - (h.size - to), max: h.max };
                    Shrunk::To(to)
                }
            }
        },
        late,
    )
}

#[test]
fn g1_a_hold_does_not_raise_what_a_folder_keeps() {
    let p = 16 * G;
    let r = reserve(p) as i64;
    let fl = Floor::with(p, 3 * G);
    // The partition 1 GiB below its reserve during a hold: the ordinary
    // recovery, each folder down to min_free, not the update's headroom.
    let (d, _) = pass_plan(&fl, r - G as i64, &[h(8 * G, G)], band(p));
    assert_eq!(d, vec![-((G - settings().min_free) as i64)]);
    assert_eq!(d, pass_plan(&Floor::with(p, 0), r - G as i64, &[h(8 * G, G)], band(p)).0);
}

#[test]
fn g2_growth_starts_above_the_held_floor() {
    let p = 16 * G;
    let r = reserve(p) as i64;
    let fl = Floor::with(p, 3 * G);
    // Between the reserve and the floor, above it, below the reserve:
    // the line is the floor, so space freed below it (a sign-out) is
    // given to no one's growth.
    for free in [r + 512 * M as i64, 4 * G as i64, r - 512 * M as i64] {
        assert_eq!(pass_plan(&fl, free, &[h(8 * G, G)], band(p)).1, 3 * G as i64, "{free}");
    }
    // No hold: the reserve.
    assert_eq!(pass_plan(&Floor::with(p, 0), r + 512 * M as i64, &[h(8 * G, G)], band(p)).1, r);
    // A sign-in's optional room: above the floor only, however free
    // space moved since the plan; what it needs: above half the reserve.
    let rooms = signin_rooms(&fl, r + 768 * M as i64);
    assert!(rooms.0 <= 0, "{rooms:?}");
    assert_eq!(rooms.1, r / 2 + 768 * M as i64);
}

#[test]
fn g3_a_sign_in_takes_what_it_needs_with_or_without_a_hold() {
    let p = 200 * G;
    let need = settings().min_free;
    let half = reserve(p) / 2;
    // Below half the reserve, hold or not: what is short comes from the
    // others, the holes counted with the need.
    for held in [0, 50 * G] {
        let fl = Floor::with(p, held);
        assert_eq!(need_short(&fl, 0, need, half - 100 * M), need + 100 * M);
        assert_eq!(need_short(&fl, 64 * M, need, half + need), 64 * M);
        assert_eq!(need_short(&fl, 64 * M, 0, half), 64 * M);
        assert_eq!(need_short(&fl, 0, need, half + need), 0);
        assert_eq!(need_short(&fl, 0, 0, 0), 0);
    }
    // Rounded up to a piece.
    assert_eq!(need_short(&Floor::with(p, 0), 0, need - 4096, half), need);
}

#[test]
fn g3_the_need_is_rounded_up() {
    let my_free = 4096;
    let grow = signin_grow(0, settings().min_free - my_free, (0, 10 * G as i64), 10 * G);
    assert!(my_free + grow >= settings().min_free, "{grow}");
    assert_eq!(grow % PIECE, 0);
}

#[test]
fn g3_a_donor_that_gives_nothing_does_not_end_the_passes() {
    // The first reading's case: the donor with the most free space
    // cannot shrink (its chunks); another can.
    let keep = settings().min_free;
    let mut w = World { free: 0, need: G, have: vec![h(8 * G, 4 * G), h(8 * G, 3 * G)], kind: vec!["nothing", "gives"] };
    let p = run_world(&mut w, keep, &|| false);
    assert!(w.free >= w.need, "{p:?}, free {}", w.free);
    assert!(p.left_out[0] && !p.left_out[1], "{p:?}");
    assert!(!p.busy && !p.failed && !p.exhausted, "{p:?}");
}

#[test]
fn h1_a_busy_folder_is_left_out_and_said() {
    let keep = settings().min_free;
    // The others give enough: the room is made, and the busy one was
    // never waited for.
    let mut w = World { free: 0, need: G, have: vec![h(8 * G, 4 * G), h(8 * G, 3 * G)], kind: vec!["busy", "gives"] };
    let p = run_world(&mut w, keep, &|| false);
    assert!(w.free >= w.need, "{p:?}");
    // They do not: Busy, not NoRoom.
    let mut w = World { free: 0, need: 2 * G, have: vec![h(8 * G, 4 * G), h(8 * G, G)], kind: vec!["busy", "gives"] };
    let p = run_world(&mut w, keep, &|| false);
    assert_eq!(room_verdict(w.free, w.need, p.busy || p.exhausted, p.failed, p.late), "Busy", "{p:?}");
    // One shrink of a room request has the shrink's own budget at most.
    assert_eq!(room_shrink_budget(ROOM_BUDGET), settings().shrink_budget.min(ROOM_BUDGET));
}

#[test]
fn h2_out_of_passes_or_time_is_busy_not_no_room() {
    let keep = settings().min_free;
    // Still giving after three passes: Busy.
    let mut w = World { free: 0, need: G, have: vec![h(8 * G, 4 * G)], kind: vec!["little"] };
    let p = run_world(&mut w, keep, &|| false);
    assert!(w.free < w.need && p.exhausted, "{p:?}");
    assert_eq!(room_verdict(w.free, w.need, p.busy || p.exhausted, p.failed, p.late), "Busy");
    // Under 100 ms left: Busy.
    let mut w = World { free: 0, need: G, have: vec![h(8 * G, 4 * G)], kind: vec!["gives"] };
    let p = run_world(&mut w, keep, &|| true);
    assert!(p.late, "{p:?}");
    assert_eq!(room_verdict(w.free, w.need, p.busy || p.exhausted, p.failed, p.late), "Busy");
    // A folder that has nothing to give, every folder measured, time
    // left: NoRoom.
    let mut w = World { free: 0, need: G, have: vec![h(8 * G, keep)], kind: vec!["gives"] };
    let p = run_world(&mut w, keep, &|| false);
    assert_eq!(room_verdict(w.free, w.need, p.busy || p.exhausted, p.failed, p.late), "NoRoom", "{p:?}");
}

#[test]
fn h2_a_partition_that_cannot_be_read_is_failed() {
    let names = vec!["d0".to_string()];
    let p = take_back_passes(&names, 0, &mut || Err("statfs: EIO".into()), &mut |_| Some(Ok(h(8 * G, 4 * G))),
                             &mut |_, to| Shrunk::To(to), &|| false);
    assert!(p.failed, "{p:?}");
}

#[test]
fn h2_a_folder_being_closed_or_out_of_time_is_busy_not_failed() {
    assert_eq!(shrink_error_kind("stopped: the folder is being closed; nothing punched"), "Busy");
    assert_eq!(shrink_error_kind("resize to 900 MiB: stopped: the folder is being closed; cancelled"), "Busy");
    assert_eq!(shrink_error_kind("resize to 900 MiB: no answer after 10 s; cancelled"), "Busy");
    assert_eq!(shrink_error_kind("resize to 900 MiB: ERROR: unable to resize: Input/output error"), "Failed");
}

#[test]
fn h3_a_folder_found_under_what_it_keeps_is_grown_back() {
    assert_eq!(grow_back(300 * M, 820 * M, G), 520 * M);
    assert_eq!(grow_back(300 * M + 5, 820 * M, G), 520 * M);
    assert_eq!(grow_back(900 * M, 820 * M, G), 0);
}

// --- review round 3 (T262): one check per ruling, written before its fix.

#[test]
fn r1_the_grow_back_is_at_most_what_the_shrink_took() {
    // A folder shrunk by 100 MiB, whose person then wrote 600 MiB: found
    // 520 MiB under what it keeps, it is grown back by what the shrink
    // took and no more (not out of the reserve, not out of a floor held).
    assert_eq!(grow_back(300 * M, 820 * M, 100 * M), 100 * M);
    assert_eq!(grow_back(300 * M, 820 * M, 900 * M), 520 * M);
}

#[test]
fn r2_a_shrink_stopped_or_out_of_time_is_busy_not_nothing() {
    // The folder is leaving, or the budget ran out: the size is returned
    // unchanged, and that is Busy for the take-back.
    let budget = Duration::from_secs(20);
    let (none, spent) = (Duration::ZERO, budget);
    assert!(shrink_was_cut(8 * G, 8 * G, true, none, budget), "leaving");
    assert!(shrink_was_cut(8 * G, 8 * G, false, spent, budget), "out of its budget");
    assert!(!shrink_was_cut(8 * G, 8 * G, false, none, budget), "refused for room at every target");
    assert!(!shrink_was_cut(8 * G, 7 * G, true, none, budget), "it gave something");
    assert!(matches!(shrunk("u", 1, Some(Ok(8 * G)), true), Shrunk::Busy(_)));
    assert_eq!(shrunk("u", 1, Some(Ok(8 * G)), false), Shrunk::To(8 * G));
    // A cut shrink is not "nothing" for the request: Busy, not NoRoom.
    let names = vec!["d0".to_string()];
    let big = h(8 * G, 4 * G);
    let p = take_back_passes(&names, settings().min_free, &mut || Ok(G), &mut |_| Some(Ok(big)),
                             &mut |_, _| shrunk("u", 1, Some(Ok(big.size)), true), &|| false);
    assert!(p.busy, "{p:?}");
    assert_eq!(room_verdict(0, G, p.busy || p.exhausted, p.failed, p.late), "Busy");
}

#[test]
fn no_folder_is_asked_for_a_shortage_one_reading_saw() {
    let names = vec!["d0".to_string()];
    let big = h(8 * G, 4 * G);
    let mut readings = [G, 0].into_iter();
    let mut asked = 0;
    let p = take_back_passes(&names, 0, &mut || Ok(readings.next().unwrap_or(0)), &mut |_| Some(Ok(big)),
                             &mut |_, _| {
                                 asked += 1;
                                 Shrunk::To(G)
                             }, &|| false);
    assert_eq!(asked, 0, "{p:?}");
}

#[test]
fn a_shortage_is_read_once_with_nobody_to_ask_or_no_time() {
    for (names, late) in [(vec![], false), (vec!["d0".to_string()], true)] {
        let mut reads = 0;
        take_back_passes(&names, 0, &mut || { reads += 1; Ok(G) }, &mut |_| None, &mut |_, _| Shrunk::To(G), &|| late);
        assert_eq!(reads, 1, "{names:?} {late}");
    }
}

#[test]
fn r3_a_third_pass_that_took_nothing_is_not_exhausted() {
    let keep = settings().min_free;
    let calls = std::cell::Cell::new(0);
    let names = vec!["d0".to_string()];
    let big = h(8 * G, 4 * G);
    // Passes one and two take a piece each; the third finds the donor
    // giving nothing.
    let p = take_back_passes(&names, keep, &mut || Ok(G), &mut |_| Some(Ok(big)),
                             &mut |_, _| {
                                 calls.set(calls.get() + 1);
                                 Shrunk::To(if calls.get() <= 2 { big.size - STEP } else { big.size })
                             }, &|| false);
    assert_eq!(calls.get(), 3, "{p:?}");
    assert!(!p.exhausted && !p.busy && !p.failed && !p.late, "{p:?}");
    assert_eq!(room_verdict(0, G, p.busy || p.exhausted, p.failed, p.late), "NoRoom");
    // Still giving at the third pass: exhausted, as before.
    let p = take_back_passes(&names, keep, &mut || Ok(G), &mut |_| Some(Ok(big)),
                             &mut |_, _| Shrunk::To(big.size - STEP), &|| false);
    assert!(p.exhausted, "{p:?}");
}

#[test]
fn one_folder_gets_everything_above_the_reserve() {
    assert_eq!(plan(10 * G as i64, &[h(2 * G, G)], 64 * M, 256 * M), vec![10 * G as i64]);
    // Within the band: nothing.
    assert_eq!(plan(32 * M as i64, &[h(2 * G, G)], 64 * M, 256 * M), vec![0]);
    // The reserve eaten into by 1 GiB: the folder gives 1 GiB back.
    assert_eq!(plan(-(G as i64), &[h(4 * G, 3 * G)], 64 * M, 256 * M), vec![-(G as i64)]);
    // It cannot give what it does not have free (keeps 256 MiB).
    assert_eq!(plan(-(4 * G as i64), &[h(4 * G, G)], 64 * M, 256 * M), vec![-(768 * M as i64)]);
}

/// Folders as the passes see them, and what is free on the partition
/// (T2479), moved with the service's own plans (`Look`).
#[derive(Clone, Debug)]
struct Shared {
    /// Free above the floor; below 0, that much of the reserve is gone.
    left: i64,
    floor: Floor,
    have: Vec<Have>,
    /// What is set aside past the end of each.
    past: Vec<u64>,
    reads: Vec<Reads>,
    /// The bookkeeping of those a test says it of.
    books: Vec<Option<Books>>,
    /// Of a growth, the part in `n` that each file system keeps for itself
    /// and never shows as free; 0: none.
    keeps: Vec<u64>,
    /// How many more growths of each fail once their room is set aside, or
    /// find no room for the first piece.
    fails: Vec<usize>,
    no_piece: Vec<usize>,
    put_off: Vec<PutOff>,
    /// What a growth costs the partition besides.
    besides: u64,
    band: u64,
    now: Instant,
    /// Resizes asked for, and commits for a second look.
    asked: usize,
    commits: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Reads {
    Now,
    Busy,
    Never,
    /// Leaving, failed, or a program on it has not ended.
    CannotGrow,
}

/// The reserve in the model.
const KEPT: u64 = 4 * G;

impl Shared {
    fn new(left: u64, have: &[Have]) -> Shared {
        let n = have.len();
        Shared { left: left as i64, floor: Floor { reserve: KEPT, held: 0 }, have: have.to_vec(), past: vec![0; n], reads: vec![Reads::Now; n],
                 books: vec![None; n], keeps: vec![0; n], fails: vec![0; n], no_piece: vec![0; n], put_off: vec![PutOff::default(); n], besides: 0, band: G,
                 now: Instant::now(), asked: 0, commits: 0 }
    }

    fn free(&self) -> u64 {
        (self.floor.kept() as i64 + self.left).max(0) as u64
    }

    fn look(&self) -> Look {
        let have = self.have.iter().zip(&self.reads).map(|(h, r)| {
            Some(((*r != Reads::Never).then_some(*h), matches!(r, Reads::Now | Reads::CannotGrow)))
        });
        let not_now = self.put_off.iter().zip(&self.reads).map(|(p, r)| (false, *r == Reads::CannotGrow || p.holds(self.now, self.free())));
        let mut l = Look { floor: self.floor, free: self.free(), band: self.band, have: have.collect(), past: self.past.clone(), not_now: not_now.collect(),
            books: self.books.iter().map(|b| b.map_or(BOOKS_FINE, |b| books_want(&b))).collect() };
        for (p, h) in l.past.iter_mut().zip(&self.have) {
            *p = if h.free < l.band.max(settings().min_free) { *p } else { 0 };
        }
        l
    }

    /// As `grow_by` does it: what is set aside already is used first.
    fn grow(&mut self, i: usize, by: u64) {
        self.asked += 1;
        if self.no_piece[i] > 0 {
            self.no_piece[i] -= 1;
            let free = self.free();
            return self.put_off[i].failed(self.now, Some(free));
        }
        let by = by.min(self.have[i].max - self.have[i].size);
        let new = by.saturating_sub(self.past[i]);
        assert!(new as i64 <= self.left.max(0), "the reserve, or a floor, was touched: {self:?}");
        self.left -= (new + self.besides) as i64;
        self.past[i] += new;
        if self.fails[i] > 0 {
            self.fails[i] -= 1;
            return self.put_off[i].failed(self.now, None);
        }
        self.past[i] -= by;
        self.put_off[i] = PutOff::default();
        if let Some(b) = &mut self.books[i] {
            b.unallocated += by;
        }
        let kept = by.checked_div(self.keeps[i]).unwrap_or(0);
        let h = &mut self.have[i];
        (h.size, h.free) = (h.size + by, h.free + by - kept);
    }

    /// As the punch does it: from the next multiple of `STEP`.
    fn shrink(&mut self, i: usize, by: u64) {
        self.asked += 1;
        let h = &mut self.have[i];
        let had = h.size + self.past[i];
        (h.size, h.free) = (h.size - by, h.free - by);
        if let Some(b) = &mut self.books[i] {
            b.unallocated = b.unallocated.saturating_sub(by);
        }
        let now = had.min(punch_from(DATA_OFFSET + h.size) - DATA_OFFSET);
        self.left += (had - now) as i64;
        self.past[i] = now - h.size;
    }

    /// One pass, and the five seconds after it. What each folder got.
    fn pass(&mut self) -> Vec<i64> {
        let was: Vec<i64> = self.have.iter().map(|h| h.size as i64).collect();
        let mut now = self.look();
        let d = now.moves();
        let acts = d.iter().any(|d| *d != 0);
        self.commits += usize::from(acts || !now.last_room().is_empty());
        for i in (0..d.len()).filter(|i| d[*i] < 0) {
            self.shrink(i, d[i].unsigned_abs());
        }
        for i in now.growing(&d) {
            let by = growth(d[i], self.left.max(0) as u64);
            if by >= PIECE {
                self.grow(i, by);
            }
        }
        if acts {
            now = self.look();
        }
        if now.moves().iter().all(|d| *d == 0) {
            for r in now.last_room() {
                assert!(self.reads[r.i] == Reads::Now, "{self:?}");
                if let Some(r) = r.out_of(self.left.max(0) as u64) {
                    self.grow(r.i, r.grows());
                }
            }
        }
        self.now += Duration::from_secs(5);
        self.have.iter().zip(was).map(|(h, was)| h.size as i64 - was).collect()
    }

    /// The passes that ask for something until one asks for nothing.
    fn passes(&mut self) -> usize {
        (0..1000).find(|_| {
            let was = (self.asked, self.commits);
            self.pass();
            (self.asked, self.commits) == was
        }).unwrap_or_else(|| panic!("never at rest: {self:?}"))
    }
}

/// Full, or nearly: `free` free, at the end of its image.
fn at_its_end(free: u64) -> Have {
    Have { size: 10 * G, free, max: 10 * G }
}

// Task T2479: the band keeps nothing from a folder that runs out.
#[test]
fn a_folder_that_runs_out_gets_what_is_left_under_the_band() {
    let given = |left: u64, have: &[Have]| Shared::new(left, have).pass().iter().map(|d| d / M as i64).collect::<Vec<_>>();
    // A disk of 200 GB and more: its band is 1 GiB.
    assert_eq!(given(900 * M, &[h(100 * G, 0)]), [900]);
    // However little, in whole pieces.
    assert_eq!(given(3 * M + 7, &[h(100 * G, 0)]), [3]);
    assert_eq!(given(M - 1, &[h(100 * G, 0)]), [0]);
    // One that has some waits for a whole 64 MiB; one with enough gets none.
    assert_eq!(given(63 * M, &[h(100 * G, 64 * M)]), [0]);
    assert_eq!(given(64 * M, &[h(100 * G, 64 * M)]), [64]);
    assert_eq!(given(900 * M, &[h(100 * G, G - M)]), [900]);
    assert_eq!(given(900 * M, &[h(100 * G, G)]), [0]);
    // Nothing from the reserve.
    let mut below = Shared::new(0, &[h(100 * G, 0)]);
    below.left = -5;
    assert_eq!(below.pass(), [0]);
    // Of a floor held for an update, only what is above it.
    let mut held = Shared::new(400 * M, &[h(100 * G, 0)]);
    held.floor.held = KEPT + 500 * M;
    assert_eq!((held.pass(), held.left), (vec![400 * M as i64], 0));
    // Beside a folder with enough: all of it. Nobody shrinks for it.
    assert_eq!(given(900 * M, &[h(100 * G, 0), h(100 * G, 3 * G / 2)]), [900, 0]);
    // Two that run out: half each, up to the same free space.
    assert_eq!(given(900 * M, &[h(100 * G, 0), h(100 * G, 0)]), [450, 450]);
    assert_eq!(given(900 * M, &[h(100 * G, 0), h(100 * G, 200 * M)]), [550, 350]);
    // The ordinary moves come first and stay as they were.
    // A shrink's punch leaves what is under 64 MiB, here 48.
    assert_eq!(given(0, &[h(30 * G, 20 * G), h(2 * G, 0)]), [-10 * 1024, 10 * 1024 - 48]);
}

/// A 4 GiB folder's figures (task T2494), with `room` left beside the
/// reserve and `unallocated` in no chunk.
fn books_with(room: u64, unallocated: u64) -> Books {
    Books { unallocated, total: 262 * M, used: 262 * M - 6 * M - room, reserve: 6 * M, copies: 2 }
}

// Task T2494: a folder whose bookkeeping nears its end is one that runs
// out, whatever it reads as free, through the same rules.
#[test]
fn a_folder_short_of_bookkeeping_is_given_room() {
    // What it wants: 64 MiB of room, kept twice and past the first MiB.
    assert_eq!(books_want(&books_with(4 * M, M)), (128 * M, 0));
    assert_eq!(books_want(&books_with(63 * M, M)), (64 * M, 0));
    assert_eq!(books_want(&books_with(64 * M, M)), (0, u64::MAX));
    assert_eq!(books_want(&books_with(4 * M, 200 * M)), (0, 79 * M));
    let short = books_with(4 * M, M);
    // Two that share what is there: neither reads as running out, and
    // nothing is moved for them.
    let have = [h(100 * G, 400 * M), h(100 * G, 400 * M)];
    let two = |left: i64| {
        let mut w = Shared::new(0, &have);
        (w.left, w.band) = (left, 64 * M);
        w
    };
    let mut w = two(100 * M as i64);
    assert_eq!(w.pass(), [0, 0]);
    // With one short, it gets what it wants, the second in the list too:
    // what there is, and the rest from the other.
    for i in 0..2 {
        let mut w = two(100 * M as i64);
        w.books[i] = Some(short);
        let d = w.pass();
        assert!(d[i] == 128 * M as i64 && d[1 - i] < 0, "{d:?}");
    }
    // A floor held for an update, further under than what the other has
    // to give: nothing, and at rest.
    let mut w = two(-(400 * M as i64));
    (w.books[0], w.floor.held) = (Some(short), KEPT + 400 * M);
    assert_eq!((w.pass(), w.passes(), w.commits), (vec![0, 0], 0, 0));
    // A growth put off stays put off.
    let mut w = Shared::new(128 * M, &[h(100 * G, 20 * G), h(100 * G, 20 * G)]);
    (w.books[0], w.no_piece[0]) = (Some(short), 1);
    assert_eq!((w.pass(), w.pass(), w.asked), (vec![0, 0], vec![0, 0], 1));
}

// Its share does not take back what its bookkeeping needs, so it does not
// grow and shrink by turns, however much it reads as free; and another's
// share does not take the room before it.
#[test]
fn room_for_bookkeeping_is_not_taken_back_by_the_share() {
    let mut w = Shared::new(0, &[h(100 * G, 20 * G), h(2 * G, 0)]);
    w.books[0] = Some(books_with(4 * M, M));
    assert_eq!(w.pass(), [0, 0]);
    // Only what is beyond that room, in the band's steps or not at all.
    let mut w = Shared::new(0, &[h(100 * G, 20 * G), h(100 * G, 0)]);
    w.books[0] = Some(books_with(4 * M, 3 * G));
    let d = w.pass();
    assert!(d[0] < 0 && d[0].unsigned_abs() <= 3 * G - 121 * M, "{d:?}");
    // The other, far under its share, is grown after it.
    let mut w = Shared::new(200 * M, &[h(100 * G, G), h(100 * G, 20 * G)]);
    w.books[1] = Some(books_with(4 * M, M));
    assert_eq!(w.pass(), [72 * M as i64, 128 * M as i64]);
    for left in [200 * M, G, 40 * G] {
        let mut w = Shared::new(left, &[h(100 * G, 20 * G), h(100 * G, G)]);
        w.books[0] = Some(books_with(4 * M, M));
        w.passes();
        assert_eq!(books_want(&w.books[0].unwrap()).0, 0, "{w:?}");
    }
}

// What the ordinary rule would take back at the next pass is not given: the
// passes come to rest by themselves, whatever they begin with. Nobody signs
// in or out meanwhile, and nobody writes.
#[test]
fn the_last_room_and_the_share_do_not_go_round_for_ever() {
    let f = |free: u64| h(100 * G, free * M);
    for mut w in [
        Shared::new(0, &[f(1535), f(1023), f(511), at_its_end(0), at_its_end(0), at_its_end(0)]),
        Shared::new(1024 * M, &[f(1023), at_its_end(0)]),
        Shared::new(1280 * M, &[f(768), at_its_end(128 * M), at_its_end(128 * M)]),
        Shared::new(2000 * M, &[f(256), at_its_end(0), at_its_end(0)]),
        Shared::new(3060 * M, &[f(1023), f(1024), f(1024)]),
        // One waits for a whole 64 MiB beside one that does not.
        Shared::new(42 * M, &[f(149), at_its_end(0), Have { max: 10 * G + 53 * M, ..at_its_end(0) }]),
    ] {
        let was = w.clone();
        assert!(w.passes() <= 1, "{was:?} came to rest late, as {w:?}");
    }
    // What is set aside past an end is in no share before it is used: a pass
    // more, for the other's.
    let mut w = Shared::new(575 * M, &[Have { max: 10 * G + 127 * M, ..at_its_end(0) }, f(449)]);
    w.past[0] = 63 * M;
    assert_eq!([w.pass(), w.pass(), w.pass()], [[127, 0], [0, 94], [0, 0]].map(|d| d.map(|d| d * M as i64).to_vec()));
    // As what a file system keeps of its growth for itself.
    let mut w = Shared::new(1024 * M, &[f(0), at_its_end(0)]);
    w.keeps[0] = 4;
    assert_eq!([w.pass(), w.pass(), w.pass()], [[512, 0], [64, 0], [0, 0]].map(|d| d.map(|d| d * M as i64).to_vec()));
    // The same for any folders: xorshift, always the same ones.
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    let mut below = |n: u64| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x % n
    };
    let mut rests = [0; RESTS + 1];
    for _ in 0..50_000 {
        let at_ends = below(2) == 0;
        // Whole pieces, or any number of bytes.
        let grain = [M, 1][below(2) as usize];
        let have: Vec<Have> = (0..1 + below(4)).map(|_| {
            let free = if below(4) == 0 { 0 } else { below(3 * G / grain) * grain };
            let more = if !at_ends { 900 * G } else if below(3) == 0 { 0 } else { below(2 * G / grain) * grain };
            Have { size: 10 * G, free, max: 10 * G + more }
        }).collect();
        let mut w = Shared::new(0, &have);
        (w.left, w.band) = ((below(5 * G / grain) * grain) as i64 - 3 * G as i64 / 2, [64 * M, 512 * M, G][below(3) as usize]);
        if below(4) == 0 {
            w.floor.held = KEPT + below(8 * G);
        }
        for i in 0..have.len() {
            w.past[i] = [0, below(STEP / grain) * grain][below(2) as usize];
            w.keeps[i] = [0, 0, 8, 4][below(4) as usize];
            w.reads[i] = [Reads::Now, Reads::Now, Reads::Now, Reads::Now, Reads::Busy, Reads::Never, Reads::CannotGrow][below(7) as usize];
        }
        // Those that cannot be asked can be later: also then nothing goes
        // to and fro.
        let was = w.clone();
        for _ in 0..2 {
            let n = w.passes();
            assert!(n <= RESTS, "{was:?} came to rest after {n} passes, as {w:?}");
            rests[n] += 1;
            // And nobody is left empty beside room.
            let empty = w.have.iter().zip(&w.reads).any(|(h, r)| *r == Reads::Now && h.free < STEP && h.max - h.size >= PIECE);
            assert!(!empty || w.left < PIECE as i64, "{was:?} came to rest as {w:?}");
            w.reads.fill(Reads::Now);
        }
    }
    rouge_peer::log!("passes until nothing is asked for: {rests:?}");
}

// Task T2494: the disk given out whole, two signed in, nobody over their
// share: the other gives what the bookkeeping takes.
#[test]
fn others_give_the_room_for_bookkeeping_where_the_disk_has_none() {
    let short = books_with(4 * M, M);
    // A small disk, and a large one, where such a folder reads as running
    // out although hundreds of MB read as free.
    for (band, free, other) in [(64 * M, 400 * M, 400 * M), (G, 580 * M, 3 * G / 2)] {
        let mut w = Shared::new(0, &[h(100 * G, free), h(100 * G, other)]);
        w.band = band;
        assert_eq!((w.pass(), w.asked), (vec![0, 0], 0));
        w.books[0] = Some(short);
        assert_eq!(w.look().stuck(), [Some(false), Some(false)]);
        let d = w.pass();
        assert_eq!(d[0], 128 * M as i64, "{d:?}");
        assert!(d[1] <= -d[0] && w.have[1].free >= w.look().low(), "{d:?} {w:?}");
        assert_eq!((books_want(&w.books[0].unwrap()).0, w.passes()), (0, 0), "{w:?}");
    }
    // The other at what it runs out under, or short of that room itself:
    // nothing, and this is said.
    for (other, books) in [(256 * M, None), (G, Some(short))] {
        let mut w = Shared::new(0, &[h(100 * G, 400 * M), h(100 * G, other)]);
        (w.band, w.books[0], w.books[1]) = (64 * M, Some(short), books);
        let d = w.pass();
        assert_eq!((d[0], w.look().stuck()[0]), (0, Some(true)), "{w:?}");
    }
    // It keeps its own bookkeeping's room: here 79 MiB can go.
    let mut w = Shared::new(0, &[h(100 * G, 400 * M), h(100 * G, G)]);
    (w.band, w.books[0], w.books[1]) = (64 * M, Some(short), Some(books_with(4 * M, 200 * M)));
    w.passes();
    assert_eq!(books_want(&w.books[1].unwrap()).0, 0, "{w:?}");
}

// Task T2875, with the figures measured in an image: the partition 1462 MiB
// under its reserve, a folder of 3284 MiB with 2179 free, 1 MiB of it in no
// chunk and 25 MiB of bookkeeping room. It gives nothing, which the journal
// says once each time that begins.
#[test]
fn a_shrink_that_the_bookkeeping_leaves_nothing_of_is_said_once() {
    let books = |unallocated| Books { unallocated, total: 32 * M, used: 1363149, reserve: 6029312, copies: 2 };
    let mut w = Shared::new(0, &[h(3284 * M, 2179 * M)]);
    (w.floor, w.left, w.band) = (Floor { reserve: 1663 * M, held: 0 }, -1462 * M as i64, 66 * M);
    // With nothing known of its bookkeeping, or room to spare, it gives.
    assert_eq!((w.look().moves(), w.look().held_back()), (vec![-1462 * M as i64], vec![Some(None)]));
    w.books[0] = Some(books(2 * G));
    assert_eq!(w.look().held_back(), [Some(None)]);
    w.books[0] = Some(books(M));
    let l = w.look();
    assert_eq!((l.moves(), l.held_back()), (vec![0], vec![Some(Some((1462 * M, 0)))]));
    let told = std::sync::atomic::AtomicBool::new(false);
    let say = |held| held_back_line(&told, held, 1462 * M);
    let line = say(l.held_back()[0].unwrap()).unwrap();
    assert!(line.contains("1462 MiB wanted back") && line.contains("leaves 0 MiB"), "{line}");
    assert_eq!(say(l.held_back()[0].unwrap()), None, "said again at the next pass");
    assert_eq!(say(None), None);
    assert!(say(l.held_back()[0].unwrap()).is_some(), "not said when it began again");
    // Above the reserve it is the shares' affair, and says nothing.
    let mut two = Shared::new(0, &[h(3284 * M, 2179 * M), h(3284 * M, 100 * M)]);
    (two.band, two.books[0]) = (66 * M, Some(books(M)));
    assert_eq!(two.look().held_back()[0], Some(None));
}

// Task T2494: the other two ways it gets nothing.
#[test]
fn a_folder_at_its_largest_or_put_off_is_stuck() {
    let short = books_with(4 * M, M);
    let mut w = Shared::new(10 * G, &[at_its_end(400 * M), h(100 * G, 20 * G), h(100 * G, 20 * G)]);
    (w.books[0], w.books[1], w.no_piece[1], w.reads[2]) = (Some(short), Some(short), 1, Reads::Busy);
    w.pass();
    assert_eq!(w.look().stuck(), [Some(true), Some(true), None]);
}

// Task T2494: with bookkeeping short anywhere, too, the passes come to rest,
// no folder is given room and has it taken back by turns, and none is made to
// run out for another.
#[test]
fn room_for_bookkeeping_does_not_go_round_for_ever() {
    let mut x = 0x2545_F491_4F6C_DD1Du64;
    let mut below = |n: u64| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x % n
    };
    let (mut most, mut given) = (0, 0);
    for _ in 0..50_000 {
        let grain = [M, 1][below(2) as usize];
        let have: Vec<Have> = (0..1 + below(4)).map(|_| {
            let free = if below(4) == 0 { 0 } else { below(3 * G / grain) * grain };
            Have { size: 10 * G, free, max: 10 * G + [0, 100 * M, 900 * G, 900 * G][below(4) as usize] }
        }).collect();
        let mut w = Shared::new(0, &have);
        // Given out whole as often as not.
        (w.left, w.band) = ([0, (below(5 * G / grain) * grain) as i64 - 3 * G as i64 / 2][below(2) as usize], [64 * M, 512 * M, G][below(3) as usize]);
        if below(8) == 0 {
            w.floor.held = KEPT + below(8 * G);
        }
        for i in 0..have.len() {
            w.past[i] = [0, below(STEP / grain) * grain][below(2) as usize];
            w.reads[i] = [Reads::Now, Reads::Now, Reads::Now, Reads::Now, Reads::Busy, Reads::Never, Reads::CannotGrow][below(7) as usize];
            w.books[i] = [None, Some(books_with(4 * M, M)), Some(books_with(below(64) * M, below(200) * M)), Some(books_with(64 * M, below(5 * G)))][below(4) as usize];
        }
        let was = w.clone();
        // Each time somebody else can be asked, on its own.
        for _ in 0..2 {
            let mut before: Vec<Vec<i64>> = vec![Vec::new(); have.len()];
            let mut n = 0;
            loop {
                let (asked, free): (_, Vec<u64>) = ((w.asked, w.commits), w.have.iter().map(|h| h.free).collect());
                let fine: Vec<bool> = w.books.iter().map(|b| b.is_some_and(|b| books_want(&b).0 == 0)).collect();
                let d = w.pass();
                if (w.asked, w.commits) == asked {
                    break;
                }
                n += 1;
                assert!(n <= 2 * RESTS, "{was:?} did not come to rest, as {w:?}");
                for (i, d) in d.iter().enumerate().filter(|(_, d)| **d != 0) {
                    assert!(*d > 0 || w.have[i].free >= free[i].min(settings().min_free), "{was:?} as {w:?}");
                    assert!(!fine[i] || books_want(&w.books[i].unwrap()).0 == 0, "{was:?} as {w:?}");
                    given += usize::from(*d < 0);
                    before[i].push(d.signum());
                }
            }
            most = most.max(n);
            for turns in before {
                assert!(turns.windows(2).filter(|w| w[0] != w[1]).count() <= 1, "{turns:?} from {was:?} as {w:?}");
            }
            w.reads.fill(Reads::Now);
        }
    }
    rouge_peer::log!("at most {most} passes until nothing is asked for, {given} shrinks");
}

/// The most passes that ask for something, with nobody writing.
const RESTS: usize = 4;

// A growth that fails is asked for some ten times in an hour, not at every
// pass, each with its commit. One that failed once gets its room soon after,
// also what it had set aside, when nothing else is left.
#[test]
fn a_growth_that_fails_is_put_off() {
    for (others, gets) in [(vec![], 900), (vec![at_its_end(0)], 450)] {
        let have = [vec![h(100 * G, 0)], others].concat();
        for (always, first_piece) in [(true, false), (true, true), (false, false), (false, true)] {
            let mut w = Shared::new(900 * M, &have);
            let n = if always { usize::MAX } else { 1 };
            if first_piece { w.no_piece[0] = n } else { w.fails[0] = n }
            if always {
                let hour = (0..720).map(|_| w.pass()[0]).sum::<i64>();
                assert!(hour == 0 && (6..=12).contains(&w.asked) && w.commits <= w.asked, "{} asked for, {} commits", w.asked, w.commits);
                // And its room is not lost once it works again.
                (w.no_piece[0], w.fails[0]) = (0, 0);
            }
            let after = (0..).find(|_| w.pass()[0] > 0).unwrap();
            assert!(after <= if always { 120 } else { 3 }, "{after} passes later");
            w.passes();
            assert_eq!((w.have[0].free, w.past[0]), (gets * M, 0), "always: {always}, no first piece: {first_piece}: {w:?}");
        }
    }
    // A partition that was full, whatever it said, is asked again as soon as
    // it says more, however long the wait has grown.
    let mut w = Shared::new(10 * M, &[h(100 * G, 0)]);
    w.no_piece[0] = 9;
    while w.no_piece[0] > 0 {
        w.pass();
    }
    assert!(w.put_off[0].wait == GROW_AGAIN_MOST && w.pass() == [0], "{w:?}");
    w.left += M as i64;
    assert_eq!(w.pass(), [11 * M as i64]);
}

// What one cannot take goes to the others at once, in whatever order.
#[test]
fn the_last_room_is_shared_the_same_in_any_order() {
    // Of those that wait, the one with the most free is the first to.
    let (near_its_end, other) = (Have { max: 10 * G + 100 * M, ..at_its_end(64 * M) }, h(100 * G, 200 * M));
    let gets = |have: [Have; 3]| Shared::new(100 * M, &have).pass();
    assert_eq!(gets([near_its_end, other, h(100 * G, 3 * G / 2)]), [100 * M as i64, 0, 0]);
    assert_eq!(gets([h(100 * G, 3 * G / 2), other, near_its_end]), [0, 0, 100 * M as i64]);
    // The share is 812 MiB: one third of these 900 and of 1.5 GiB.
    for (more, gives) in [(100 * M, [100, 800, 0]), (M / 2, [0, 812, 0]), (0, [0, 812, 0])] {
        for turned in [false, true] {
            let mut have = vec![Have { max: 10 * G + more, ..at_its_end(0) }, h(100 * G, 0), h(100 * G, 3 * G / 2)];
            let mut want = gives.map(|g| g * M as i64).to_vec();
            if turned {
                have.reverse();
                want.reverse();
            }
            let mut w = Shared::new(900 * M, &have);
            assert_eq!(w.pass(), want, "{more} bytes to its end, turned: {turned}");
            assert!(w.pass().iter().all(|d| *d == 0), "{w:?}");
        }
    }
}

// A folder that is busy, or was never measured, gets nothing of it, and
// keeps nobody else's part back.
#[test]
fn a_folder_that_cannot_be_asked_holds_no_last_room_back() {
    for turned in [false, true] {
        for (reads, left, gets) in [(Reads::Busy, 900 * M, 450 * M), (Reads::Busy, M, M), (Reads::Never, 900 * M, 450 * M), (Reads::Never, M, M),
                                    (Reads::CannotGrow, 900 * M, 450 * M), (Reads::CannotGrow, M, M)] {
            let mut w = Shared::new(left, &[h(100 * G, 0), h(100 * G, 0)]);
            w.reads = vec![Reads::Now, reads];
            let mut want = vec![gets as i64, 0];
            if turned {
                w.reads.reverse();
                want.reverse();
            }
            assert_eq!(w.pass(), want, "{reads:?}, turned: {turned}");
            assert!(w.pass().iter().all(|d| *d == 0), "{w:?}");
        }
    }
}

// One that was never measured counts as empty: what is given beside it is not
// taken back once it is.
#[test]
fn what_is_given_beside_an_unmeasured_folder_is_not_taken_back() {
    for (left, have) in [(10 * G, vec![h(100 * G, 0), h(100 * G, 0)]), (900 * M, vec![h(100 * G, 900 * M), h(100 * G, 0), h(100 * G, 0)])] {
        let mut w = Shared::new(left, &have);
        w.reads[1..].fill(Reads::Never);
        w.passes();
        w.reads.fill(Reads::Now);
        for _ in 0..5 {
            assert!(w.pass().iter().all(|d| *d >= 0), "{w:?}");
        }
    }
}

// A shrink that does not happen (its folder is busy) costs the ordinary
// growths nothing: the last room is what is there after them.
#[test]
fn the_last_room_comes_after_every_ordinary_growth() {
    let mut w = Shared::new(G, &[h(100 * G, 512 * M), h(100 * G, 0), h(100 * G, 2304 * M)]);
    w.reads[2] = Reads::Busy;
    assert_eq!(w.pass(), [0, G as i64, 0]);
}

// Two are to get 64 MiB each. The first costs the partition a little more:
// the second, which has some, waits then too.
#[test]
fn a_growth_that_costs_more_leaves_no_small_one_to_the_next() {
    let mut w = Shared::new(128 * M, &[h(100 * G, 64 * M), h(100 * G, 64 * M)]);
    w.besides = M;
    assert_eq!(w.pass(), [64 * M as i64, 0]);
}

// The system frees 1 MiB before every pass, for an hour and a half: a few
// growths, not one at each.
#[test]
fn room_freed_bit_by_bit_is_not_a_growth_at_every_pass() {
    for (free, most) in [(256 * M, 12), (0, 79)] {
        let mut w = Shared::new(0, &[h(100 * G, free)]);
        let grown = (0..1100).filter(|_| {
            w.left += M as i64;
            w.pass()[0] > 0
        }).count();
        assert!(grown <= most, "{grown} growths from {} MiB free", free >> 20);
    }
    // Nor of a folder that does not run out, whose growth a busy one's shrink
    // was to pay for.
    let mut w = Shared::new(0, &[h(100 * G, G), h(100 * G, 16 * G)]);
    w.reads[1] = Reads::Busy;
    let grown = (0..1100).filter(|_| {
        w.left += M as i64;
        w.pass()[0] > 0
    }).count();
    assert!((1..=17).contains(&grown), "{grown} growths for a shrink that does not come");
}

// A sign-in plans with the ordinary share alone: with enough free, it sets
// nothing aside for what is under the band. The pass at its end gives it.
#[test]
fn a_sign_in_sets_nothing_aside_for_the_last_room() {
    let p = 200 * G;
    let fl = Floor::with(p, 0);
    let free = (reserve(p) + 900 * M) as i64;
    let want = pass_plan(&fl, free, &[h(100 * G, 512 * M)], band(p)).0[0].max(0) as u64;
    assert_eq!(signin_grow(want, 0, signin_rooms(&fl, free), 900 * G), 0);
}

#[test]
fn two_folders_share_equally() {
    // A holds 20 GiB free, B arrives with 1 GiB free and nothing else is
    // free: each should end with 10.5 GiB free.
    let d = plan(0, &[h(30 * G, 20 * G), h(2 * G, G)], 64 * M, 256 * M);
    assert_eq!(d, vec![-((19 * G / 2) as i64), (19 * G / 2) as i64]);
    // Grows never exceed what is free plus what was taken back.
    let d = plan(G as i64, &[h(10 * G, 100 * M), h(10 * G, 100 * M)], 64 * M, 256 * M);
    assert!(d.iter().sum::<i64>() <= G as i64, "{d:?}");
    assert_eq!(d, vec![512 * M as i64, 512 * M as i64]);
}

#[test]
fn the_capacity_bounds_growth() {
    let d = plan(10 * G as i64, &[Have { size: G, free: 500 * M, max: 2 * G }], 64 * M, 256 * M);
    assert_eq!(d, vec![G as i64]);
}

#[test]
fn levels_follow_spec_31() {
    let p = 100 * G;
    assert_eq!(level(20 * G, p), "ok");
    assert_eq!(level(9 * G, p), "notice");
    assert_eq!(level(G, p), "warning");
    assert_eq!(level(100 * M, p), "urgent");
    assert_eq!(level(M, p), "full");
    // A small partition: percentages win.
    assert_eq!(level(900 * M, 10 * G), "notice");
    assert_eq!(level(400 * M, 10 * G), "urgent");
}

#[test]
fn a_superblock_is_parsed() {
    let mut b = vec![0u8; 4096];
    b[64..72].copy_from_slice(b"_BHRfS_M");
    b[120..128].copy_from_slice(&(5 * M).to_le_bytes());
    b[136..144].copy_from_slice(&1u64.to_le_bytes());
    b[201..209].copy_from_slice(&1u64.to_le_bytes());
    b[209..217].copy_from_slice(&G.to_le_bytes());
    b[217..225].copy_from_slice(&(300 * M).to_le_bytes());
    let s = parse_super(&b).unwrap();
    assert_eq!((s.size, s.used, s.chunks), (G, 5 * M, 300 * M));
    b[64] = 0;
    assert!(parse_super(&b).is_err());
}

/// T227: `gap_map`'s accounting over given extents.
#[test]
fn a_map_tells_holes_from_pending() {
    let tally = |from: u64, to: u64, ext: &[(u64, u64, u32)]| {
        let mut t = Tally::new(from, to);
        for &(l, n, fl) in ext {
            if !t.add(l, n, fl) {
                break;
            }
        }
        t.end()
    };
    let g = |holes, pending, first_hole, first_pending| Gap { holes, pending, first_hole, first_pending, writebacks: 0 };
    // An extent from before `from`, clipped; a hole then a pending
    // extent; a trailing hole.
    assert_eq!(tally(10 * M, 40 * M, &[(0, 15 * M, 0x800), (20 * M, 5 * M, 0x6), (25 * M, 5 * M, 0)]),
               g(15 * M, 5 * M, Some(15 * M), Some(20 * M)));
    // A pending extent across `to`: clipped; nothing after it counted.
    assert_eq!(tally(0, 10 * M, &[(0, 8 * M, 0), (8 * M, 8 * M, 0x4), (16 * M, M, 0)]), g(0, 2 * M, None, Some(8 * M)));
    // No extent at all: one hole.
    assert_eq!(tally(M, 3 * M, &[]), g(2 * M, 0, Some(M), None));
    // Written, unwritten and last extents count as set aside.
    assert_eq!(tally(0, 4 * M, &[(0, 2 * M, 0x800), (2 * M, 2 * M, 0x1)]), Gap::default());
}

/// T227: `decided_gap`'s policy: no write-back when nothing is
/// pending; stops at the first map with nothing pending; three at most,
/// and what is still pending then counts.
#[test]
fn pending_is_written_back_three_times_at_most() {
    let run = |maps: Vec<u64>| {
        let mut calls = Vec::new();
        let mut it = maps.into_iter();
        let g = decide(|wb| {
            calls.push(wb);
            Ok(Gap { pending: it.next().unwrap(), ..Gap::default() })
        })
        .unwrap();
        (g.pending, g.writebacks, calls)
    };
    assert_eq!(run(vec![0]), (0, 0, vec![false]));
    assert_eq!(run(vec![4096, 0]), (0, 1, vec![false, true]));
    assert_eq!(run(vec![4096, 4096, 0]), (0, 2, vec![false, true, true]));
    assert_eq!(run(vec![4096, 4096, 4096, 4096, 0]), (4096, 3, vec![false, true, true, true]));
    let a = Gap { holes: M, pending: 4096, ..Gap::default() };
    assert_eq!(a.bytes(), M + 4096);
}

#[test]
fn holes_are_found_and_allocated_in_pieces() {
    let d = crate::store::temp_dir("space-holes");
    let p = d.join("img");
    let f = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&p).unwrap();
    f.set_len(64 * M).unwrap();
    if let Err(e) = hole_bytes(&f, 0, M) {
        // tmpfs has no FIEMAP: run with TMPDIR on a disk file system.
        rouge_peer::log!("skipped: {e}");
        return;
    }
    assert_eq!(hole_bytes(&f, 0, 64 * M).unwrap(), 64 * M);
    let n = allocate(&f, 3 * M + 5, 10 * M).unwrap();
    assert!(n >= 7 * M, "{n}");
    assert_eq!(hole_bytes(&f, 3 * M, 10 * M).unwrap(), 0);
    punch(&f, 4 * M, 6 * M).unwrap();
    // Some file systems (tmpfs) report holes exactly, others in blocks.
    assert_eq!(hole_bytes(&f, 3 * M, 10 * M).unwrap(), 2 * M);
    std::fs::remove_dir_all(&d).unwrap();
}
