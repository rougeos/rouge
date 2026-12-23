//! A copy's list of types is bounded.
//!
//! What is copied or dragged comes with the names of the types it can be given in: a request for
//! each, as many as the app likes. The list is told whole to every window that gets the keyboard
//! and to every window a drag comes over. So only the first `TYPES_MAX` are kept, and of those as
//! many as come to `BYTES_MAX` with their names. The rest are as if never announced: the copy is
//! still made and pastes in the types that are kept, where refusing it whole would paste nothing.
//!
//! No list of a real app is cut. The longest ones found, with everything in a document copied:
//! 30 types (Inkscape 1.4), and 1,076 bytes of names (LibreOffice Calc 26.2, 24 types).
//!
//! One count for each way of copying: what is copied, what is dragged, and what a program with no
//! window copies (ext-data-control).

use std::{any::Any, collections::HashMap};

use smithay::reexports::{
    wayland_protocols::ext::data_control::v1::server::ext_data_control_source_v1::{self, ExtDataControlSourceV1},
    wayland_server::{
        Resource,
        backend::ObjectId,
        protocol::wl_data_source::{self, WlDataSource},
    },
};

/// The most types kept.
pub const TYPES_MAX: usize = 256;
/// The most bytes their names come to.
pub const BYTES_MAX: usize = 16 * 1024;

/// The bytes of the name, if this request announces a type.
pub fn announces(request: &dyn Any) -> Option<usize> {
    if let Some(wl_data_source::Request::Offer { mime_type }) = request.downcast_ref() {
        return Some(mime_type.len());
    }
    match request.downcast_ref()? {
        ext_data_control_source_v1::Request::Offer { mime_type } => Some(mime_type.len()),
        _ => None,
    }
}

/// Whether what an interface's objects announce is counted here.
pub fn counted(interface: &str) -> bool {
    interface == WlDataSource::interface().name || interface == ExtDataControlSourceV1::interface().name
}

/// What has been kept of each list so far.
#[derive(Default)]
pub struct Lists(HashMap<ObjectId, Kept>);

#[derive(Default)]
struct Kept {
    types: usize,
    bytes: usize,
    full: bool,
}

impl Kept {
    /// Whether one more is kept. After the first that is not, none is.
    fn add(&mut self, bytes: usize) -> bool {
        self.full = self.full || self.types == TYPES_MAX || self.bytes + bytes > BYTES_MAX;
        if !self.full {
            self.types += 1;
            self.bytes += bytes;
        }
        !self.full
    }
}

impl Lists {
    pub fn add(&mut self, source: ObjectId, bytes: usize) -> bool {
        self.0.entry(source).or_default().add(bytes)
    }

    pub fn gone(&mut self, source: &ObjectId) {
        self.0.remove(source);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_types_are_kept_up_to_either_limit() {
        let mut short = Kept::default();
        assert_eq!((0..1000).filter(|_| short.add(10)).count(), TYPES_MAX);
        let mut long = Kept::default();
        assert_eq!((0..1000).filter(|_| long.add(200)).count(), BYTES_MAX / 200);
        // A list and not a choice: a short name after the last one kept is left out too.
        assert!(!long.add(1));
        let mut one = Kept::default();
        assert!(one.add(BYTES_MAX) && !one.add(1));
    }

    #[test]
    fn a_type_is_announced_in_each_way_of_copying() {
        let mime_type = "text/plain".to_string();
        assert_eq!(announces(&wl_data_source::Request::Offer { mime_type: mime_type.clone() }), Some(10));
        assert_eq!(announces(&ext_data_control_source_v1::Request::Offer { mime_type }), Some(10));
        assert_eq!(announces(&wl_data_source::Request::Destroy), None);
        assert_eq!(announces(&ext_data_control_source_v1::Request::Destroy), None);
        assert_eq!(announces(&5u32), None);
    }
}
