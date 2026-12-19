fn main() {
    let mut buf = itoa::Buffer::new();
    println!("cargo:rustc-env=APP_BUILD_NUMBER={}", buf.format(42));
}
