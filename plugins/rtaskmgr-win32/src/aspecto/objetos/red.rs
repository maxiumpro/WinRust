//! The network: a cable that comes in from the top of the window and ends in its connector.
use super::*;

const CABLE: &str = "M180-150C180-70 204-44 219 8";
const HILOS: [u32; 8] = [0xf2c9a0, 0xe8792b, 0xbfe0c2, 0x2f6fd0, 0xc4d6f2, 0x3b9a4d, 0xd8c3b0, 0x7a4a2b];

pub fn fijo(d: &mut Dibujante, p: &Paleta) {
    for (c, grosor, q, x, y) in [(p.honda, 27.0, 0.35, 5.0, 3.0), (p.som, 26.0, 1.0, 0.0, 0.0), (p.base, 18.0, 1.0, -2.0, 0.0), (p.luz, 5.0, 0.85, -6.0, -1.0)] {
        d.en(Matriz::mueve(x, y), |d| d.trazo(CABLE, grosor, true, &Tinta::Lisa(c, q)));
    }
    d.en(Matriz::gira(-5.0, 220.0, 60.0), |d| {
        d.camino("M194 4h52l12 62H182z", &Tinta::eje(&[(0.0, p.som), (0.28, p.luz), (0.6, p.base), (1.0, p.honda)], [0.0, 0.0, 1.0, 0.0]));
        for y in [16.0f32, 27.0, 38.0, 49.0] {
            d.linea(&[vec![(193.0 - y * 0.16, y), (247.0 + y * 0.16, y)]], 3.0, false, &Tinta::Lisa(p.honda, 0.55));
        }
        d.rect(176.0, 64.0, 88.0, 128.0, 5.0, &Tinta::Lisa(p.honda, 0.34));
        for (k, c) in HILOS.into_iter().enumerate() {
            d.rect(184.0 + k as f32 * 9.3, 66.0, 7.0, 72.0, 2.0, &liso(hex(c)));
        }
        let vidrio = Tinta::Degradado(vec![(0.0, BLANCO, 0.82), (0.25, BLANCO, 0.3), (0.75, BLANCO, 0.2), (1.0, BLANCO, 0.6)], [0.0, 0.0, 1.0, 0.0]);
        d.rect(176.0, 62.0, 88.0, 128.0, 5.0, &vidrio);
        d.trazo("M181 62h78a5 5 0 0 1 5 5v118a5 5 0 0 1-5 5h-78a5 5 0 0 1-5-5V67a5 5 0 0 1 5-5z", 1.4, true, &blanco(0.75));
        for k in 0..8 {
            d.rect(184.5 + k as f32 * 9.3, 140.0, 6.0, 42.0, 1.2, &oro());
        }
        let seguro = "M204 62h32v62a6 6 0 0 1-6 6h-20a6 6 0 0 1-6-6z";
        d.camino(seguro, &blanco(0.34));
        d.trazo(seguro, 1.0, true, &blanco(0.7));
        d.trazo("M181 70v110", 2.5, true, &blanco(0.9));
    });
}
