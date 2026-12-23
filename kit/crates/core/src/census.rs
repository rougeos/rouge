//! T566's count, for a trial only: which props and styles the nodes have, and what they weigh.
use std::collections::{BTreeMap, HashMap};
use serde_json::{Value, json};
use crate::props::Props;
use crate::style::Style;
use crate::tree::Node;

fn sz<T>(_: &T) -> usize { std::mem::size_of::<T>() }

fn props_set(p: &Props, d: &Props, f: &mut dyn FnMut(&'static str)) {
    if p.tw != d.tw { f("tw"); }
    if p.style != d.style { f("style"); }
    if p.id != d.id { f("id"); }
    if p.role != d.role { f("role"); }
    if p.label != d.label { f("label"); }
    if p.description != d.description { f("description"); }
    if p.checked != d.checked { f("checked"); }
    if p.mixed != d.mixed { f("mixed"); }
    if p.disabled != d.disabled { f("disabled"); }
    if p.expanded != d.expanded { f("expanded"); }
    if p.selected != d.selected { f("selected"); }
    if p.highlighted != d.highlighted { f("highlighted"); }
    if p.invalid != d.invalid { f("invalid"); }
    if p.sort != d.sort { f("sort"); }
    if p.multiselectable != d.multiselectable { f("multiselectable"); }
    if p.actions != d.actions { f("actions"); }
    if p.press_selects != d.press_selects { f("press_selects"); }
    if p.scroll_start != d.scroll_start { f("scroll_start"); }
    if p.follow_end != d.follow_end { f("follow_end"); }
    if p.inactive != d.inactive { f("inactive"); }
    if p.appearance != d.appearance { f("appearance"); }
    if p.focusable != d.focusable { f("focusable"); }
    if p.reveal != d.reveal { f("reveal"); }
    if p.ev != d.ev { f("ev"); }
    if p.text != d.text { f("text"); }
    if p.value != d.value { f("value"); }
    if p.placeholder != d.placeholder { f("placeholder"); }
    if p.secure != d.secure { f("secure"); }
    if p.multiline != d.multiline { f("multiline"); }
    if p.return_submits != d.return_submits { f("return_submits"); }
    if p.spelling != d.spelling { f("spelling"); }
    if p.initial_selection != d.initial_selection { f("initial_selection"); }
    if p.autofocus != d.autofocus { f("autofocus"); }
    if p.ignores_autofocus != d.ignores_autofocus { f("ignores_autofocus"); }
    if p.spring != d.spring { f("spring"); }
    if p.matched != d.matched { f("matched"); }
    if p.layout != d.layout { f("layout"); }
    if p.count != d.count { f("count"); }
    if p.estimate != d.estimate { f("estimate"); }
    if p.index != d.index { f("index"); }
    if p.scroll_value != d.scroll_value { f("scroll_value"); }
    if p.bind != d.bind { f("bind"); }
    if p.drag != d.drag { f("drag"); }
    if p.draggable != d.draggable { f("draggable"); }
    if p.handle_of != d.handle_of { f("handle_of"); }
    if p.follows_size != d.follows_size { f("follows_size"); }
    if p.horizontal != d.horizontal { f("horizontal"); }
    if p.vertical != d.vertical { f("vertical"); }
    if p.panning != d.panning { f("panning"); }
    if p.no_scroll_bar != d.no_scroll_bar { f("no_scroll_bar"); }
    if p.measure != d.measure { f("measure"); }
    if p.source != d.source { f("source"); }
    if p.scene != d.scene { f("scene"); }
    if p.params != d.params { f("params"); }
    if p.shape != d.shape { f("shape"); }
    if p.shell != d.shell { f("shell"); }
    if p.window != d.window { f("window"); }
    if p.image != d.image { f("image"); }
    if p.slot != d.slot { f("slot"); }
    if p.glyph != d.glyph { f("glyph"); }
    if p.stroke != d.stroke { f("stroke"); }
    if p.filled != d.filled { f("filled"); }
    if p.keys != d.keys { f("keys"); }
    if p.focus_group != d.focus_group { f("focus_group"); }
    if p.focus_follows != d.focus_follows { f("focus_follows"); }
    if p.default_action != d.default_action { f("default_action"); }
    if p.cancel_action != d.cancel_action { f("cancel_action"); }
    if p.popup != d.popup { f("popup"); }
    if p.active_descendant != d.active_descendant { f("active_descendant"); }
    if p.reader_focus != d.reader_focus { f("reader_focus"); }
    if p.force != d.force { f("force"); }
    if p.overlay != d.overlay { f("overlay"); }
    if p.range != d.range { f("range"); }
    if p.moves_window != d.moves_window { f("moves_window"); }
    if p.takes_pointer != d.takes_pointer { f("takes_pointer"); }
    if p.floating_panel != d.floating_panel { f("floating_panel"); }
    if p.window_controls != d.window_controls { f("window_controls"); }
    if p.window_radius != d.window_radius { f("window_radius"); }
    if p.is_window_material != d.is_window_material { f("is_window_material"); }
    if p.is_window_content != d.is_window_content { f("is_window_content"); }
    if p.cursor != d.cursor { f("cursor"); }
}
fn props_sizes(d: &Props) -> Value {
    Value::from(vec![
        json!(["tw", sz(&d.tw)]),
        json!(["style", sz(&d.style)]),
        json!(["id", sz(&d.id)]),
        json!(["role", sz(&d.role)]),
        json!(["label", sz(&d.label)]),
        json!(["description", sz(&d.description)]),
        json!(["checked", sz(&d.checked)]),
        json!(["mixed", sz(&d.mixed)]),
        json!(["disabled", sz(&d.disabled)]),
        json!(["expanded", sz(&d.expanded)]),
        json!(["selected", sz(&d.selected)]),
        json!(["highlighted", sz(&d.highlighted)]),
        json!(["invalid", sz(&d.invalid)]),
        json!(["sort", sz(&d.sort)]),
        json!(["multiselectable", sz(&d.multiselectable)]),
        json!(["actions", sz(&d.actions)]),
        json!(["press_selects", sz(&d.press_selects)]),
        json!(["scroll_start", sz(&d.scroll_start)]),
        json!(["follow_end", sz(&d.follow_end)]),
        json!(["inactive", sz(&d.inactive)]),
        json!(["appearance", sz(&d.appearance)]),
        json!(["focusable", sz(&d.focusable)]),
        json!(["reveal", sz(&d.reveal)]),
        json!(["ev", sz(&d.ev)]),
        json!(["text", sz(&d.text)]),
        json!(["value", sz(&d.value)]),
        json!(["placeholder", sz(&d.placeholder)]),
        json!(["secure", sz(&d.secure)]),
        json!(["multiline", sz(&d.multiline)]),
        json!(["return_submits", sz(&d.return_submits)]),
        json!(["spelling", sz(&d.spelling)]),
        json!(["initial_selection", sz(&d.initial_selection)]),
        json!(["autofocus", sz(&d.autofocus)]),
        json!(["ignores_autofocus", sz(&d.ignores_autofocus)]),
        json!(["spring", sz(&d.spring)]),
        json!(["matched", sz(&d.matched)]),
        json!(["layout", sz(&d.layout)]),
        json!(["count", sz(&d.count)]),
        json!(["estimate", sz(&d.estimate)]),
        json!(["index", sz(&d.index)]),
        json!(["scroll_value", sz(&d.scroll_value)]),
        json!(["bind", sz(&d.bind)]),
        json!(["drag", sz(&d.drag)]),
        json!(["draggable", sz(&d.draggable)]),
        json!(["handle_of", sz(&d.handle_of)]),
        json!(["follows_size", sz(&d.follows_size)]),
        json!(["horizontal", sz(&d.horizontal)]),
        json!(["vertical", sz(&d.vertical)]),
        json!(["panning", sz(&d.panning)]),
        json!(["no_scroll_bar", sz(&d.no_scroll_bar)]),
        json!(["measure", sz(&d.measure)]),
        json!(["source", sz(&d.source)]),
        json!(["scene", sz(&d.scene)]),
        json!(["params", sz(&d.params)]),
        json!(["shape", sz(&d.shape)]),
        json!(["shell", sz(&d.shell)]),
        json!(["window", sz(&d.window)]),
        json!(["image", sz(&d.image)]),
        json!(["slot", sz(&d.slot)]),
        json!(["glyph", sz(&d.glyph)]),
        json!(["stroke", sz(&d.stroke)]),
        json!(["filled", sz(&d.filled)]),
        json!(["keys", sz(&d.keys)]),
        json!(["focus_group", sz(&d.focus_group)]),
        json!(["focus_follows", sz(&d.focus_follows)]),
        json!(["default_action", sz(&d.default_action)]),
        json!(["cancel_action", sz(&d.cancel_action)]),
        json!(["popup", sz(&d.popup)]),
        json!(["active_descendant", sz(&d.active_descendant)]),
        json!(["reader_focus", sz(&d.reader_focus)]),
        json!(["force", sz(&d.force)]),
        json!(["overlay", sz(&d.overlay)]),
        json!(["range", sz(&d.range)]),
        json!(["moves_window", sz(&d.moves_window)]),
        json!(["takes_pointer", sz(&d.takes_pointer)]),
        json!(["floating_panel", sz(&d.floating_panel)]),
        json!(["window_controls", sz(&d.window_controls)]),
        json!(["window_radius", sz(&d.window_radius)]),
        json!(["is_window_material", sz(&d.is_window_material)]),
        json!(["is_window_content", sz(&d.is_window_content)]),
        json!(["cursor", sz(&d.cursor)]),
    ])
}
fn style_set(p: &Style, d: &Style, f: &mut dyn FnMut(&'static str)) {
    if p.dir != d.dir { f("dir"); }
    if p.wrap != d.wrap { f("wrap"); }
    if p.items != d.items { f("items"); }
    if p.justify != d.justify { f("justify"); }
    if p.self_ != d.self_ { f("self_"); }
    if p.w != d.w { f("w"); }
    if p.h != d.h { f("h"); }
    if p.min_w != d.min_w { f("min_w"); }
    if p.max_w != d.max_w { f("max_w"); }
    if p.min_h != d.min_h { f("min_h"); }
    if p.max_h != d.max_h { f("max_h"); }
    if p.grow != d.grow { f("grow"); }
    if p.shrink != d.shrink { f("shrink"); }
    if p.aspect != d.aspect { f("aspect"); }
    if p.pt != d.pt { f("pt"); }
    if p.pr != d.pr { f("pr"); }
    if p.pb != d.pb { f("pb"); }
    if p.pl != d.pl { f("pl"); }
    if p.mt != d.mt { f("mt"); }
    if p.mr != d.mr { f("mr"); }
    if p.mb != d.mb { f("mb"); }
    if p.ml != d.ml { f("ml"); }
    if p.gap != d.gap { f("gap"); }
    if p.abs != d.abs { f("abs"); }
    if p.hidden != d.hidden { f("hidden"); }
    if p.fill != d.fill { f("fill"); }
    if p.grad != d.grad { f("grad"); }
    if p.radius != d.radius { f("radius"); }
    if p.corners != d.corners { f("corners"); }
    if p.curve != d.curve { f("curve"); }
    if p.corner_smoothing != d.corner_smoothing { f("corner_smoothing"); }
    if p.bw != d.bw { f("bw"); }
    if p.bws != d.bws { f("bws"); }
    if p.bc != d.bc { f("bc"); }
    if p.bstyle != d.bstyle { f("bstyle"); }
    if p.opacity != d.opacity { f("opacity"); }
    if p.shadow != d.shadow { f("shadow"); }
    if p.blur != d.blur { f("blur"); }
    if p.bblur != d.bblur { f("bblur"); }
    if p.bsat != d.bsat { f("bsat"); }
    if p.rot != d.rot { f("rot"); }
    if p.rotate_x != d.rotate_x { f("rotate_x"); }
    if p.rotate_y != d.rotate_y { f("rotate_y"); }
    if p.perspective != d.perspective { f("perspective"); }
    if p.transform_origin != d.transform_origin { f("transform_origin"); }
    if p.scale != d.scale { f("scale"); }
    if p.scale_x != d.scale_x { f("scale_x"); }
    if p.scale_y != d.scale_y { f("scale_y"); }
    if p.off != d.off { f("off"); }
    if p.clip != d.clip { f("clip"); }
    if p.ring != d.ring { f("ring"); }
    if p.bar_top != d.bar_top { f("bar_top"); }
    if p.bar_bottom != d.bar_bottom { f("bar_bottom"); }
    if p.bar_start != d.bar_start { f("bar_start"); }
    if p.bar_end != d.bar_end { f("bar_end"); }
    if p.bar_edge != d.bar_edge { f("bar_edge"); }
    if p.bar_corners != d.bar_corners { f("bar_corners"); }
    if p.bounce_x != d.bounce_x { f("bounce_x"); }
    if p.bounce_y != d.bounce_y { f("bounce_y"); }
    if p.fade != d.fade { f("fade"); }
    if p.fade_s != d.fade_s { f("fade_s"); }
    if p.fade_e != d.fade_e { f("fade_e"); }
    if p.fade_share != d.fade_share { f("fade_share"); }
    if p.fade_min_s != d.fade_min_s { f("fade_min_s"); }
    if p.fade_min_e != d.fade_min_e { f("fade_min_e"); }
    if p.fade_reveal_s != d.fade_reveal_s { f("fade_reveal_s"); }
    if p.fade_reveal_e != d.fade_reveal_e { f("fade_reveal_e"); }
    if p.fade_inset_s != d.fade_inset_s { f("fade_inset_s"); }
    if p.fade_inset_e != d.fade_inset_e { f("fade_inset_e"); }
    if p.edge_fade != d.edge_fade { f("edge_fade"); }
    if p.edge_fade_s != d.edge_fade_s { f("edge_fade_s"); }
    if p.edge_fade_e != d.edge_fade_e { f("edge_fade_e"); }
    if p.edge_fade_t != d.edge_fade_t { f("edge_fade_t"); }
    if p.edge_fade_b != d.edge_fade_b { f("edge_fade_b"); }
    if p.edge_fade_inset_s != d.edge_fade_inset_s { f("edge_fade_inset_s"); }
    if p.edge_fade_inset_e != d.edge_fade_inset_e { f("edge_fade_inset_e"); }
    if p.edge_fade_inset_t != d.edge_fade_inset_t { f("edge_fade_inset_t"); }
    if p.edge_fade_inset_b != d.edge_fade_inset_b { f("edge_fade_inset_b"); }
    if p.edge_fade_band_s != d.edge_fade_band_s { f("edge_fade_band_s"); }
    if p.edge_fade_band_e != d.edge_fade_band_e { f("edge_fade_band_e"); }
    if p.edge_fade_band_t != d.edge_fade_band_t { f("edge_fade_band_t"); }
    if p.edge_fade_band_b != d.edge_fade_band_b { f("edge_fade_band_b"); }
    if p.edge_fade_band_from_s != d.edge_fade_band_from_s { f("edge_fade_band_from_s"); }
    if p.edge_fade_band_from_e != d.edge_fade_band_from_e { f("edge_fade_band_from_e"); }
    if p.edge_fade_band_from_t != d.edge_fade_band_from_t { f("edge_fade_band_from_t"); }
    if p.edge_fade_band_from_b != d.edge_fade_band_from_b { f("edge_fade_band_from_b"); }
    if p.size != d.size { f("size"); }
    if p.weight != d.weight { f("weight"); }
    if p.lh != d.lh { f("lh"); }
    if p.lhr != d.lhr { f("lhr"); }
    if p.tracking != d.tracking { f("tracking"); }
    if p.color != d.color { f("color"); }
    if p.italic != d.italic { f("italic"); }
    if p.mono != d.mono { f("mono"); }
    if p.liga != d.liga { f("liga"); }
    if p.tabular != d.tabular { f("tabular"); }
    if p.ul != d.ul { f("ul"); }
    if p.align != d.align { f("align"); }
    if p.truncate != d.truncate { f("truncate"); }
    if p.truncate_fade != d.truncate_fade { f("truncate_fade"); }
    if p.wrap_text != d.wrap_text { f("wrap_text"); }
    if p.lines != d.lines { f("lines"); }
    if p.select != d.select { f("select"); }
    if p.caret != d.caret { f("caret"); }
    if p.ph != d.ph { f("ph"); }
    if p.sel != d.sel { f("sel"); }
    if p.motion != d.motion { f("motion"); }
    if p.presence != d.presence { f("presence"); }
    if p.enter != d.enter { f("enter"); }
    if p.enter_delay != d.enter_delay { f("enter_delay"); }
    if p.exit != d.exit { f("exit"); }
    if p.child_exit != d.child_exit { f("child_exit"); }
    if p.blur_fade != d.blur_fade { f("blur_fade"); }
    if p.blur_trail != d.blur_trail { f("blur_trail"); }
    if p.loop_ != d.loop_ { f("loop_"); }
    if p.group != d.group { f("group"); }
    if p.ring_off != d.ring_off { f("ring_off"); }
    if p.hover != d.hover { f("hover"); }
    if p.press != d.press { f("press"); }
    if p.group_press != d.group_press { f("group_press"); }
    if p.adjacent_press != d.adjacent_press { f("adjacent_press"); }
    if p.group_focus_visible != d.group_focus_visible { f("group_focus_visible"); }
    if p.focus != d.focus { f("focus"); }
    if p.focus_visible != d.focus_visible { f("focus_visible"); }
    if p.open != d.open { f("open"); }
    if p.checked != d.checked { f("checked"); }
    if p.selected != d.selected { f("selected"); }
    if p.highlighted != d.highlighted { f("highlighted"); }
    if p.invalid != d.invalid { f("invalid"); }
    if p.disabled != d.disabled { f("disabled"); }
    if p.dark != d.dark { f("dark"); }
    if p.inactive != d.inactive { f("inactive"); }
    if p.translucent != d.translucent { f("translucent"); }
    if p.sm != d.sm { f("sm"); }
    if p.md != d.md { f("md"); }
    if p.lg != d.lg { f("lg"); }
    if p.xl != d.xl { f("xl"); }
    if p.xxl != d.xxl { f("xxl"); }
}
fn style_sizes(d: &Style) -> Value {
    Value::from(vec![
        json!(["dir", sz(&d.dir)]),
        json!(["wrap", sz(&d.wrap)]),
        json!(["items", sz(&d.items)]),
        json!(["justify", sz(&d.justify)]),
        json!(["self_", sz(&d.self_)]),
        json!(["w", sz(&d.w)]),
        json!(["h", sz(&d.h)]),
        json!(["min_w", sz(&d.min_w)]),
        json!(["max_w", sz(&d.max_w)]),
        json!(["min_h", sz(&d.min_h)]),
        json!(["max_h", sz(&d.max_h)]),
        json!(["grow", sz(&d.grow)]),
        json!(["shrink", sz(&d.shrink)]),
        json!(["aspect", sz(&d.aspect)]),
        json!(["pt", sz(&d.pt)]),
        json!(["pr", sz(&d.pr)]),
        json!(["pb", sz(&d.pb)]),
        json!(["pl", sz(&d.pl)]),
        json!(["mt", sz(&d.mt)]),
        json!(["mr", sz(&d.mr)]),
        json!(["mb", sz(&d.mb)]),
        json!(["ml", sz(&d.ml)]),
        json!(["gap", sz(&d.gap)]),
        json!(["abs", sz(&d.abs)]),
        json!(["hidden", sz(&d.hidden)]),
        json!(["fill", sz(&d.fill)]),
        json!(["grad", sz(&d.grad)]),
        json!(["radius", sz(&d.radius)]),
        json!(["corners", sz(&d.corners)]),
        json!(["curve", sz(&d.curve)]),
        json!(["corner_smoothing", sz(&d.corner_smoothing)]),
        json!(["bw", sz(&d.bw)]),
        json!(["bws", sz(&d.bws)]),
        json!(["bc", sz(&d.bc)]),
        json!(["bstyle", sz(&d.bstyle)]),
        json!(["opacity", sz(&d.opacity)]),
        json!(["shadow", sz(&d.shadow)]),
        json!(["blur", sz(&d.blur)]),
        json!(["bblur", sz(&d.bblur)]),
        json!(["bsat", sz(&d.bsat)]),
        json!(["rot", sz(&d.rot)]),
        json!(["rotate_x", sz(&d.rotate_x)]),
        json!(["rotate_y", sz(&d.rotate_y)]),
        json!(["perspective", sz(&d.perspective)]),
        json!(["transform_origin", sz(&d.transform_origin)]),
        json!(["scale", sz(&d.scale)]),
        json!(["scale_x", sz(&d.scale_x)]),
        json!(["scale_y", sz(&d.scale_y)]),
        json!(["off", sz(&d.off)]),
        json!(["clip", sz(&d.clip)]),
        json!(["ring", sz(&d.ring)]),
        json!(["bar_top", sz(&d.bar_top)]),
        json!(["bar_bottom", sz(&d.bar_bottom)]),
        json!(["bar_start", sz(&d.bar_start)]),
        json!(["bar_end", sz(&d.bar_end)]),
        json!(["bar_edge", sz(&d.bar_edge)]),
        json!(["bar_corners", sz(&d.bar_corners)]),
        json!(["bounce_x", sz(&d.bounce_x)]),
        json!(["bounce_y", sz(&d.bounce_y)]),
        json!(["fade", sz(&d.fade)]),
        json!(["fade_s", sz(&d.fade_s)]),
        json!(["fade_e", sz(&d.fade_e)]),
        json!(["fade_share", sz(&d.fade_share)]),
        json!(["fade_min_s", sz(&d.fade_min_s)]),
        json!(["fade_min_e", sz(&d.fade_min_e)]),
        json!(["fade_reveal_s", sz(&d.fade_reveal_s)]),
        json!(["fade_reveal_e", sz(&d.fade_reveal_e)]),
        json!(["fade_inset_s", sz(&d.fade_inset_s)]),
        json!(["fade_inset_e", sz(&d.fade_inset_e)]),
        json!(["edge_fade", sz(&d.edge_fade)]),
        json!(["edge_fade_s", sz(&d.edge_fade_s)]),
        json!(["edge_fade_e", sz(&d.edge_fade_e)]),
        json!(["edge_fade_t", sz(&d.edge_fade_t)]),
        json!(["edge_fade_b", sz(&d.edge_fade_b)]),
        json!(["edge_fade_inset_s", sz(&d.edge_fade_inset_s)]),
        json!(["edge_fade_inset_e", sz(&d.edge_fade_inset_e)]),
        json!(["edge_fade_inset_t", sz(&d.edge_fade_inset_t)]),
        json!(["edge_fade_inset_b", sz(&d.edge_fade_inset_b)]),
        json!(["edge_fade_band_s", sz(&d.edge_fade_band_s)]),
        json!(["edge_fade_band_e", sz(&d.edge_fade_band_e)]),
        json!(["edge_fade_band_t", sz(&d.edge_fade_band_t)]),
        json!(["edge_fade_band_b", sz(&d.edge_fade_band_b)]),
        json!(["edge_fade_band_from_s", sz(&d.edge_fade_band_from_s)]),
        json!(["edge_fade_band_from_e", sz(&d.edge_fade_band_from_e)]),
        json!(["edge_fade_band_from_t", sz(&d.edge_fade_band_from_t)]),
        json!(["edge_fade_band_from_b", sz(&d.edge_fade_band_from_b)]),
        json!(["size", sz(&d.size)]),
        json!(["weight", sz(&d.weight)]),
        json!(["lh", sz(&d.lh)]),
        json!(["lhr", sz(&d.lhr)]),
        json!(["tracking", sz(&d.tracking)]),
        json!(["color", sz(&d.color)]),
        json!(["italic", sz(&d.italic)]),
        json!(["mono", sz(&d.mono)]),
        json!(["liga", sz(&d.liga)]),
        json!(["tabular", sz(&d.tabular)]),
        json!(["ul", sz(&d.ul)]),
        json!(["align", sz(&d.align)]),
        json!(["truncate", sz(&d.truncate)]),
        json!(["truncate_fade", sz(&d.truncate_fade)]),
        json!(["wrap_text", sz(&d.wrap_text)]),
        json!(["lines", sz(&d.lines)]),
        json!(["select", sz(&d.select)]),
        json!(["caret", sz(&d.caret)]),
        json!(["ph", sz(&d.ph)]),
        json!(["sel", sz(&d.sel)]),
        json!(["motion", sz(&d.motion)]),
        json!(["presence", sz(&d.presence)]),
        json!(["enter", sz(&d.enter)]),
        json!(["enter_delay", sz(&d.enter_delay)]),
        json!(["exit", sz(&d.exit)]),
        json!(["child_exit", sz(&d.child_exit)]),
        json!(["blur_fade", sz(&d.blur_fade)]),
        json!(["blur_trail", sz(&d.blur_trail)]),
        json!(["loop_", sz(&d.loop_)]),
        json!(["group", sz(&d.group)]),
        json!(["ring_off", sz(&d.ring_off)]),
        json!(["hover", sz(&d.hover)]),
        json!(["press", sz(&d.press)]),
        json!(["group_press", sz(&d.group_press)]),
        json!(["adjacent_press", sz(&d.adjacent_press)]),
        json!(["group_focus_visible", sz(&d.group_focus_visible)]),
        json!(["focus", sz(&d.focus)]),
        json!(["focus_visible", sz(&d.focus_visible)]),
        json!(["open", sz(&d.open)]),
        json!(["checked", sz(&d.checked)]),
        json!(["selected", sz(&d.selected)]),
        json!(["highlighted", sz(&d.highlighted)]),
        json!(["invalid", sz(&d.invalid)]),
        json!(["disabled", sz(&d.disabled)]),
        json!(["dark", sz(&d.dark)]),
        json!(["inactive", sz(&d.inactive)]),
        json!(["translucent", sz(&d.translucent)]),
        json!(["sm", sz(&d.sm)]),
        json!(["md", sz(&d.md)]),
        json!(["lg", sz(&d.lg)]),
        json!(["xl", sz(&d.xl)]),
        json!(["xxl", sz(&d.xxl)]),
    ])
}
fn parts(s: &Style) -> Vec<(&'static str, &Style)> {
    let mut v = vec![];
    if let Some(b) = &s.hover { v.push(("hover", &**b)); }
    if let Some(b) = &s.press { v.push(("press", &**b)); }
    if let Some(b) = &s.group_press { v.push(("group_press", &**b)); }
    if let Some(b) = &s.adjacent_press { v.push(("adjacent_press", &**b)); }
    if let Some(b) = &s.group_focus_visible { v.push(("group_focus_visible", &**b)); }
    if let Some(b) = &s.focus { v.push(("focus", &**b)); }
    if let Some(b) = &s.focus_visible { v.push(("focus_visible", &**b)); }
    if let Some(b) = &s.open { v.push(("open", &**b)); }
    if let Some(b) = &s.checked { v.push(("checked", &**b)); }
    if let Some(b) = &s.selected { v.push(("selected", &**b)); }
    if let Some(b) = &s.highlighted { v.push(("highlighted", &**b)); }
    if let Some(b) = &s.invalid { v.push(("invalid", &**b)); }
    if let Some(b) = &s.disabled { v.push(("disabled", &**b)); }
    if let Some(b) = &s.dark { v.push(("dark", &**b)); }
    if let Some(b) = &s.inactive { v.push(("inactive", &**b)); }
    if let Some(b) = &s.translucent { v.push(("translucent", &**b)); }
    if let Some(b) = &s.sm { v.push(("sm", &**b)); }
    if let Some(b) = &s.md { v.push(("md", &**b)); }
    if let Some(b) = &s.lg { v.push(("lg", &**b)); }
    if let Some(b) = &s.xl { v.push(("xl", &**b)); }
    if let Some(b) = &s.xxl { v.push(("xxl", &**b)); }
    v
}

fn nested(s: &Style) -> usize { parts(s).iter().map(|(_, p)| 1 + nested(p)).sum() }

/// What copies of these weigh in the C library, counted by it.
fn weigh<T>(used: &dyn Fn() -> usize, make: impl FnOnce() -> Vec<T>) -> usize {
    let before = used();
    let made = make();
    let after = used();
    drop(made);
    after.saturating_sub(before)
}

pub fn census(nodes: &HashMap<crate::NodeId, Box<Node>>, used: &dyn Fn() -> usize) -> Value {
    let (dp, ds) = (Props::default(), Style::default());
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    let mut props: BTreeMap<&str, usize> = BTreeMap::new();
    let mut tw: BTreeMap<&str, usize> = BTreeMap::new();
    let mut style: BTreeMap<&str, usize> = BTreeMap::new();
    let mut sets: HashMap<String, usize> = HashMap::new();
    let mut distinct: HashMap<String, (usize, &Style)> = HashMap::new();
    let (mut tw_parts, mut style_parts) = (0, 0);
    let mut children = BTreeMap::new();
    for n in nodes.values() {
        *kinds.entry(n.kind.name()).or_default() += 1;
        *children.entry(n.children.len().min(20)).or_insert(0usize) += 1;
        let mut set = vec![];
        props_set(&n.props, &dp, &mut |f| { *props.entry(f).or_default() += 1; set.push(f); });
        *sets.entry(set.join(" ")).or_default() += 1;
        if let Some(s) = &n.props.tw {
            style_set(s, &ds, &mut |f| *tw.entry(f).or_default() += 1);
            tw_parts += nested(s);
            distinct.entry(format!("{s:?}")).or_insert((0, s)).0 += 1;
        }
        if let Some(s) = &n.props.style {
            style_set(s, &ds, &mut |f| *style.entry(f).or_default() += 1);
            style_parts += nested(s);
        }
    }
    let mut sets: Vec<_> = sets.into_iter().collect();
    sets.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    let all = || nodes.values();
    json!({
        "nodes": nodes.len(), "kinds": kinds, "props": props, "tw": tw, "style": style, "children": children,
        "tw_parts": tw_parts, "style_parts": style_parts,
        "distinct_tw": distinct.len(), "distinct_parts": distinct.values().map(|(_, s)| nested(s)).sum::<usize>(),
        "sets": sets.iter().take(25).collect::<Vec<_>>(), "how_many_sets": sets.len(),
        "size": { "node": size_of::<Node>(), "props": size_of::<Props>(), "style": size_of::<Style>(), "value": size_of::<Value>(),
            "of_props": props_sizes(&dp), "of_style": style_sizes(&ds) },
        "bytes": {
            "raw": weigh(used, || all().map(|n| Box::new(n.raw.clone())).collect()),
            "raw_tw": weigh(used, || all().filter_map(|n| n.raw.get("tw").cloned()).collect()),
            "raw_style": weigh(used, || all().filter_map(|n| n.raw.get("style").cloned()).collect()),
            "props": weigh(used, || all().map(|n| Box::new(n.props.clone())).collect()),
            "tw": weigh(used, || all().filter_map(|n| n.props.tw.clone().map(Box::new)).collect()),
            "style": weigh(used, || all().filter_map(|n| n.props.style.clone().map(Box::new)).collect()),
            "distinct_tw": weigh(used, || distinct.values().map(|(_, s)| Box::new((*s).clone())).collect()),
        },
    })
}
