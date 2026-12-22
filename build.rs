// Incrusta el icono de Logit Browser en LogitBrowser.exe (Windows).
//
// El .ico vive en el repo como texto base64 (assets/icon.ico.b64) porque
// la subida de código solo admite archivos de texto; aquí se decodifica
// y se incrusta como recurso, para que el exe y sus accesos directos
// muestren el icono real en vez del genérico de Windows.

fn decode_base64(input: &str) -> Vec<u8> {
    fn val(c: u8) -> Option<u8> {
        match c {
            b'A'..=b'Z' => Some(c - b'A'),
            b'a'..=b'z' => Some(c - b'a' + 26),
            b'0'..=b'9' => Some(c - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let mut out = Vec::with_capacity(clean.len() * 3 / 4);
    for chunk in clean.chunks(4) {
        let mut acc: u32 = 0;
        let mut n: usize = 0;
        for &c in chunk {
            if c == b'=' {
                break;
            }
            acc = (acc << 6) | val(c).expect("base64 válido en assets/icon.ico.b64") as u32;
            n += 1;
        }
        // n símbolos válidos producen n-1 bytes, de más a menos significativo.
        for k in 0..n.saturating_sub(1) {
            out.push((acc >> (6 * n - 8 * (k + 1))) as u8);
        }
    }
    out
}

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico.b64");
    let b64 = std::fs::read_to_string("assets/icon.ico.b64")
        .expect("falta assets/icon.ico.b64");
    let ico = decode_base64(&b64);
    assert!(
        ico.len() > 4 && ico[0] == 0 && ico[1] == 0 && ico[2] == 1 && ico[3] == 0,
        "assets/icon.ico.b64 no decodifica a un .ico válido"
    );

    #[cfg(windows)]
    {
        let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR");
        let ico_path = std::path::Path::new(&out_dir).join("icon.ico");
        std::fs::write(&ico_path, &ico).expect("escribir icon.ico temporal");
        let mut res = winresource::WindowsResource::new();
        res.set_icon(ico_path.to_str().expect("ruta del icono"));
        res.set("ProductName", "Logit Browser");
        res.set("FileDescription", "Logit Browser");
        res.compile().expect("incrustar el icono en el exe");
    }
    #[cfg(not(windows))]
    let _ = ico;
}
