
/// T1803 (patch.py): the counted functions tell probe.rs that they are called.
fn probe_wrap(code: &str, api: &str) -> String {
    // By kind, as probe.rs numbers them.
    const COUNTED: &[&[&str]] = &[
        &["glFlush"],
        &["glFinish"],
        &["glFenceSync", "eglCreateSync", "eglCreateSyncKHR"],
        &["glWaitSync", "glClientWaitSync", "eglWaitSync", "eglWaitSyncKHR", "eglClientWaitSync", "eglClientWaitSyncKHR"],
        &["glDrawArrays", "glDrawArraysInstanced", "glDrawElements", "glBlitFramebuffer"],
        &["glClear"],
        &["glBindFramebuffer", "glFramebufferTexture2D"],
        &["eglMakeCurrent"],
        &["glTexImage2D", "glTexSubImage2D", "glEGLImageTargetTexture2DOES"],
        &["glGenTextures", "glGenFramebuffers", "glGenBuffers", "glGenRenderbuffers", "eglCreateImageKHR", "eglCreateImage"],
        &["glDeleteTextures", "glDeleteFramebuffers", "glDeleteBuffers", "glDeleteRenderbuffers", "eglDestroyImageKHR", "eglDestroyImage"],
        &["glCheckFramebufferStatus"],
        &["glCompileShader", "glLinkProgram"],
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
        let kind = COUNTED.iter().position(|names| names.contains(&full.as_str()));
        let (Some(kind), true) = (kind, rest[body_at..].trim_start().starts_with("__gl_imports::mem::transmute")) else {
            out.push_str(&rest[..body_at]);
            rest = &rest[body_at..];
            continue;
        };
        let end = body_at + rest[body_at..].find('}').unwrap();
        let body = rest[body_at..end].trim().to_owned();
        let params = &rest[open + 1..open + rest[open..].find(") ->").unwrap()];
        let p: Vec<&str> = params.split(", ").filter(|p| *p != "&self").filter_map(|p| p.split_once(':').map(|(n, _)| n.trim())).collect();
        let told = match full.as_str() {
            "glBindFramebuffer" => format!("crate::probe::bound({});\n", p[1]),
            "glFramebufferTexture2D" => format!("crate::probe::attached({});\n", p[3]),
            _ => String::new(),
        };
        out.push_str(&rest[..body_at]);
        out.push_str(&format!("\n{told}let probe_at = crate::probe::enter({kind});\nlet probe_r = {{ {body} }};\ncrate::probe::leave({kind}, probe_at);\nprobe_r "));
        rest = &rest[end..];
        wrapped += 1;
    }
    out.push_str(rest);
    assert!(wrapped > 1, "probe_wrap: only {wrapped} functions of {api}");
    println!("cargo:warning=probe: {wrapped} functions of {api} counted");
    out
}
