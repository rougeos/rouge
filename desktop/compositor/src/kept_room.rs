//! Whose room lies nearer to the windows, where several pieces of the shell keep some at one edge (T2474).
//!
//! - **The library lays it out** in the order of the output's layer map: the first lies at the edge, the
//!   next beside it. That is the order in which the surfaces came, and so another at each start.
//! - **Here it is the order of the pieces' files** (pieces.rs, `order`): the smaller number lies nearer to
//!   the windows, whoever came first, and also after one has ended and started again.
//! - **On one level** it says too which is drawn over the other: the one nearer to the windows. The dock has
//!   its place in that order also while it hides and keeps no room (hiding.rs).
//! - **The question** about the paused apps (`memory` in its piece's file, paused.rs) is over all others of
//!   its level, whichever was shown later.
//! - **The windows** learn nothing of it. What is left for them is the same sum in any order.

use smithay::{
    desktop::{LayerMap, LayerSurface},
    reexports::wayland_server::Resource,
    wayland::{
        compositor::with_states,
        shell::wlr_layer::{ExclusiveZone, LayerSurfaceData},
    },
};

use crate::{shell::ShellProc, state::ClientState};

/// Which piece a surface is of (they are listed by their order), if it has a place among those at the edges.
fn piece(l: &LayerSurface, shell: &[ShellProc]) -> Option<usize> {
    let i = l.wl_surface().client()?.get_data::<ClientState>()?.shell?;
    let is_dock = shell.get(i).is_some_and(|p| p.dock.as_deref() == Some(l.namespace()));
    (is_dock || matches!(l.cached_state().exclusive_zone, ExclusiveZone::Exclusive(_))).then_some(i)
}

/// Whether a surface is the question's about the paused apps.
fn is_over_all(l: &LayerSurface, shell: &[ShellProc]) -> bool {
    let of = l.wl_surface().client().and_then(|c| c.get_data::<ClientState>()?.shell);
    of.and_then(|i| shell.get(i)).is_some_and(|p| p.memory.as_deref() == Some(l.namespace()))
}

/// The order for these to be in, from the edge on: each goes before the first of a piece with a smaller number.
/// What has no place at an edge (None) stays after what it was after.
fn settled(pieces: &[Option<usize>]) -> Vec<usize> {
    let mut order: Vec<usize> = Vec::with_capacity(pieces.len());
    for (i, piece) in pieces.iter().enumerate() {
        let nearer = piece.and_then(|p| order.iter().position(|j| pieces[*j].is_some_and(|other| other < p)));
        order.insert(nearer.unwrap_or(order.len()), i);
    }
    order
}

/// Whether a surface had its first configure, which is `is` from now on.
fn swap_configured(l: &LayerSurface, is: bool) -> bool {
    with_states(l.wl_surface(), |s| {
        let data = s.data_map.get::<LayerSurfaceData>();
        data.is_some_and(|d| std::mem::replace(&mut d.lock().unwrap().initial_configure_sent, is))
    })
}

/// Bring the map into that order. Called before it is laid out, when what a surface asks for may have changed.
pub fn settle(map: &mut LayerMap, shell: &[ShellProc]) {
    let over = map.layers().position(|l| is_over_all(l, shell));
    if map.layers().filter_map(|l| piece(l, shell)).is_sorted_by(|a, b| a >= b) && over.is_none_or(|at| at + 1 == map.len()) {
        return;
    }
    let layers: Vec<LayerSurface> = map.layers().cloned().collect();
    let mut order = settled(&layers.iter().map(|l| piece(l, shell)).collect::<Vec<_>>());
    if let Some(over) = over {
        order.retain(|i| *i != over);
        order.push(over);
    }
    let same = order.iter().enumerate().take_while(|(at, i)| at == *i).count();
    // The map can only be taken from and added to, and lays itself out each time. The sizes on the way are told
    // to nobody: the library tells none to a surface that waits for its first configure, as each now seems to.
    let told: Vec<bool> = layers.iter().map(|l| swap_configured(l, false)).collect();
    for l in &layers[same..] {
        map.unmap_layer(l);
    }
    for i in &order[same..] {
        if let Err(e) = map.map_layer(&layers[*i]) {
            tracing::warn!("layer surface: {e}");
        }
    }
    for (l, was_told) in layers.iter().zip(told) {
        swap_configured(l, was_told);
        if was_told {
            l.layer_surface().send_pending_configure();
        }
    }
    tracing::debug!("the layer surfaces are in the order of the pieces again");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The names in the order to be in; a digit is the piece of one with a place at an edge.
    fn order(names: &[&'static str]) -> Vec<&'static str> {
        let pieces: Vec<Option<usize>> = names.iter().map(|n| n.parse().ok()).collect();
        settled(&pieces).into_iter().map(|i| names[i]).collect()
    }

    #[test]
    fn the_higher_piece_lies_at_the_edge_whoever_came_first() {
        assert_eq!(order(&["2", "9"]), ["9", "2"]);
        assert_eq!(order(&["9", "2"]), ["9", "2"]);
        for came in [["1", "2", "3"], ["1", "3", "2"], ["2", "1", "3"], ["2", "3", "1"], ["3", "1", "2"], ["3", "2", "1"]] {
            assert_eq!(order(&came), ["3", "2", "1"], "{came:?}");
        }
    }

    #[test]
    fn what_has_no_place_at_an_edge_stays_where_it_is() {
        assert_eq!(order(&["a", "2", "b", "c", "9"]), ["a", "9", "2", "b", "c"], "the notices stay over the dock");
        assert_eq!(order(&["a", "9", "b", "2", "c"]), ["a", "9", "b", "2", "c"]);
        assert_eq!(order(&["a", "b"]), ["a", "b"]);
    }

    #[test]
    fn of_one_piece_the_first_stays_first() {
        assert_eq!(settled(&[Some(1), Some(1), Some(4), Some(1)]), [2, 0, 1, 3]);
    }
}
