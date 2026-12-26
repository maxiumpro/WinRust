//! The colour recipe: every tone of the window comes from one resource and light or dark. Pure functions.
use crate::{draw::PerfKind, model::Metric, ui::{Rgb, Theme}};

/// El recurso que pinta la ventana.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tono {
    #[default]
    Cpu,
    Mem,
    Disk,
    Net,
    Gpu,
}

impl Tono {
    pub const TODOS: [Tono; 5] = [Tono::Cpu, Tono::Mem, Tono::Disk, Tono::Net, Tono::Gpu];

    /// (matiz en grados, cuánto color).
    fn receta(self) -> (f64, f64) {
        match self {
            Tono::Cpu => (214.0, 0.95),
            Tono::Mem => (266.0, 0.8),
            Tono::Disk => (160.0, 0.72),
            Tono::Net => (36.0, 0.95),
            Tono::Gpu => (352.0, 0.9),
        }
    }

    pub fn nombre(self) -> &'static str {
        ["cpu", "mem", "disk", "net", "gpu"][self as usize]
    }

    pub fn leer(s: &str) -> Option<Tono> {
        Tono::TODOS.into_iter().find(|t| t.nombre() == s.trim())
    }

    pub fn de_metrica(m: Metric) -> Tono {
        match m {
            Metric::Cpu => Tono::Cpu,
            Metric::Mem => Tono::Mem,
            Metric::Disk => Tono::Disk,
            Metric::Net => Tono::Net,
            Metric::Gpu => Tono::Gpu,
        }
    }

    pub fn de_equipo(k: PerfKind) -> Tono {
        match k {
            PerfKind::Cpu => Tono::Cpu,
            PerfKind::Mem => Tono::Mem,
            PerfKind::Disk(_) | PerfKind::Pool(_) | PerfKind::PoolMember(..) => Tono::Disk,
            PerfKind::Nic(_) => Tono::Net,
            _ => Tono::Gpu,
        }
    }
}

/// Los tonos de la ventana. `media*`: texto secundario sobre `campo`, sobre `campo2`, y sobre `sel`, `roce` o cualquiera.
#[derive(Clone, Copy, PartialEq, Debug)]
#[allow(dead_code)] // los de los dibujos llegan con la página Rendimiento
pub struct Paleta {
    pub campo: Rgb,
    pub campo2: Rgb,
    pub tinta: Rgb,
    pub media: Rgb,
    pub media2: Rgb,
    pub media3: Rgb,
    pub hoja: Rgb,
    pub pega: Rgb,
    pub pegat: Rgb,
    pub linea: Rgb,
    pub linea2: Rgb,
    pub roce: Rgb,
    pub roce2: Rgb,
    pub sel: Rgb,
    pub marca: Rgb,
    pub vivo: Rgb,
    pub claro: Rgb,
    pub luz: Rgb,
    pub base: Rgb,
    pub som: Rgb,
    pub honda: Rgb,
    pub piso: Rgb,
}

fn de_hsl(t: f64, s: f64, l: f64) -> Rgb {
    let (s, l) = (s.clamp(0.0, 1.0), l.clamp(0.0, 1.0));
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let t = t.rem_euclid(360.0) / 60.0;
    let x = c * (1.0 - (t % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = [(c, x, 0.0), (x, c, 0.0), (0.0, c, x), (0.0, x, c), (x, 0.0, c), (c, 0.0, x)][t as usize % 6];
    let v = |q: f64| ((q + m) * 255.0).round() as u8;
    Rgb(v(r), v(g), v(b))
}

fn luminancia(c: Rgb) -> f64 {
    let f = |v: u8| {
        let v = f64::from(v) / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * f(c.0) + 0.7152 * f(c.1) + 0.0722 * f(c.2)
}

pub fn contraste(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (luminancia(a), luminancia(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// El color pedido, aclarado u oscurecido hasta que se lea sobre todos los fondos.
fn legible(t: f64, s: f64, l: f64, fondos: &[Rgb]) -> Rgb {
    let paso = if luminancia(fondos[0]) > 0.18 { -0.005 } else { 0.005 };
    let mut c = de_hsl(t, s, l);
    for i in 1..=200 {
        if fondos.iter().all(|f| contraste(c, *f) >= 4.55) {
            break;
        }
        c = de_hsl(t, s, l + paso * f64::from(i));
    }
    c
}

pub fn mezcla(a: Rgb, b: Rgb, q: f64) -> Rgb {
    let v = |a: u8, b: u8| (f64::from(a) + (f64::from(b) - f64::from(a)) * q).round() as u8;
    Rgb(v(a.0, b.0), v(a.1, b.1), v(a.2, b.2))
}

pub fn paleta(tono: Tono, oscuro: bool) -> Paleta {
    let (t, k) = tono.receta();
    let si = |o: f64, c: f64| if oscuro { o } else { c };
    let (campo, campo2) = (de_hsl(t, si(0.55, 0.68) * k, si(0.125, 0.835)), de_hsl(t, si(0.5, 0.6) * k, si(0.175, 0.775)));
    let tinta = legible(t, si(1.0, 0.55) * k, si(0.95, 0.11), &[campo2, campo]);
    let hoja = de_hsl(t, si(0.42, 0.75) * k, si(0.2, 0.93));
    let sel = mezcla(campo, tinta, si(0.16, 0.15));
    let gris = si(0.38, 0.26) * k;
    Paleta {
        campo,
        campo2,
        tinta,
        media: legible(t, gris, si(0.71, 0.37), &[campo]),
        media2: legible(t, gris, si(0.74, 0.33), &[campo2]),
        media3: legible(t, gris, si(0.74, 0.33), &[sel, campo2]),
        hoja,
        pega: if oscuro { de_hsl(t, 0.7 * k, 0.92) } else { Rgb(255, 255, 255) },
        pegat: if oscuro { de_hsl(t, 0.6 * k, 0.12) } else { tinta },
        linea: mezcla(campo, tinta, si(0.15, 0.13)),
        linea2: mezcla(campo, tinta, 0.34),
        roce: mezcla(campo, tinta, si(0.06, 0.05)),
        roce2: mezcla(hoja, tinta, 0.08),
        sel,
        marca: de_hsl(t, si(0.75, 0.8) * k, si(0.36, 0.72)),
        vivo: de_hsl(t, 0.85 * k, si(0.6, 0.5)),
        claro: de_hsl(t, 0.95 * k, si(0.8, 0.76)),
        luz: de_hsl(t, 0.7 * k, 0.66),
        base: de_hsl(t, 0.72 * k, 0.47),
        som: de_hsl(t, 0.74 * k, 0.31),
        honda: de_hsl(t, 0.6 * k, 0.13),
        piso: if oscuro { mezcla(campo, Rgb(0, 0, 0), 0.4) } else { mezcla(campo, tinta, 0.13) },
    }
}

/// Las de los cinco recursos, para la lista de equipos. Se calculan una vez por tema.
pub fn paletas(oscuro: bool) -> [Paleta; 5] {
    thread_local!(static J: std::cell::Cell<Option<(bool, [Paleta; 5])>> = const { std::cell::Cell::new(None) });
    if let Some((_, v)) = J.get().filter(|j| j.0 == oscuro) {
        return v;
    }
    let v = Tono::TODOS.map(|t| paleta(t, oscuro));
    J.set(Some((oscuro, v)));
    v
}

/// La misma paleta con los nombres que ya usan las páginas de WinRust. Sin color de calor en las celdas.
pub fn tema(p: &Paleta, oscuro: bool) -> Theme {
    let fondos = [p.sel, p.campo2, p.campo, p.roce];
    let l = if oscuro { 0.7 } else { 0.32 };
    Theme {
        dark: oscuro,
        bg: p.campo,
        nav: p.campo,
        panel: p.campo2,
        text: p.tinta,
        dim: p.media3,
        border: p.linea,
        sel: p.sel,
        hover: p.roce,
        accent: p.tinta,
        heat0: p.campo,
        heat1: p.campo,
        warn: legible(38.0, 0.9, l, &fondos),
        bad: legible(2.0, 0.85, l, &fondos),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Las diez paletas del diseño: claro y oscuro por cpu, mem, disk, net y gpu, en el orden de los campos de `Paleta`.
    const DISENO: [[u32; 22]; 10] = [
        [0xbad1f0, 0xa5c1e6, 0x0d1a2b, 0x455972, 0x3c4e64, 0x37465b, 0xe0ebfa, 0xffffff, 0x0d1a2b, 0xa4b9d6, 0x7f93ad, 0xb1c8e6, 0xcfdae9, 0xa0b6d2, 0x81b0ee, 0x1972e6, 0x8bbaf9, 0x6fa1e2, 0x266dca, 0x174887, 0x0e1f34, 0xa4b9d6], // cpu claro
        [0xd2beec, 0xc2aae1, 0x1a1028, 0x5c4b72, 0x4d3f5f, 0x473a58, 0xece2f8, 0xffffff, 0x1a1028, 0xbaa7d3, 0x9383a9, 0xc9b5e2, 0xdbd1e7, 0xb6a4cf, 0xb28ae5, 0x7429d6, 0xbc93f0, 0xa278d9, 0x6f33bd, 0x49207e, 0x1f1131, 0xbaa7d3], // mem claro
        [0xc0eadc, 0xaddece, 0x112720, 0x496a5f, 0x426157, 0x3b564d, 0xe4f7f0, 0xffffff, 0x112720, 0xa9d1c4, 0x85a89c, 0xb7e0d3, 0xd3e6df, 0xa6cdc0, 0x8ee1c5, 0x31ce9a, 0x98ecd0, 0x7dd4b7, 0x3ab68d, 0x25795d, 0x132f26, 0xa9d1c4], // disk claro
        [0xf0daba, 0xe6cca5, 0x2b1f0d, 0x6f5e43, 0x66563d, 0x5b4c37, 0xfaf0e0, 0xffffff, 0x2b1f0d, 0xd6c2a4, 0xad9a7f, 0xe6d1b1, 0xe9dfcf, 0xd2bea0, 0xeec281, 0xe69419, 0xf9cd8b, 0xe2b46f, 0xca8826, 0x875a17, 0x34250e, 0xd6c2a4], // net claro
        [0xefbbc2, 0xe5a7af, 0x2a0e12, 0x73474d, 0x633e43, 0x58373b, 0xf9e1e4, 0xffffff, 0x2a0e12, 0xd5a5ab, 0xac8086, 0xe5b2b9, 0xe8d0d3, 0xd1a1a8, 0xeb8492, 0xe11e38, 0xf68d9b, 0xdf7280, 0xc62a3f, 0x841a28, 0x330f14, 0xd5a5ab], // gpu claro
        [0x0f1e31, 0x172a42, 0xe6f1fe, 0x9ab1d0, 0xa5bad5, 0xa5bad5, 0x1f3047, 0xdde9f8, 0x0d1c30, 0x2f3e50, 0x586677, 0x1c2b3d, 0x2f3f56, 0x314052, 0x1a539d, 0x478eeb, 0x9ec6fa, 0x6fa1e2, 0x266dca, 0x174887, 0x0e1f34, 0x09121d], // cpu oscuro
        [0x1e122e, 0x2a1b3e, 0xf1e8fc, 0xb29fcc, 0xbaa9d1, 0xbaa9d1, 0x312244, 0xe9dff6, 0x1d102d, 0x3e324d, 0x665b74, 0x2b1f3a, 0x403253, 0x40344f, 0x542593, 0x9054de, 0xc7a5f3, 0xa278d9, 0x6f33bd, 0x49207e, 0x1f1131, 0x120b1c], // mem oscuro
        [0x132c24, 0x1d3d32, 0xe9fbf5, 0xa1c9bc, 0xabcfc3, 0xabcfc3, 0x244238, 0xe0f5ee, 0x112c23, 0x334b43, 0x5c726b, 0x203831, 0x345147, 0x354d45, 0x2a8d6c, 0x5bd7ae, 0xa9efd8, 0x7dd4b7, 0x3ab68d, 0x25795d, 0x132f26, 0x0b1a16], // disk oscuro
        [0x31230f, 0x423117, 0xfef5e6, 0xd0ba9a, 0xd5c1a5, 0xd5c1a5, 0x47371f, 0xf8eddd, 0x30220d, 0x50432f, 0x776a58, 0x3d301c, 0x56462f, 0x524531, 0x9d691a, 0xeba947, 0xfad59e, 0xe2b46f, 0xca8826, 0x875a17, 0x34250e, 0x1d1509], // net oscuro
        [0x301014, 0x41191e, 0xfee7ea, 0xce9ca3, 0xd3a6ac, 0xd3a6ac, 0x462025, 0xf7dee1, 0x2f0e12, 0x4f3034, 0x76595d, 0x3c1d21, 0x553035, 0x513236, 0x9a1e2e, 0xe74b60, 0xf8a0ac, 0xdf7280, 0xc62a3f, 0x841a28, 0x330f14, 0x1d0a0c], // gpu oscuro
    ];

    fn lista(p: &Paleta) -> [Rgb; 22] {
        [p.campo, p.campo2, p.tinta, p.media, p.media2, p.media3, p.hoja, p.pega, p.pegat, p.linea, p.linea2, p.roce, p.roce2, p.sel, p.marca, p.vivo, p.claro, p.luz, p.base, p.som, p.honda, p.piso]
    }

    fn todas() -> impl Iterator<Item = (Tono, bool)> {
        [false, true].into_iter().flat_map(|o| Tono::TODOS.into_iter().map(move |t| (t, o)))
    }

    #[test]
    fn las_diez_paletas_son_las_del_diseno() {
        for ((t, o), bien) in todas().zip(DISENO) {
            for (i, (c, b)) in lista(&paleta(t, o)).into_iter().zip(bien).enumerate() {
                let b = Rgb((b >> 16) as u8, (b >> 8) as u8, b as u8);
                assert!(c.0.abs_diff(b.0) <= 1 && c.1.abs_diff(b.1) <= 1 && c.2.abs_diff(b.2) <= 1, "{t:?} oscuro={o} campo {i}: {c:?} y no {b:?}");
            }
        }
    }

    #[test]
    fn todo_texto_se_lee_sobre_su_fondo() {
        for (t, o) in todas() {
            let p = paleta(t, o);
            let th = tema(&p, o);
            let mut pares = vec![("boton", p.campo, p.tinta), ("boton, atajo", mezcla(p.tinta, p.campo, 0.75), p.tinta), ("pega", p.pegat, p.pega), ("media", p.media, p.campo), ("media2", p.media2, p.campo2), ("media2", p.media2, p.campo)];
            for f in [p.campo, p.campo2, p.sel, p.roce] {
                pares.extend([("tinta", p.tinta, f), ("media3", p.media3, f), ("aviso", th.warn, f), ("grave", th.bad, f), ("texto", th.text, f), ("apagado", th.dim, f)]);
            }
            pares.extend([("menu", p.tinta, p.hoja), ("menu", p.tinta, p.roce2)]);
            for (n, a, b) in pares {
                assert!(contraste(a, b) >= 4.5, "{t:?} oscuro={o} {n}: {:.2}", contraste(a, b));
            }
        }
    }

    #[test]
    fn el_tono_se_guarda_por_nombre() {
        for t in Tono::TODOS {
            assert_eq!(Tono::leer(t.nombre()), Some(t));
        }
        assert_eq!(Tono::leer("otro"), None);
    }
}
