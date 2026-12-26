
/// T1582 (patch.py): each generated function gets a timed guard, and what the switches need of
/// its arguments. Every call of the library's goes through these.
fn probe_wrap(code: &str, api: &str) -> String {
    let mut out = String::new();
    let mut rest = code;
    let mut wrapped = 0;
    while let Some(at) = rest.find("pub unsafe fn ") {
        let from = at + "pub unsafe fn ".len();
        let open = from + rest[from..].find('(').unwrap();
        let name = rest[from..open].to_owned();
        let Some(body_at) = rest[open..].find('{').map(|k| open + k + 1) else { break };
        if !rest[body_at..].trim_start().starts_with("__gl_imports::mem::transmute") {
            out.push_str(&rest[..body_at]);
            rest = &rest[body_at..];
            continue;
        }
        let end = body_at + rest[body_at..].find('}').unwrap();
        let body = rest[body_at..end].trim();
        let params = &rest[open + 1..open + rest[open..].find(") ->").unwrap()];
        let p: Vec<&str> = params.split(", ").filter(|p| *p != "&self").filter_map(|p| p.split_once(':').map(|(n, _)| n.trim())).collect();
        let full = format!("{api}{name}");
        let (mut before, mut bytes, mut objects) = (String::new(), String::from("0"), String::from("0"));
        if api == "gl" {
            let uniform = |comps: &str| {
                let n = p.len();
                format!("if crate::probe::same_uniform({}, std::slice::from_raw_parts({} as *const u8, {}.max(0) as usize * {comps} * 4)) {{ return; }}\n", p[0], p[n - 1], p[1])
            };
            match name.as_str() {
                // ES 3's clear of the colour, over the whole target: the filter has the scissor test off.
                "InvalidateFramebuffer" => before = "if crate::probe::halved(\"invalidate\") { return; }\nif crate::probe::halved(\"clear\") { self.Clear(0x4000); return; }\n".into(),
                "WaitSync" => before = "if crate::probe::halved(\"waits\") { return; }\n".into(),
                "UseProgram" => before = format!("crate::probe::use_program({});\n", p[0]),
                "LinkProgram" | "DeleteProgram" => before = "crate::probe::forget_uniforms();\n".into(),
                "BindBuffer" => before = format!("crate::probe::bind_buffer({}, {});\n", p[0], p[1]),
                "VertexAttribPointer" => before = format!("crate::probe::attrib_pointer({}, {}, {}, {});\n", p[0], p[1], p[2], p[4]),
                "VertexAttribDivisor" => before = format!("crate::probe::attrib_divisor({}, {});\n", p[0], p[1]),
                "DrawArrays" => bytes = format!("crate::probe::draw_bytes({}, 1)", p[2]),
                "DrawArraysInstanced" => bytes = format!("crate::probe::draw_bytes({}, {})", p[2], p[3]),
                "BufferData" => bytes = format!("if {}.is_null() {{ 0 }} else {{ {} as u64 }}", p[2], p[1]),
                "BufferSubData" => bytes = format!("{} as u64", p[2]),
                "TexImage2D" => bytes = format!("crate::probe::picture_bytes({}, {}, {}, {}, {} as *const _)", p[3], p[4], p[6], p[7], p[8]),
                "TexSubImage2D" => bytes = format!("crate::probe::picture_bytes({}, {}, {}, {}, {} as *const _)", p[4], p[5], p[6], p[7], p[8]),
                "DeleteFramebuffers" => before = format!("if crate::probe::keep_fbos({}, {}) {{ return; }}\n", p[0], p[1]),
                "GenFramebuffers" => before = format!("if crate::probe::take_fbos({}, {}) {{ return; }}\n", p[0], p[1]),
                _ => {}
            }
            if let Some(tail) = name.strip_prefix("Uniform").filter(|t| t.starts_with(|c: char| c.is_ascii_digit()) || t.starts_with("Matrix")) {
                if let Some(matrix) = tail.strip_prefix("Matrix") {
                    let d: Vec<u32> = matrix.chars().filter_map(|c| c.to_digit(10)).collect();
                    before = uniform(&(d[0] * d.get(1).copied().unwrap_or(d[0])).to_string());
                } else if tail.ends_with('v') {
                    before = uniform(&tail[..1]);
                } else {
                    let values: Vec<String> = p[1..].iter().map(|v| format!("({v} as f64).to_bits()")).collect();
                    before = format!("if crate::probe::same_uniform({}, [{}].map(u64::to_ne_bytes).as_flattened()) {{ return; }}\n", p[0], values.join(", "));
                }
                bytes = match tail {
                    t if t.ends_with('v') => format!("{}.max(0) as u64 * 4 * {}", p[1], if t.starts_with("Matrix") { "9" } else { &t[..1] }),
                    _ => format!("{}", (p.len() - 1) * 4),
                };
            }
            if name.starts_with("Gen") && p.len() == 2 || name.starts_with("Delete") && p.len() == 2 {
                objects = format!("{}.max(0) as u32", p[0]);
            }
        }
        if name.starts_with("Create") || name.starts_with("Fence") || objects == "0" && (name.starts_with("Delete") || name.starts_with("Destroy")) {
            objects = "1".into();
        }
        let guard = format!("crate::probe::call(\"{full}\", {bytes}, {objects})");
        out.push_str(&rest[..body_at]);
        out.push_str(&format!(
            "\n{before}if crate::probe::doubled(\"{full}\") {{ let _probe = {guard}; let _ = {body}; }}\nlet _probe = {guard};\n{body} "
        ));
        rest = &rest[end..];
        wrapped += 1;
    }
    out.push_str(rest);
    assert!(wrapped > 40, "probe_wrap: only {wrapped} functions of {api}");
    println!("cargo:warning=probe: {wrapped} functions of {api} timed");
    out
}
