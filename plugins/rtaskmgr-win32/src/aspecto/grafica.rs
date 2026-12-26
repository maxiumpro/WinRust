//! The graphs, smoothed: the area under the curve, its line and its peak. Points go from oldest to newest, against the right edge.
use super::{camino::Pt, trazo::{Lienzo, cruce}};
use crate::{data::CAP, ui::{R, Rgb}};
use std::collections::VecDeque;

pub struct Curva(Vec<Pt>);

impl Curva {
    pub fn nueva(r: R, datos: &VecDeque<f32>, ymax: f32) -> Curva {
        let (n, paso, alto) = (datos.len(), r.w().max(0) as f32 / (CAP - 1) as f32, r.h().max(0) as f32);
        Curva(datos.iter().enumerate().map(|(i, v)| (r.r as f32 - (n - 1 - i) as f32 * paso, r.b as f32 - (v / ymax.max(1e-6)).clamp(0.0, 1.0) * alto)).collect())
    }

    /// Lo que queda debajo, hasta `abajo`. `color`: el de cada fila, que ya trae mezclado su fondo.
    pub fn area(&self, l: &mut Lienzo, abajo: i32, color: impl Fn(i32) -> Rgb) {
        let arriba = self.0.iter().map(|p| p.1).fold(f32::MAX, f32::min).floor().max(-1e6) as i32 - 1;
        for y in arriba.max(l.corte.t)..abajo.min(l.corte.b) {
            let (yc, c) = (y as f32 + 0.5, color(y));
            for s in self.0.windows(2) {
                let (a, b) = (s[0], s[1]);
                let columna = |x: f32| (x - 0.5).ceil() as i32;
                let (x0, x1) = (columna(a.0).max(l.corte.l), columna(b.0).min(l.corte.r));
                if x0 >= x1 {
                    continue;
                }
                let m = (b.1 - a.1) / (b.0 - a.0).max(1e-6);
                let n = (1.0 + m * m).sqrt();
                let cubre = |x: i32| 0.5 + (yc - a.1 - m * (x as f32 + 0.5 - a.0)) / n;
                let (p, q) = (cubre(x0), cubre(x1 - 1));
                if p.min(q) >= 1.0 {
                    l.rect(R::new(x0, y, x1, y + 1), c);
                } else if p.max(q) > 0.0 {
                    for x in x0..x1 {
                        l.punto(x, y, c, cubre(x).clamp(0.0, 1.0));
                    }
                }
            }
        }
    }

    /// La línea, con sus uniones redondas. `corte`: el largo de cada raya, si va punteada.
    pub fn linea(&self, l: &mut Lienzo, grosor: f32, c: Rgb, opacidad: f32, corte: Option<f32>) {
        let v = &self.0;
        if v.len() < 2 {
            return;
        }
        let h = grosor / 2.0 + 0.5;
        let mut largos = Vec::with_capacity(v.len());
        let mut suma = 0.0f32;
        for s in v.windows(2) {
            largos.push(suma);
            suma += (s[1].0 - s[0].0).hypot(s[1].1 - s[0].1);
        }
        let mut de = 0;
        for x in ((v[0].0 - h).floor() as i32).max(l.corte.l)..((v[v.len() - 1].0 + h).ceil() as i32).min(l.corte.r) {
            let xc = x as f32 + 0.5;
            while de + 2 < v.len() && v[de + 1].0 < xc - h {
                de += 1;
            }
            let cerca = || v.windows(2).enumerate().skip(de).take_while(move |(_, s)| s[0].0 <= xc + h);
            // hasta dónde sube y baja la línea en esta columna
            let (mut y0, mut y1) = (f32::MAX, f32::MIN);
            for (_, s) in cerca() {
                let m = (s[1].1 - s[0].1) / (s[1].0 - s[0].0).max(1e-6);
                for q in [xc - h, xc + h] {
                    let y = s[0].1 + m * (q.clamp(s[0].0, s[1].0) - s[0].0);
                    (y0, y1) = (y0.min(y), y1.max(y));
                }
            }
            for y in ((y0 - h).floor() as i32).max(l.corte.t)..((y1 + h).ceil() as i32).min(l.corte.b) {
                let yc = y as f32 + 0.5;
                let (mut d2, mut s_) = (f32::MAX, 0.0);
                for (i, s) in cerca() {
                    let (dx, dy) = (s[1].0 - s[0].0, s[1].1 - s[0].1);
                    let (qx, qy) = (xc - s[0].0, yc - s[0].1);
                    let t = ((qx * dx + qy * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
                    let e = (qx - t * dx).powi(2) + (qy - t * dy).powi(2);
                    if e < d2 {
                        (d2, s_) = (e, largos[i] + t * dx.hypot(dy));
                    }
                }
                let mut k = (h - d2.sqrt()).clamp(0.0, 1.0);
                if let Some(raya) = corte {
                    let f = s_ % (2.0 * raya);
                    k *= if f <= raya { 0.5 + f.min(raya - f) } else { 0.5 - (f - raya).min(2.0 * raya - f) }.clamp(0.0, 1.0);
                }
                if k > 0.0 {
                    l.punto(x, y, c, k * opacidad);
                }
            }
        }
    }

    pub fn punto(&self, i: usize) -> Option<Pt> {
        self.0.get(i).copied()
    }
}

/// El punto más alto, si de veras sobresale: 12 % de la escala y la mitad más que el promedio, y ningún otro momento se le acerca.
pub fn pico(datos: &VecDeque<f32>, ymax: f32) -> Option<usize> {
    if datos.len() < 10 || ymax <= 0.0 {
        return None;
    }
    let promedio = datos.iter().sum::<f32>() / datos.len() as f32;
    let (i, v) = datos.iter().copied().enumerate().max_by(|a, b| a.1.total_cmp(&b.1))?;
    let otros = datos.iter().enumerate().filter(|(j, _)| j.abs_diff(i) > 4).map(|(_, v)| *v).fold(0.0, f32::max);
    ((v - promedio) / ymax >= 0.12 && v >= 1.5 * promedio && (v - otros) / ymax >= 0.06).then_some(i)
}

/// Las rayas de la cuadrícula: la de abajo más marcada. Devuelve las filas de las otras.
pub fn reja(r: R, grosor: i32) -> Vec<R> {
    (0..5).map(|i| r.t + r.h() * i / 4).map(|y| R::new(r.l, y, r.r, y + grosor)).collect()
}

/// `r` dentro de `otro`.
pub fn dentro(r: R, otro: R) -> Option<R> {
    let c = cruce(r, otro);
    (c.w() > 0 && c.h() > 0).then_some(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pinta(w: i32, h: i32, f: impl FnOnce(&mut Lienzo)) -> Vec<u32> {
        let mut v = vec![0u32; (w * h) as usize];
        f(&mut unsafe { Lienzo::nuevo(v.as_mut_ptr(), R::new(0, 0, w, h)) });
        v
    }

    #[test]
    fn el_area_mide_lo_que_dicen_los_datos() {
        let r = R::new(0, 0, 118, 100);
        let datos: VecDeque<f32> = vec![25.0; CAP].into();
        let v = pinta(118, 100, |l| Curva::nueva(r, &datos, 100.0).area(l, 100, |_| Rgb(255, 255, 255)));
        let lleno = v.iter().filter(|p| **p & 255 == 255).count();
        assert!(lleno.abs_diff(118 * 25) <= 118, "{lleno}");
        let rampa: VecDeque<f32> = (0..CAP).map(|i| i as f32 * 100.0 / 59.0).collect();
        let v = pinta(118, 100, |l| Curva::nueva(r, &rampa, 100.0).area(l, 100, |_| Rgb(255, 255, 255)));
        let suma = v.iter().map(|p| (p & 255) as usize).sum::<usize>() / 255;
        assert!(suma.abs_diff(118 * 50) < 80, "la mitad: {suma}");
    }

    #[test]
    fn la_linea_es_continua_y_la_punteada_no() {
        let datos: VecDeque<f32> = (0..CAP).map(|i| if i == 30 { 100.0 } else { 0.0 }).collect();
        let r = R::new(4, 4, 122, 96);
        let c = Curva::nueva(r, &datos, 100.0);
        let v = pinta(126, 100, |l| c.linea(l, 2.0, Rgb(255, 255, 255), 1.0, None));
        for y in 6..94 {
            assert!((0..126).any(|x| v[y * 126 + x] & 255 > 100), "se corta en la fila {y}");
        }
        for x in 5..120 {
            assert!((0..100).any(|y| v[y * 126 + x] & 255 > 100), "se corta en la columna {x}");
        }
        let plana: VecDeque<f32> = vec![50.0; CAP].into();
        let v = pinta(126, 100, |l| Curva::nueva(r, &plana, 100.0).linea(l, 2.0, Rgb(255, 255, 255), 1.0, Some(4.0)));
        let vacias = (6..120).filter(|x| (0..100).all(|y| v[y * 126 + x] & 255 < 40)).count();
        assert!((35..75).contains(&vacias), "{vacias}");
    }

    #[test]
    fn el_pico_se_marca_solo_si_sobresale() {
        let con = |v: Vec<f32>| pico(&v.into(), 100.0);
        let mut v = vec![15.0; 60];
        v[40] = 61.0;
        assert_eq!(con(v), Some(40));
        let mut v = vec![10.0; 60];
        (v[12], v[40]) = (30.0, 31.0);
        assert_eq!(con(v), None, "dos iguales: ninguno sobresale");
        assert_eq!(con(vec![85.0; 60]), None, "la memoria, siempre llena");
        assert_eq!(con((0..60).map(|i| 20.0 + (i % 7) as f32).collect()), None, "puro ruido");
        assert_eq!(con(vec![0.0; 60]), None);
        assert_eq!(con(vec![0.0, 90.0]), None, "todavía no hay con qué comparar");
        assert_eq!(pico(&VecDeque::new(), 0.0), None);
    }
}
