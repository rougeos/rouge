
/// T1729 (patch.py): the counted functions tell probe.rs that they are called.
fn probe_wrap(code: &str, api: &str) -> String {
    const COUNTED: &[&str] = &[
        "glFenceSync", "glWaitSync", "glClientWaitSync", "glInvalidateFramebuffer", "glFlush", "glFinish",
        "glDrawArrays", "glDrawArraysInstanced", "glClear", "glBindTexture", "glTexImage2D", "glTexSubImage2D",
        "glBlitFramebuffer", "glEGLImageTargetTexture2DOES", "glReadPixels",
        "eglCreateSync", "eglCreateSyncKHR", "eglWaitSync", "eglWaitSyncKHR", "eglClientWaitSync", "eglClientWaitSyncKHR",
    ];
    let mut out = String::new();
    let mut rest = code;
    let mut wrapped = 0;
    while let Some(at) = rest.find("pub unsafe fn ") {
        let from = at + "pub unsafe fn ".len();
        let open = from + rest[from..].find('(').unwrap();
        let name = &rest[from..open];
        let Some(body_at) = rest[open..].find('{').map(|k| open + k + 1) else { break };
        let full = format!("{api}{name}");
        if !COUNTED.contains(&full.as_str()) || !rest[body_at..].trim_start().starts_with("__gl_imports::mem::transmute") {
            out.push_str(&rest[..body_at]);
            rest = &rest[body_at..];
            continue;
        }
        let end = body_at + rest[body_at..].find('}').unwrap();
        let body = rest[body_at..end].trim().to_owned();
        let params = &rest[open + 1..open + rest[open..].find(") ->").unwrap()];
        let p: Vec<&str> = params.split(", ").filter(|p| *p != "&self").filter_map(|p| p.split_once(':').map(|(n, _)| n.trim())).collect();
        let new = match full.as_str() {
            "glFenceSync" => format!("crate::probe::call(\"{full}\");\nlet r = {{ {body} }};\ncrate::probe::fenced(r as usize);\nr "),
            "glClientWaitSync" => format!("crate::probe::call(\"{full}\");\nif let Some(r) = crate::probe::client_wait({} as usize) {{ return r; }}\n{body} ", p[0]),
            "glBindTexture" => format!("crate::probe::bound({});\n{body} ", p[1]),
            "glTexImage2D" => format!("crate::probe::call(\"{full}\");\ncrate::probe::sized({}, {});\n{body} ", p[3], p[4]),
            _ => format!("crate::probe::call(\"{full}\");\n{body} "),
        };
        out.push_str(&rest[..body_at]);
        out.push('\n');
        out.push_str(&new);
        rest = &rest[end..];
        wrapped += 1;
    }
    out.push_str(rest);
    assert!(wrapped > 1, "probe_wrap: only {wrapped} functions of {api}");
    println!("cargo:warning=probe: {wrapped} functions of {api} counted");
    out
}
