//! `kit-intl-data FILE [LANGUAGE ...]`: writes the file that `kit-intl` reads the formats from.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [file, languages @ ..] = args.as_slice() else {
        return Err("usage: kit-intl-data FILE [LANGUAGE ...]".into());
    };
    let languages: Vec<&str> = languages.iter().map(String::as_str).collect();
    let bytes = kit_intl_data::file(&languages)?;
    std::fs::write(file, &bytes)?;
    println!("{file}: {} bytes", bytes.len());
    Ok(())
}
