//! The disks: an SSD, an open hard disk or a USB stick, with its letter, brand and capacity.
use super::*;

const COBRE: u32 = 0xc9b48a;

fn inclinado(d: &mut Dibujante, f: impl FnOnce(&mut Dibujante)) {
    d.en(Matriz::mueve(34.0, 104.0).con(Matriz::gira(-9.0, 0.0, 0.0)), f);
}

pub fn ssd(d: &mut Dibujante, p: &Paleta, letras: &str, marca: &str, capacidad: &str) {
    d.elipse(196.0, 226.0, 160.0, 8.0, &liso(p.piso));
    inclinado(d, |d| {
        d.camino("M0 7h322a5 5 0 0 1 5 5v98a5 5 0 0 1-5 5H0a3 3 0 0 1-3-3V10a3 3 0 0 1 3-3z", &liso(p.honda));
        for k in (0..14).filter(|k| *k != 3) {
            d.rect(-11.0, 7.0 + k as f32 * 6.7, 17.0, 4.5, 1.0, &oro());
        }
        d.camino("M0 0h322a5 5 0 0 1 5 5v35a14 14 0 0 0 0 28v35a5 5 0 0 1-5 5H0a3 3 0 0 1-3-3V3a3 3 0 0 1 3-3z", &Tinta::baja(&[(0.0, p.som), (1.0, p.honda)]));
        d.trazo("M2 1h318", 1.5, true, &blanco(0.3));
        d.trazo("M327 40a14 14 0 0 0 0 28", 4.0, false, &oro());
        d.rect(16.0, 26.0, 56.0, 56.0, 4.0, &metal(0.6));
        d.rect(21.0, 31.0, 46.0, 46.0, 3.0, &blanco(0.28));
        for k in 0..4 {
            d.rect(18.0 + k as f32 * 14.0, 10.0, 8.0, 9.0, 1.2, &liso(hex(COBRE)));
            d.rect(18.0 + k as f32 * 14.0, 90.0, 8.0, 9.0, 1.2, &liso(hex(COBRE)));
        }
        d.rect(84.0, 10.0, 214.0, 88.0, 5.0, &Tinta::eje(&[(0.0, p.luz), (0.55, p.base), (1.0, p.som)], [0.0, 0.0, 0.35, 1.0]));
        d.trazo("M89 11h204", 1.5, true, &blanco(0.6));
        d.texto(284.0, 38.0, marca, 14.0, 600, 0.0, true, &blanco(1.0));
        d.texto(284.0, 84.0, capacidad, 14.0, 400, 0.0, true, &blanco(0.92));
        // la letra grande; o varias, más chicas, que caben a todo lo ancho entre la marca y la capacidad
        let libre = 176.0 - d.ancho(marca, 14.0, 600, 0.0).max(d.ancho(capacidad, 14.0, 400, 0.0));
        let px = if letras.len() <= 2 && d.ancho(letras, 54.0, 600, 0.0) <= libre { 54.0 } else { d.que_quepa(letras, 40.0, 600, 184.0) };
        d.texto(100.0, 72.0, letras, px, 600, if px > 36.0 { -1.0 } else { 0.0 }, false, &blanco(1.0));
        d.circulo(308.0, 20.0, 2.8, &liso(hex(0x4a505a)));
    });
}

/// La luz de actividad del SSD.
pub fn luz(d: &mut Dibujante, p: &Paleta, actividad: f32) {
    inclinado(d, |d| {
        d.circulo(308.0, 20.0, 3.0 + actividad / 34.0, &Tinta::Lisa(p.vivo, 0.25 + actividad / 200.0));
        d.circulo(308.0, 20.0, 2.8, &liso(if actividad > 1.0 { p.claro } else { hex(0x4a505a) }));
    });
}

pub fn hdd(d: &mut Dibujante, p: &Paleta, letras: &str, marca: &str, capacidad: &str) {
    d.elipse(206.0, 254.0, 116.0, 7.0, &liso(p.piso));
    d.rect(106.0, 8.0, 200.0, 244.0, 12.0, &liso(hex(0x6e7682)));
    d.rect(106.0, 4.0, 200.0, 244.0, 12.0, &metal(0.7));
    d.trazo("M116 5h180", 1.6, true, &blanco(1.0));
    d.rect(114.0, 12.0, 184.0, 228.0, 8.0, &Tinta::baja(&[(0.0, p.som), (1.0, p.honda)]));
    d.circulo(206.0, 102.0, 83.0, &liso(hex(0x2b3038)));
    d.circulo(206.0, 100.0, 82.0, &Tinta::eje(&[(0.0, hex(0xeef0f3)), (0.3, hex(0xa4abb5)), (0.5, hex(0xf8f9fa)), (0.72, hex(0x959da8)), (1.0, hex(0xd6dade))], [0.0, 0.0, 1.0, 1.0]));
    for r in [74.0, 62.0, 50.0, 38.0] {
        d.aro(206.0, 100.0, r, 1.0, &blanco(0.22));
    }
    d.camino("M206 100 262 40a82 82 0 0 1 22 32z", &blanco(0.34));
    d.camino("M206 100 150 160a82 82 0 0 1-22-32z", &blanco(0.26));
    d.circulo(206.0, 100.0, 25.0, &liso(hex(0x7d8591)));
    d.circulo(206.0, 99.0, 24.0, &metal(0.7));
    for k in 0..3 {
        let (s, c) = (k as f32 * 2.094).sin_cos();
        d.circulo(206.0 + 15.0 * c, 99.0 + 15.0 * s, 2.8, &liso(hex(0x5c646f)));
    }
    // el brazo, siempre en el mismo lugar
    d.en(Matriz::gira(-4.0, 268.0, 212.0), |d| {
        d.camino("M262 206 224 118l7-3 45 84z", &Tinta::baja(&[(0.0, hex(0xe8ebee)), (1.0, hex(0x8b939e))]));
        d.trazo("M262 206 224 118l7-3 45 84z", 0.8, false, &liso(hex(0x6b737e)));
        d.en(Matriz::gira(-24.0, 225.0, 115.0), |d| d.rect(219.0, 110.0, 13.0, 10.0, 2.0, &liso(hex(0x3a4049))));
    });
    d.circulo(268.0, 212.0, 19.0, &liso(hex(0x59616c)));
    d.circulo(268.0, 211.0, 18.0, &metal(0.7));
    d.circulo(268.0, 211.0, 6.0, &liso(hex(0x59616c)));
    let abajo = [letras, capacidad].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("  ");
    let px = d.que_quepa(&abajo, 20.0, 600, 116.0);
    d.texto(126.0, 226.0, &abajo, px, 600, 0.0, false, &blanco(1.0));
    let px = d.que_quepa(marca, 13.0, 400, 90.0);
    d.texto(126.0, 204.0, marca, px, 400, 0.0, false, &blanco(0.92));
}

pub fn usb(d: &mut Dibujante, p: &Paleta, letras: &str, capacidad: &str) {
    d.elipse(206.0, 246.0, 92.0, 7.0, &liso(p.piso));
    d.camino("M126 24h104l52 48v158a10 10 0 0 1-10 10H136a10 10 0 0 1-10-10z", &liso(p.honda));
    d.camino("M136 16h94l52 48v158a10 10 0 0 1-10 10H136a10 10 0 0 1-10-10V26a10 10 0 0 1 10-10z", &Tinta::eje(&[(0.0, p.luz), (0.5, p.base), (1.0, p.som)], [0.0, 0.0, 0.3, 1.0]));
    d.trazo("M136 17h93l50 46", 1.6, false, &blanco(0.6));
    for k in 0..5 {
        d.rect(140.0 + k as f32 * 18.0, 28.0, 11.0, 34.0, 2.0, &oro());
    }
    let px = d.que_quepa(letras, 54.0, 600, 124.0);
    d.texto(142.0, 160.0, letras, px, 600, 0.0, false, &blanco(1.0));
    d.texto(144.0, 210.0, capacidad, 18.0, 400, 0.0, false, &blanco(0.92));
}
