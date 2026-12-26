//! From what the device reports to what fits in a label. Pure functions; what is not recognised comes out as is, and what is missing, empty.
use crate::{model::dec, ui::group_thousands};

/// Sin marcas registradas, frecuencias ni espacios de sobra.
pub fn limpio(s: &str) -> String {
    let mut s = s.replace('_', " ");
    for q in ["[R]", "[TM]", "(R)", "(r)", "(TM)", "(tm)", "(C)", "®", "™"] {
        s = s.replace(q, "");
    }
    let s = s.split('@').next().unwrap_or("");
    s.split_whitespace().filter(|p| !matches!(*p, "CPU" | "Processor")).collect::<Vec<_>>().join(" ")
}

/// El letrero de un procesador: familia y modelo. «13th Gen Intel(R) Core(TM) i9-13900K» → «CORE i9», «13900K».
pub fn procesador(marca: &str) -> (String, String) {
    let s = limpio(marca);
    let p: Vec<&str> = s.split(' ').collect();
    let desde = |n: usize| p.get(n..).map(|v| v.iter().take_while(|w| !w.contains("-Core") && !matches!(**w, "with" | "w/")).copied().collect::<Vec<_>>().join(" ")).unwrap_or_default();
    if let Some(i) = p.iter().position(|w| *w == "Core") {
        if let Some((familia, modelo)) = p.get(i + 1).and_then(|w| w.split_once('-')) {
            return (format!("CORE {familia}"), modelo.into());
        }
        // «Core Ultra 7 155H», «Core 7 150U»
        let n = if p.get(i + 1) == Some(&"Ultra") { i + 3 } else { i + 2 };
        if p.len() > n {
            return (p[i..n].join(" ").to_uppercase(), desde(n));
        }
    }
    if let Some(i) = p.iter().position(|w| *w == "Ryzen") {
        let n = if p.get(i + 1).is_some_and(|w| *w == "Threadripper" || *w == "AI") { i + 2 } else { i + 1 };
        let n = if p.get(n).is_some_and(|w| w.len() == 1) { n + 1 } else { n };
        return (p[i..n].join(" ").to_uppercase(), desde(n));
    }
    if let Some(i) = p.iter().position(|w| matches!(*w, "Xeon" | "EPYC" | "Celeron" | "Pentium" | "Athlon")) {
        return (p[i].to_uppercase(), desde(i + 1));
    }
    (s, String::new())
}

/// El de una tarjeta de video, sin fabricante: «RADEON RX 7800 XT», «GEFORCE RTX 4070».
pub fn grafica(nombre: &str) -> String {
    let s = limpio(nombre);
    s.split(' ').filter(|p| !matches!(*p, "AMD" | "NVIDIA" | "Intel" | "Microsoft")).collect::<Vec<_>>().join(" ").to_uppercase()
}

/// Su nombre corto para la lista: «RX 7800 XT».
pub fn grafica_corta(nombre: &str) -> String {
    let s = limpio(nombre);
    let corto = s.split(' ').filter(|p| !matches!(*p, "AMD" | "NVIDIA" | "Intel" | "Radeon" | "GeForce")).collect::<Vec<_>>().join(" ");
    if corto.len() < 3 || corto == "Graphics" { s } else { corto }
}

/// La marca de un disco a partir de su modelo: «Samsung SSD 990 EVO 1TB» → «Samsung 990 EVO». Los números de parte largos no dicen nada.
pub fn marca(modelo: &str) -> String {
    let s = limpio(modelo);
    let tamano = |p: &str| ["TB", "GB"].iter().any(|u| p.to_uppercase().strip_suffix(u).is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit() || c == '.')));
    let parte = |p: &str| (p.len() > 9 || p.contains('-')) && p.chars().any(|c| c.is_ascii_digit());
    let sobra = |p: &str| matches!(p.to_uppercase().as_str(), "SSD" | "HDD" | "NVME" | "M.2" | "SATA" | "PCIE" | "USB" | "DISK" | "DEVICE" | "DRIVE" | "SCSI" | "ATA");
    let mut v: Vec<String> = vec![];
    for p in s.split(' ').filter(|p| !p.is_empty() && !tamano(p) && !parte(p) && !sobra(p)) {
        if v.iter().map(String::len).sum::<usize>() + v.len() + p.len() > 16 {
            break;
        }
        // KINGSTON → Kingston; WD, NM790 y 990 se quedan
        let gritado = p.len() > 4 && p.chars().all(|c| c.is_ascii_uppercase());
        v.push(if gritado { p[..1].to_string() + &p[1..].to_lowercase() } else { p.into() });
    }
    v.join(" ")
}

/// La capacidad con que se vende: 2,000,398,934,016 bytes → «2 TB». Vacía si no se sabe.
pub fn capacidad(bytes: u64) -> String {
    let gb = bytes as f64 / 1e9;
    let redondo = |v: f64, u: &str| {
        let n = v.round();
        if (v - n).abs() <= v * 0.03 || v >= 100.0 { format!("{n:.0} {u}") } else { format!("{} {u}", dec(v, 1)) }
    };
    if bytes == 0 {
        String::new()
    } else if gb >= 995.0 {
        redondo(gb / 1000.0, "TB")
    } else {
        redondo(gb, "GB")
    }
}

/// «D: E:» sin espacios de sobra.
pub fn letras(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// La velocidad de un enlace: «2.5 Gbps», «100 Mbps». Vacía si no se reporta.
pub fn enlace(bits: f64) -> String {
    let (v, u) = if bits >= 1e9 { (bits / 1e9, t!("Гбит/с", "Gbps", uk: "Гбіт/с", de: "Gbit/s")) } else { (bits / 1e6, t!("Мбит/с", "Mbps", uk: "Мбіт/с", de: "Mbit/s")) };
    if bits < 1e5 { String::new() } else { format!("{} {u}", dec(v, usize::from((v - v.round()).abs() > 0.04))) }
}

/// La frase entera si cabe; si no, hasta la última pausa que quepa: «The file has no digital signature (publisher…» queda en «The file has no
/// digital signature». Una ruta no se corta en su paréntesis. Si no cabe ni así, entera, y quien la pinta le pone puntos suspensivos.
pub fn hasta_una_pausa(s: &str, mut cabe: impl FnMut(&str) -> bool) -> &str {
    let mut fin = s.len();
    while !cabe(&s[..fin]) {
        match [" — ", " – ", " - ", " (", "; ", ", ", ". "].iter().filter_map(|p| s[..fin].rfind(p)).max() {
            Some(i) if i >= 8 && !s[..i].contains('\\') => fin = i,
            _ => return s,
        }
    }
    &s[..fin]
}

/// Un entero de 5 cifras o más, con separador de miles: «254,129», o «254 129» donde la coma es de los decimales. Lo demás, igual.
pub fn miles(s: &str) -> String {
    match s.parse::<u64>() {
        Ok(n) if s.len() >= 5 && s.bytes().all(|b| b.is_ascii_digit()) => {
            let g = group_thousands(n);
            if dot!() { g } else { g.replace(',', "\u{202f}") }
        }
        _ => s.into(),
    }
}

/// El número y lo que sigue: «21,3 GB (1,2 GB)» → («21,3», «GB (1,2 GB)»); «63%» → («63», «%»).
pub fn partes(s: &str) -> (&str, &str) {
    let fin = s.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',' | ':' | '/' | '<' | '-'))).unwrap_or(s.len());
    if fin == 0 { (s, "") } else { (&s[..fin], s[fin..].trim_start()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_letrero_de_cada_procesador() {
        for (de, a, b) in [
            ("13th Gen Intel(R) Core(TM) i9-13900K", "CORE i9", "13900K"),
            ("Intel(R) Core(TM) i5-7200U CPU @ 2.50GHz", "CORE i5", "7200U"),
            ("Intel(R) Core(TM) Ultra 7 155H", "CORE ULTRA 7", "155H"),
            ("Intel(R) Core(TM) 7 150U", "CORE 7", "150U"),
            ("AMD Ryzen 9 7950X 16-Core Processor", "RYZEN 9", "7950X"),
            ("AMD Ryzen Threadripper PRO 5995WX 64-Cores", "RYZEN THREADRIPPER", "PRO 5995WX"),
            ("AMD Ryzen 7 8845HS w/ Radeon 780M Graphics", "RYZEN 7", "8845HS"),
            ("Intel(R) Xeon(R) CPU E5-2680 v4 @ 2.40GHz", "XEON", "E5-2680 v4"),
            ("AMD EPYC 7763 64-Core Processor", "EPYC", "7763"),
            ("QEMU Virtual CPU version 2.5+", "QEMU Virtual version 2.5+", ""),
            ("", "", ""),
        ] {
            assert_eq!(procesador(de), (a.to_string(), b.to_string()), "{de}");
        }
        assert_eq!(limpio("13th Gen Intel(R) Core(TM) i9-13900K"), "13th Gen Intel Core i9-13900K");
    }

    #[test]
    fn la_marca_y_la_capacidad_de_cada_disco() {
        for (de, a) in [("Samsung SSD 990 EVO 1TB", "Samsung 990 EVO"), ("KINGSTON SNV2S1000G", "Kingston"), ("Lexar SSD NM790 M.2 1TB", "Lexar NM790"), ("ST2000DM008-2FR102", ""), ("Seagate ST2000DM008", "Seagate"), ("NVMe KINGSTON SFYR-1T", "Kingston"), ("WDC WD10EZEX-00BN5A0", "WDC"), ("SanDisk Cruzer 3.2 USB Device", "SanDisk Cruzer"), ("", "")] {
            assert_eq!(marca(de), a, "{de}");
        }
        for (n, a) in [(2_000_398_934_016, "2 TB"), (8_001_563_222_016, "8 TB"), (500_107_862_016, "500 GB"), (1_920_383_410_176, "1,9 TB"), (8_053_063_680, "8 GB"), (999_653_638_144, "1 TB"), (256_060_514_304, "256 GB"), (0, "")] {
            assert_eq!(capacidad(n), a);
        }
    }

    #[test]
    fn la_frase_termina_en_una_pausa() {
        let s = "The file has no digital signature (publisher not verified) - normal for home-made and portable programs";
        let en = |n: usize| hasta_una_pausa(s, |t| t.len() <= n);
        assert_eq!((en(200), en(80), en(50)), (s, "The file has no digital signature (publisher not verified)", "The file has no digital signature"));
        assert_eq!(en(20), s, "no cabe ni la primera parte: se corta con puntos");
        let ruta = "Runs from C:\\Program Files (x86)\\Algo, sin firma";
        assert_eq!(hasta_una_pausa(ruta, |t| t.len() <= 30), ruta);
        assert_eq!(hasta_una_pausa("Файл не имеет цифровой подписи (издатель не подтверждён)", |t| t.chars().count() < 40), "Файл не имеет цифровой подписи");
        assert_eq!(hasta_una_pausa("", |_| true), "");
    }

    #[test]
    fn miles_solo_en_enteros_largos() {
        // en las pruebas el idioma es ruso, de coma decimal: el separador es un espacio fino que no parte el renglón
        for (de, a) in [("254129", "254\u{202f}129"), ("10459", "10\u{202f}459"), ("1234567", "1\u{202f}234\u{202f}567"), ("3752", "3752"), ("549", "549"), ("0:07:04:23", "0:07:04:23"), ("41,2/70,8", "41,2/70,8"), ("12345,6", "12345,6"), ("12345.6", "12345.6"), ("+12345", "+12345"), ("—", "—"), ("", "")] {
            assert_eq!(miles(de), a, "{de}");
        }
        assert_eq!(group_thousands(254_129), "254,129", "el de punto decimal");
    }

    #[test]
    fn graficas_enlaces_y_partes() {
        assert_eq!((grafica("AMD Radeon RX 7800 XT"), grafica_corta("AMD Radeon RX 7800 XT")), ("RADEON RX 7800 XT".into(), "RX 7800 XT".into()));
        assert_eq!((grafica("NVIDIA GeForce RTX 4070"), grafica_corta("Intel(R) UHD Graphics 770")), ("GEFORCE RTX 4070".into(), "UHD Graphics 770".into()));
        assert_eq!(grafica_corta("AMD Radeon(TM) Graphics"), "AMD Radeon Graphics");
        assert_eq!((enlace(2.5e9), enlace(1e9), enlace(1e8), enlace(0.0)), ("2,5 Гбит/с".into(), "1 Гбит/с".into(), "100 Мбит/с".into(), String::new()));
        assert_eq!(letras(" D:  E: "), "D: E:");
        assert_eq!((partes("63%"), partes("21,3 ГБ (1,2 ГБ)"), partes("0:02:52:10"), partes("41,2/70,8 ГБ"), partes("—")), (("63", "%"), ("21,3", "ГБ (1,2 ГБ)"), ("0:02:52:10", ""), ("41,2/70,8", "ГБ"), ("—", "")));
    }
}
