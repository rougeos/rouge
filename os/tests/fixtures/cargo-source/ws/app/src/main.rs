fn main() {
    let _guard = scopeguard::guard((), |_| println!("done"));
    let mut buf = itoa::Buffer::new();
    println!(
        "{} {} {} {}",
        buf.format(helper::answer()),
        hex::encode(b"rouge"),
        hex::PATCHED,
        env!("APP_BUILD_NUMBER")
    );
}

#[cfg(test)]
mod tests {
    cfg_if::cfg_if! {
        if #[cfg(unix)] {
            #[test]
            fn answer() {
                assert_eq!(helper::answer(), 42);
            }
        }
    }
}
