//! The processor: its board, the lid with its name, and a window with its cores lit by their load.
use super::*;

/// Dónde va cada hilo en la ventana: (x, y, ancho, alto), en el orden de los núcleos y sus hilos. Dos renglones de núcleos de rendimiento y
/// a su derecha los de eficiencia de cuatro en cuatro; con más núcleos, más renglones y más angostos.
pub fn celdas(nucleos: &[(bool, usize)]) -> Vec<(f32, f32, f32, f32)> {
    const ANCHO: f32 = 192.0;
    let ne = nucleos.iter().filter(|n| n.0).count();
    let np = nucleos.len() - ne;
    let medida = |r: usize| {
        let (cp, ce) = (np.div_ceil(r), ne.div_ceil(4).div_ceil(r));
        let (p, e) = ((cp as f32 * 29.0 - 4.0).max(0.0), (ce as f32 * 36.0 - 5.0).max(0.0));
        (cp, ce, p + e + if p > 0.0 && e > 0.0 { 8.0 } else { 0.0 })
    };
    let r = (if np + ne.div_ceil(4) <= 2 { 1 } else { 2 }..).find(|r| medida(*r).2 <= ANCHO * 1.9).unwrap_or(2);
    let (cp, ce, total) = medida(r);
    let k = ANCHO / total.max(1.0);
    let k = if (0.94..1.1).contains(&k) { 1.0 } else { k.min(2.2) };
    let x0 = if k == 1.0 { 94.0 } else { 94.0 + (ANCHO - total * k) / 2.0 };
    let xe = x0 + if cp > 0 { (cp as f32 * 29.0 + 4.0) * k } else { 0.0 };
    let paso = 106.0 / r as f32;
    let alto = paso - 10.0 / r as f32;
    let sep = 4.0 / r as f32;
    let (mut ip, mut ie, mut v) = (0, 0, vec![]);
    for &(e, hilos) in nucleos {
        if e {
            let g = ie / 4;
            let (x, y) = (xe + ((g % ce) as f32 * 36.0 + (ie % 2) as f32 * 16.5) * k, 92.0 + (g / ce) as f32 * paso);
            let h = (alto - sep) / 2.0;
            let y = y + (ie / 2 % 2) as f32 * (h + sep);
            let n = hilos.max(1) as f32;
            v.extend((0..hilos).map(|t| (x, y + t as f32 * h / n, 14.5 * k, h / n - if hilos > 1 { 1.0 } else { 0.0 })));
            ie += 1;
        } else {
            let (x, y) = (x0 + (ip % cp) as f32 * 29.0 * k, 92.0 + (ip / cp) as f32 * paso);
            let n = hilos.max(1) as f32;
            let h = (alto - sep * (n - 1.0)) / n;
            v.extend((0..hilos).map(|t| (x, y + t as f32 * (h + sep), 25.0 * k, h)));
            ip += 1;
        }
    }
    v
}

/// Letras hundidas en el metal.
fn grabado(d: &mut Dibujante, x: f32, y: f32, s: &str, px: f32, termina: bool) {
    d.texto(x, y + 1.0, s, px, 600, 0.0, termina, &blanco(0.75));
    d.texto(x, y, s, px, 600, 0.0, termina, &liso(hex(0x5c646f)));
}

pub fn fijo(d: &mut Dibujante, p: &Paleta, (familia, modelo): &(String, String)) {
    let placa = Tinta::baja(&[(0.0, p.som), (1.0, p.honda)]);
    d.elipse(190.0, 248.0, 158.0, 8.0, &liso(p.piso));
    d.rect(36.0, 22.0, 308.0, 222.0, 9.0, &liso(p.honda));
    d.rect(36.0, 16.0, 308.0, 222.0, 9.0, &placa);
    d.trazo("M44 17h292", 1.5, true, &blanco(0.28));
    d.camino("M44 230v-16l16 16z", &oro());
    for (x, y) in [(52.0, 60.0), (52.0, 78.0), (52.0, 170.0), (52.0, 188.0), (328.0, 72.0), (328.0, 90.0), (328.0, 160.0), (328.0, 178.0)] {
        d.rect(x - 4.0, y, 8.0, 12.0, 1.5, &liso(hex(0xc9b48a)));
        d.rect(x - 4.0, y + 3.0, 8.0, 6.0, 0.0, &liso(hex(0x5a4a33)));
    }
    d.camino("M84 32h212a12 12 0 0 1 12 12v14h6a6 6 0 0 1 6 6v126a6 6 0 0 1-6 6h-6v14a12 12 0 0 1-12 12H84a12 12 0 0 1-12-12v-14h-6a6 6 0 0 1-6-6V64a6 6 0 0 1 6-6h6V44a12 12 0 0 1 12-12z", &metal(0.55));
    d.trazo("M84 33h212a11 11 0 0 1 11 11", 1.6, false, &blanco(0.9));
    d.trazo("M73 210a11 11 0 0 0 11 11h212a11 11 0 0 0 11-11", 1.4, false, &Tinta::Lisa(hex(0x59616c), 0.5));
    d.rect(80.0, 40.0, 220.0, 174.0, 8.0, &Tinta::eje(&[(0.0, BLANCO), (0.5, hex(0xe3e6ea)), (1.0, hex(0xc3c9d1))], [0.0, 0.0, 0.3, 1.0]));
    d.trazo("M88 40.7h204", 1.4, false, &blanco(1.0));
    d.trazo("M88 213.3h204", 1.2, false, &Tinta::Lisa(hex(0x8d95a0), 0.7));
    let junto = d.ancho(familia, 17.0, 600, 0.0) + d.ancho(modelo, 17.0, 600, 0.0);
    let px = 17.0 * (178.0 / junto.max(1.0)).min(1.0);
    grabado(d, 94.0, 68.0, familia, px, false);
    grabado(d, 286.0, 68.0, modelo, px, true);
    d.rect(86.0, 82.0, 208.0, 122.0, 6.0, &blanco(0.9));
    d.rect(86.0, 81.0, 208.0, 122.0, 6.0, &Tinta::baja(&[(0.0, hex(0x05070b)), (1.0, p.honda)]));
}

pub fn luces(d: &mut Dibujante, p: &Paleta, nucleos: &[(bool, Vec<f32>)]) {
    let formas: Vec<(bool, usize)> = nucleos.iter().map(|n| (n.0, n.1.len())).collect();
    let encendido = Tinta::baja(&[(0.0, p.claro), (1.0, p.vivo)]);
    for ((x, y, w, h), v) in celdas(&formas).into_iter().zip(nucleos.iter().flat_map(|n| &n.1)) {
        let o = (v / 100.0).clamp(0.0, 1.0);
        let r = 2.5f32.min(w / 4.0).min(h / 4.0);
        d.rect(x, y, w, h, r, &Tinta::Lisa(p.luz, 0.17));
        d.rect(x, y, w, h, r, &encendido.con(0.08 + 0.92 * o));
        if h > 6.0 {
            d.rect(x + 1.5, y + 1.2, w - 3.0, 1.2, 0.6, &blanco(0.12 + 0.5 * o));
        }
    }
    d.camino("M90 81h110L128 203H90a4 4 0 0 1-4-4V85a4 4 0 0 1 4-4z", &blanco(0.045)); // el reflejo del vidrio
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uno_de_ocho_mas_dieciseis_sale_con_sus_medidas() {
        let n: Vec<_> = (0..24).map(|i| (i >= 8, if i < 8 { 2 } else { 1 })).collect();
        let c = celdas(&n);
        assert_eq!(c.len(), 32);
        assert_eq!((c[0], c[1], c[2], c[8]), ((94.0, 92.0, 25.0, 23.0), (94.0, 117.0, 25.0, 23.0), (123.0, 92.0, 25.0, 23.0), (94.0, 145.0, 25.0, 23.0)));
        assert_eq!((c[16], c[17], c[18], c[20], c[24]), ((214.0, 92.0, 14.5, 23.0), (230.5, 92.0, 14.5, 23.0), (214.0, 117.0, 14.5, 23.0), (250.0, 92.0, 14.5, 23.0), (214.0, 145.0, 14.5, 23.0)));
    }

    /// De 1 a 128 núcleos, con y sin dos clases o dos hilos: todos adentro de la ventana y ninguno encimado.
    #[test]
    fn cualquier_procesador_cabe_sin_encimarse() {
        for (np, tp, ne) in [(1, 1, 0), (1, 2, 0), (2, 2, 0), (4, 1, 0), (4, 2, 0), (6, 2, 8), (6, 2, 4), (2, 2, 8), (8, 1, 0), (8, 2, 16), (4, 1, 6), (16, 2, 0), (24, 2, 0), (64, 2, 0), (128, 1, 0), (0, 1, 4)] {
            let n: Vec<_> = (0..np).map(|_| (false, tp)).chain((0..ne).map(|_| (true, 1))).collect();
            let c = celdas(&n);
            assert_eq!(c.len(), np * tp + ne);
            for (i, a) in c.iter().enumerate() {
                assert!(a.0 >= 87.0 && a.0 + a.2 <= 293.5 && a.1 >= 82.0 && a.1 + a.3 <= 202.0 && a.2 >= 4.0 && a.3 >= 2.0, "{np}+{ne}: {a:?}");
                for b in &c[..i] {
                    assert!(a.0 + a.2 <= b.0 + 0.01 || b.0 + b.2 <= a.0 + 0.01 || a.1 + a.3 <= b.1 + 0.01 || b.1 + b.3 <= a.1 + 0.01, "{np}+{ne}: {a:?} sobre {b:?}");
                }
            }
        }
    }
}
