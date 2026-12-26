//! The memory: one module per installed module, with eight chips that fill up with what is in use.
use super::*;

/// Dónde va cada módulo: (x, y, escala). Hasta cuatro van escalonados; más, en dos columnas.
fn lugares(n: usize) -> Vec<(f32, f32, f32)> {
    let n = n.max(1);
    if n <= 4 {
        let y0 = 133.0 - (58.0 * (n as f32 - 1.0) + 72.0) / 2.0;
        return (0..n).map(|s| (40.0 + 6.0 * (n as f32 - 1.0) - 12.0 * s as f32, y0 + 58.0 * s as f32, 1.0)).collect();
    }
    let filas = n.div_ceil(2);
    let paso = (238.0 / filas as f32).min(50.0);
    let y0 = 133.0 - (paso * (filas as f32 - 1.0) + 40.0) / 2.0;
    (0..n).map(|i| (16.0 + (i % 2) as f32 * 176.0, y0 + (i / 2) as f32 * paso, 0.56)).collect()
}

fn en_su_lugar(d: &mut Dibujante, (x, y, k): (f32, f32, f32), f: impl FnOnce(&mut Dibujante)) {
    d.en(Matriz::mueve(x, y).con(Matriz::escala(k)), f);
}

pub fn fijo(d: &mut Dibujante, p: &Paleta, n: usize) {
    let v = lugares(n);
    let abajo = v.iter().map(|m| m.1 + 72.0 * m.2).fold(0.0, f32::max);
    d.elipse(180.0, abajo, 160.0, 7.0, &liso(p.piso));
    for m in v {
        en_su_lugar(d, m, |d| {
            d.en(Matriz::mueve(-3.0, 6.0), |d| d.camino("M4 5h292a4 4 0 0 1 4 4v18a5 5 0 0 0 0 10v33a2 2 0 0 1-2 2H2a2 2 0 0 1-2-2V37a5 5 0 0 0 0-10V9a4 4 0 0 1 4-4z", &Tinta::Lisa(Rgb(0, 0, 0), 0.22)));
            d.camino("M4 0h292a4 4 0 0 1 4 4v18a5 5 0 0 0 0 10v33a2 2 0 0 1-2 2H2a2 2 0 0 1-2-2V32a5 5 0 0 0 0-10V4a4 4 0 0 1 4-4z", &Tinta::baja(&[(0.0, p.base), (1.0, p.som)]));
            d.trazo("M6 1h288", 1.5, true, &blanco(0.38));
            for k in 0..8 {
                d.rect(13.0 + k as f32 * 36.0, 13.0, 28.0, 33.0, 3.0, &liso(hex(0x0b0d12)));
            }
            for k in (0..44).filter(|k| *k != 23) {
                d.rect(10.0 + k as f32 * 6.5, 58.0, 4.3, 9.0, 0.8, &oro());
            }
            d.rect(157.0, 56.0, 7.0, 12.0, 2.0, &liso(p.campo));
        });
    }
}

pub fn luces(d: &mut Dibujante, p: &Paleta, modulos: &[f32], en_uso: f32) {
    let lleno = Tinta::baja(&[(0.0, p.claro), (1.0, p.vivo)]);
    let mut queda = en_uso;
    for (m, gb) in lugares(modulos.len()).into_iter().zip(modulos) {
        en_su_lugar(d, m, |d| {
            for k in 0..8 {
                let (x, chip) = (13.0 + k as f32 * 36.0, (gb / 8.0).max(0.01));
                let v = (queda / chip).clamp(0.0, 1.0);
                queda -= chip;
                d.rect(x, 13.0 + 33.0 * (1.0 - v), 28.0, 33.0 * v, 3.0, &lleno);
                d.rect(x + 1.5, 14.2, 25.0, 1.3, 0.6, &blanco(if v > 0.5 { 0.55 } else { 0.16 }));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_modulos_no_tapan_los_chips_de_otro() {
        assert_eq!(lugares(4), [(58.0, 10.0, 1.0), (46.0, 68.0, 1.0), (34.0, 126.0, 1.0), (22.0, 184.0, 1.0)], "escalonados");
        for n in 1..=16 {
            let v = lugares(n);
            assert_eq!(v.len(), n);
            for (i, a) in v.iter().enumerate() {
                assert!(a.0 >= 12.0 && a.0 + 300.0 * a.2 <= 366.0 && a.1 >= 5.0 && a.1 + 72.0 * a.2 <= 262.0, "{n}: {a:?}");
                for b in &v[i + 1..] {
                    assert!(a.1 + 46.0 * a.2 <= b.1 || a.0 + 300.0 * a.2 <= b.0 || b.1 + 46.0 * b.2 <= a.1, "{n}: {b:?} tapa a {a:?}");
                }
            }
        }
    }
}
