//! The list of what an installed app's bundle relies on in the core (docs/interface-number.md).

mod shapes;

use std::collections::BTreeMap;
use std::rc::Rc;

#[test]
fn trial_of_the_props() {
    let found = shapes::find::<kit_core::props::Props>(shapes::Found::default(), &Rc::new(BTreeMap::new()));
    let fields: usize = found.structs.values().map(BTreeMap::len).sum();
    let words: usize = found.enums.values().map(BTreeMap::len).sum();
    println!("{} structs, {fields} fields, {} enums, {words} words, {} opaque, {} unread", found.structs.len(), found.enums.len(), found.opaque.len(), found.unread.len());
    for (t, at) in &found.opaque {
        println!("OPAQUE {t}: {at:?}");
    }
    for (p, why) in &found.unread {
        println!("UNREAD {p}: {why}");
    }
    for (t, f) in &found.structs {
        println!("STRUCT {t}");
        for (n, f) in f {
            println!("  {n}: {}{}", f.takes, match f.must_be_there { Some(true) => " MUST", Some(false) => "", None => " ?" });
        }
    }
    for (t, w) in &found.enums {
        println!("ENUM {t}: {w:?}");
    }
}
