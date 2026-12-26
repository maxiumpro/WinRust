//! The icons: SVG paths that are drawn once per size.
use super::{camino::{camino, silueta, trazo}, trazo::Mascara};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Icono {
    Pulso,
    Lupa,
    Nueva,
    Tema,
    Mas,
    Abajo,
    Flecha,
    FlechaAbierta,
    Eficiencia,
    Nucleos,
    Carpeta,
    Minimizar,
    Maximizar,
    Restaurar,
    Cerrar,
    Renglones,
    Copiar,
}

struct Dibujo {
    /// Lado de la caja del dibujo original.
    caja: f32,
    grosor: f32,
    trazo: &'static str,
    relleno: &'static str,
}

const fn d(caja: f32, grosor: f32, trazo: &'static str, relleno: &'static str) -> Dibujo {
    Dibujo { caja, grosor, trazo, relleno }
}

fn dibujo(i: Icono) -> Dibujo {
    use Icono::*;
    match i {
        Pulso => d(24.0, 1.9, "M5.5 13h3l2-5.5 3.2 9 1.9-3.5h3", ""),
        Lupa => d(16.0, 1.5, "M2.5 7a4.5 4.5 0 0 1 9 0a4.5 4.5 0 0 1-9 0zM10.5 10.5 14 14", ""),
        Nueva => d(16.0, 1.5, "M8 3v10M3 8h10", ""),
        Tema => d(16.0, 1.5, "M8 2.5a5.5 5.5 0 0 1 0 11a5.5 5.5 0 0 1 0-11z", "M8 2.5a5.5 5.5 0 0 1 0 11z"),
        Mas => d(16.0, 0.0, "", "M2.3 8a1.2 1.2 0 0 1 2.4 0a1.2 1.2 0 0 1-2.4 0zM6.8 8a1.2 1.2 0 0 1 2.4 0a1.2 1.2 0 0 1-2.4 0zM11.3 8a1.2 1.2 0 0 1 2.4 0a1.2 1.2 0 0 1-2.4 0z"),
        Abajo => d(12.0, 1.5, "m2.5 4.5 3.5 3.5 3.5-3.5", ""),
        Flecha => d(12.0, 1.6, "m4 2.5 3.5 3.5L4 9.5", ""),
        FlechaAbierta => d(12.0, 1.6, "m2.5 4 3.5 3.5L9.5 4", ""),
        Eficiencia => d(16.0, 1.5, "M13.5 2.5C6 2.5 3 6 3 9.5c0 1.4.6 2.5 1.5 3 4.5 1.5 9-2 9-10zM3 14c1-3 3-5 6-6.5", ""),
        Nucleos => d(16.0, 1.5, "M5.5 4h5a1.5 1.5 0 0 1 1.5 1.5v5a1.5 1.5 0 0 1-1.5 1.5h-5a1.5 1.5 0 0 1-1.5-1.5v-5a1.5 1.5 0 0 1 1.5-1.5zM6.5 1.5V4M9.5 1.5V4M6.5 12v2.5M9.5 12v2.5M1.5 6.5H4M1.5 9.5H4M12 6.5h2.5M12 9.5h2.5", ""),
        Carpeta => d(16.0, 1.5, "M2 4.5a1 1 0 0 1 1-1h3.2l1.5 1.7H13a1 1 0 0 1 1 1V12a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1z", ""),
        Minimizar => d(11.0, 1.1, "M.5 5.5h10", ""),
        Maximizar => d(11.0, 1.1, "M1.5 1.5h9v9h-9z", ""),
        Restaurar => d(11.0, 1.1, "M1.5 3.5h7v7h-7zM3.5 3.5v-2h7v7h-2", ""),
        Cerrar => d(11.0, 1.1, "m1 1 9 9M10 1l-9 9", ""),
        Copiar => d(16.0, 1.5, "M7 5.5h5a1.5 1.5 0 0 1 1.5 1.5v5a1.5 1.5 0 0 1-1.5 1.5h-5a1.5 1.5 0 0 1-1.5-1.5v-5a1.5 1.5 0 0 1 1.5-1.5zM10.5 5.5v-2a1 1 0 0 0-1-1h-6a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2", ""),
        Renglones => d(20.0, 1.5, "M5 7.5h10M5 10.5h6", ""),
    }
}

#[derive(Default)]
pub struct Iconos(HashMap<(Icono, i32), Mascara>);

impl Iconos {
    /// El icono en una caja de `lado` pixeles.
    pub fn trae(&mut self, i: Icono, lado: i32) -> &Mascara {
        self.0.entry((i, lado)).or_insert_with(|| {
            let (d, mut m) = (dibujo(i), Mascara::vacia(lado, lado));
            let k = lado as f32 / d.caja;
            if !d.relleno.is_empty() {
                silueta(&mut m, &camino(d.relleno, k));
            }
            trazo(&mut m, &camino(d.trazo, k), (d.grosor * k).max(1.0));
            m
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todos_se_dibujan_dentro_de_su_caja() {
        use Icono::*;
        let mut v = Iconos::default();
        for i in [Pulso, Lupa, Nueva, Tema, Mas, Abajo, Flecha, FlechaAbierta, Eficiencia, Nucleos, Carpeta, Minimizar, Maximizar, Restaurar, Cerrar, Renglones, Copiar] {
            let d = dibujo(i);
            for p in camino(d.trazo, 1.0).iter().chain(&camino(d.relleno, 1.0)).flatten() {
                assert!((0.0..=d.caja).contains(&p.0) && (0.0..=d.caja).contains(&p.1), "{i:?} {p:?}");
            }
            for lado in [11, 17, 21, 26] {
                let m = v.trae(i, lado);
                assert!(m.a.iter().any(|a| *a > 120), "{i:?} a {lado}");
            }
        }
    }
}
