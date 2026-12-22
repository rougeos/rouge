// SPDX-License-Identifier: MIT
//! Verifies that `DbusMessage::unmarshal` prevents heap amplification:
//! - Compact `ByteArray` (`ay`) decoding keeps `aay` (255 x 4096) near 1x wire size (< 1.5 MiB),
//!   avoiding 48x amplification while counting each `ay` as 1 decoded value.
//! - Excess nested value counts (> `MAX_DECODED_VALUES`, e.g. 600 inner `ay` arrays)
//!   are rejected immediately with tiny peak heap allocation (< 256 KiB).

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use rouge_biometrics_apple::dbus::{DbusError, DbusMessage, DbusValue};

struct CountingAlloc;
static CUR: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = System.alloc(l);
        if !p.is_null() {
            let c = CUR.fetch_add(l.size(), Ordering::SeqCst) + l.size();
            PEAK.fetch_max(c, Ordering::SeqCst);
        }
        p
    }

    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l);
        CUR.fetch_sub(l.size(), Ordering::SeqCst);
    }
}

#[global_allocator]
static ALLOC: CountingAlloc = CountingAlloc;

fn build_aay_wire(inner_count: usize, inner_bytes: usize) -> Vec<u8> {
    let mut m = DbusMessage::method_call(
        9,
        "io.rouge.Biometrics",
        "/io/rouge/Biometrics",
        "io.rouge.Biometrics",
        "Status",
        vec![DbusValue::Array {
            elem_sig: "ay".into(),
            items: vec![],
        }],
    );
    m.sender = Some(":1.50".into());
    let wire = m.marshal().unwrap();
    let old_len = u32::from_le_bytes([wire[4], wire[5], wire[6], wire[7]]) as usize;
    let mut raw = wire[..wire.len() - old_len].to_vec();

    let mut items_bytes = Vec::new();
    for _ in 0..inner_count {
        while items_bytes.len() % 4 != 0 {
            items_bytes.push(0);
        }
        items_bytes.extend_from_slice(&(inner_bytes as u32).to_le_bytes());
        items_bytes.extend(std::iter::repeat(0u8).take(inner_bytes));
    }
    let mut body = (items_bytes.len() as u32).to_le_bytes().to_vec();
    body.extend_from_slice(&items_bytes);
    raw[4..8].copy_from_slice(&(body.len() as u32).to_le_bytes());
    raw.extend_from_slice(&body);
    raw
}

#[test]
fn decode_amplification_aay_is_bounded_and_over_value_cap_is_rejected_with_tiny_heap() {
    // 1. 255 inner byte arrays x 4096 bytes = 1,044,480 bytes (< 1 MiB wire).
    // With compact ByteArray storage (1 byte/byte, 1 decoded value per `ay`),
    // peak heap stays well under 1.5 MiB (no 48x amplification).
    let raw_compact = build_aay_wire(255, 4096);
    assert!(raw_compact.len() < 1024 * 1024);

    let base = CUR.load(Ordering::SeqCst);
    PEAK.store(base, Ordering::SeqCst);
    let decoded = DbusMessage::unmarshal(&raw_compact).expect("compact aay 255x4096 should decode");
    let peak_compact = PEAK.load(Ordering::SeqCst).saturating_sub(base);
    assert_eq!(decoded.body[0].as_array().unwrap().len(), 255);
    assert_eq!(
        decoded.body[0].as_array().unwrap()[0].as_bytes().unwrap().len(),
        4096
    );
    drop(decoded);
    assert!(
        peak_compact < 1536 * 1024,
        "compact aay peak heap {peak_compact} bytes exceeded 1.5 MiB bound"
    );

    // 2. 600 inner `ay` arrays exceed MAX_DECODED_VALUES (512) -> rejected with tiny heap.
    let raw_many = build_aay_wire(600, 16);
    assert!(raw_many.len() < 1024 * 1024);

    let base = CUR.load(Ordering::SeqCst);
    PEAK.store(base, Ordering::SeqCst);
    let res = DbusMessage::unmarshal(&raw_many);
    let peak_many = PEAK.load(Ordering::SeqCst).saturating_sub(base);

    match res {
        Err(DbusError::Protocol(msg)) => {
            assert!(
                msg.contains("maximum decoded value count"),
                "expected MAX_DECODED_VALUES error, got: {msg}"
            );
        }
        other => panic!("expected MAX_DECODED_VALUES rejection, got: {other:?}"),
    }
    assert!(
        peak_many < 256 * 1024,
        "peak heap {peak_many} bytes exceeded 256 KiB bound"
    );
}
