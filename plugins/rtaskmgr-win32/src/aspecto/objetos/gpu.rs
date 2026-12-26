//! The graphics card: three still fans, its name and a bar that shows its use.
use super::*;

const VENTILADORES: [f32; 3] = [78.0, 196.0, 314.0];

pub fn fijo(d: &mut Dibujante, p: &Paleta, nombre: &str) {
    d.elipse(200.0, 222.0, 172.0, 8.0, &liso(p.piso));
    d.rect(92.0, 176.0, 146.0, 14.0, 0.0, &liso(p.honda));
    for k in (0..24).filter(|k| *k != 4) {
        d.rect(98.0 + k as f32 * 5.6, 186.0, 3.8, 15.0, 0.8, &oro());
    }
    d.camino("M4 34h12v170l-7 10H4z", &metal(0.6));
    d.camino("M16 40h4v138h-4z", &liso(hex(0x59616c)));
    d.camino("M28 48h330a14 14 0 0 1 14 14v106a14 14 0 0 1-14 14H28a8 8 0 0 1-8-8V56a8 8 0 0 1 8-8z", &liso(hex(0x07080b)));
    d.camino("M28 42h330a14 14 0 0 1 14 14v106a14 14 0 0 1-14 14H28a8 8 0 0 1-8-8V50a8 8 0 0 1 8-8z", &Tinta::baja(&[(0.0, hex(0x4a505b)), (0.12, hex(0x2d323b)), (1.0, hex(0x14171c))]));
    d.trazo("M30 43h326", 1.5, true, &blanco(0.4));
    d.rect(28.0, 30.0, 336.0, 13.0, 3.0, &liso(hex(0x1b1f26)));
    d.rect(32.0, 34.0, 328.0, 4.0, 2.0, &liso(hex(0x0a0c10)));
    let aspa = Tinta::eje(&[(0.0, hex(0x59616e)), (1.0, hex(0x22262e))], [0.0, 0.0, 1.0, 1.0]);
    for x in VENTILADORES {
        d.en(Matriz::mueve(x, 109.0), |d| {
            d.circulo(0.0, 0.0, 51.0, &liso(hex(0x0a0c10)));
            for k in 0..9 {
                d.en(Matriz::gira(k as f32 * 40.0 + 8.0, 0.0, 0.0), |d| d.camino("M0-12C10-20 20-30 17-43C8-44-4-40-8-26z", &aspa));
            }
            d.circulo(0.0, 0.0, 15.0, &liso(hex(0x15181e)));
            d.circulo(0.0, -1.0, 14.0, &metal(0.6));
            d.circulo(0.0, -1.0, 5.0, &liso(p.base));
        });
    }
    d.camino("M128 46l18 0-14 26zM246 46h18l-14 26zM146 172h-18l14-26zM264 172h-18l14-26z", &liso(p.base));
    let px = d.que_quepa(nombre, 15.0, 600, 326.0);
    d.texto(38.0, 21.0, nombre, px, 600, 0.0, false, &liso(p.tinta));
}

pub fn luces(d: &mut Dibujante, p: &Paleta, uso: f32) {
    let barra = Tinta::eje(&[(0.0, p.som), (0.5, p.claro), (1.0, p.vivo)], [0.0, 0.0, 1.0, 0.0]);
    d.rect(32.0, 34.0, (328.0 * uso / 100.0).clamp(4.0, 328.0), 4.0, 2.0, &barra);
    for x in VENTILADORES {
        d.aro(x, 109.0, 49.0, 2.5, &Tinta::Lisa(p.vivo, (0.18 + uso / 125.0).min(1.0)));
    }
}
