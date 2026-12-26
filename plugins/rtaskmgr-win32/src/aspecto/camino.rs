//! Paths: from SVG notation to points, and from points to the coverage of a stroke or a filled outline.
use super::trazo::Mascara;

pub type Pt = (f32, f32);

/// Un camino de SVG (M L H V C A Z, absolutos y relativos) hecho puntos, multiplicado por `k`.
pub fn camino(d: &str, k: f32) -> Vec<Vec<Pt>> {
    let mut v: Vec<Vec<Pt>> = vec![];
    let (mut p, mut ini, mut op, b) = ((0.0f32, 0.0f32), (0.0, 0.0), b'M', d.as_bytes());
    let mut i = 0;
    let numero = |i: &mut usize, bandera: bool| -> f32 {
        while *i < b.len() && matches!(b[*i], b' ' | b',') {
            *i += 1;
        }
        let de = *i;
        let mut punto = false;
        while *i < b.len() && (*i == de || !bandera) {
            match b[*i] {
                b'-' if *i == de => {}
                b'.' if !punto => punto = true,
                b'0'..=b'9' => {}
                _ => break,
            }
            *i += 1;
        }
        d[de..*i].parse().unwrap_or(0.0)
    };
    while i < b.len() {
        match b[i] {
            b' ' | b',' => {
                i += 1;
                continue;
            }
            c if c.is_ascii_alphabetic() => {
                op = c;
                i += 1;
            }
            _ => {}
        }
        let rel = op.is_ascii_lowercase();
        let o = if rel { p } else { (0.0, 0.0) };
        let mut n = |f: bool| numero(&mut i, f);
        match op.to_ascii_uppercase() {
            b'M' => {
                p = (o.0 + n(false), o.1 + n(false));
                ini = p;
                v.push(vec![p]);
                op = if rel { b'l' } else { b'L' };
                continue;
            }
            b'L' => p = (o.0 + n(false), o.1 + n(false)),
            b'H' => p.0 = o.0 + n(false),
            b'V' => p.1 = o.1 + n(false),
            b'C' => {
                let q: [Pt; 3] = std::array::from_fn(|_| (o.0 + n(false), o.1 + n(false)));
                let l = v.last_mut().unwrap();
                curva(l, p, q);
                l.pop(); // el final lo pone el paso común
                p = q[2];
            }
            b'A' => {
                let (radio, _, _, largo, giro) = (n(false), n(false), n(false), n(true) != 0.0, n(true) != 0.0);
                let q = (o.0 + n(false), o.1 + n(false));
                arco(v.last_mut().unwrap(), p, q, radio, largo, giro);
                p = q;
            }
            _ => p = ini, // Z
        }
        v.last_mut().unwrap().push(p);
    }
    for q in v.iter_mut().flatten() {
        *q = (q.0 * k, q.1 * k);
    }
    v
}

/// Una curva de Bézier de `p` a `q[2]`, hecha puntos, con su final.
pub fn curva(v: &mut Vec<Pt>, p: Pt, q: [Pt; 3]) {
    for j in 1..=12 {
        let t = j as f32 / 12.0;
        let u = 1.0 - t;
        let f = |a: f32, b: f32, c: f32, d: f32| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
        v.push((f(p.0, q[0].0, q[1].0, q[2].0), f(p.1, q[0].1, q[1].1, q[2].1)));
    }
}

/// Arco de círculo de `p` a `q`, sin sus extremos.
fn arco(v: &mut Vec<Pt>, p: Pt, q: Pt, radio: f32, largo: bool, giro: bool) {
    let (dx, dy) = ((q.0 - p.0) / 2.0, (q.1 - p.1) / 2.0);
    let medio2 = dx * dx + dy * dy;
    let r = radio.max(medio2.sqrt());
    let h = ((r * r - medio2).max(0.0) / medio2.max(1e-9)).sqrt() * if largo == giro { -1.0 } else { 1.0 };
    let c = (p.0 + dx - h * dy, p.1 + dy + h * dx);
    let (a, mut b) = ((p.1 - c.1).atan2(p.0 - c.0), (q.1 - c.1).atan2(q.0 - c.0));
    let vuelta = std::f32::consts::TAU;
    if giro && b < a {
        b += vuelta;
    } else if !giro && b > a {
        b -= vuelta;
    }
    for j in 1..16 {
        let t = a + (b - a) * j as f32 / 16.0;
        v.push((c.0 + r * t.cos(), c.1 + r * t.sin()));
    }
}

/// Un trazo de ese grosor con puntas y uniones redondas, en una caja de `w` por `h`.
pub fn trazo(m: &mut Mascara, camino: &[Vec<Pt>], grosor: f32) {
    let medio = grosor / 2.0 + 0.5;
    for linea in camino {
        for s in linea.windows(2) {
            let (a, d) = (s[0], (s[1].0 - s[0].0, s[1].1 - s[0].1));
            let l2 = (d.0 * d.0 + d.1 * d.1).max(1e-9);
            let caja = |p: f32, q: f32, tope: i32| ((p.min(q) - medio).floor().max(0.0) as i32, ((p.max(q) + medio).ceil() as i32).min(tope));
            let ((x0, x1), (y0, y1)) = (caja(a.0, s[1].0, m.w), caja(a.1, s[1].1, m.h));
            for y in y0..y1 {
                for x in x0..x1 {
                    let q = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
                    let t = ((q.0 * d.0 + q.1 * d.1) / l2).clamp(0.0, 1.0);
                    let (ex, ey) = (q.0 - t * d.0, q.1 - t * d.1);
                    let k = ((medio - (ex * ex + ey * ey).sqrt()).clamp(0.0, 1.0) * 255.0).round() as u8;
                    let p = &mut m.a[(y * m.w + x) as usize];
                    *p = (*p).max(k);
                }
            }
        }
    }
}

/// Los tramos que quedan dentro del camino a la altura `y`, con la regla de SVG: cuenta para qué lado cruza cada orilla.
#[inline]
pub fn cruza(camino: &[Vec<Pt>], y: f32, mut tramo: impl FnMut(f32, f32)) {
    let mut x: Vec<(f32, i32)> = camino
        .iter()
        .flat_map(|l| l.iter().zip(l.iter().skip(1).chain(l.first())))
        .filter(|(a, b)| (a.1 <= y) != (b.1 <= y))
        .map(|(a, b)| (a.0 + (y - a.1) * (b.0 - a.0) / (b.1 - a.1), if b.1 > a.1 { 1 } else { -1 }))
        .collect();
    x.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut vueltas, mut de) = (0, 0.0);
    for (q, lado) in x {
        if vueltas == 0 {
            de = q;
        }
        vueltas += lado;
        if vueltas == 0 {
            tramo(de, q);
        }
    }
}

/// Agrega a cada pixel lo que el tramo le cubre a lo ancho.
#[inline]
pub fn suma_tramo(suma: &mut [f32], a: f32, b: f32) {
    for i in a.max(0.0) as usize..(b.ceil().max(0.0) as usize).min(suma.len()) {
        suma[i] += (b.min(i as f32 + 1.0) - a.max(i as f32)).max(0.0);
    }
}

/// La silueta rellena: 16 muestras por pixel a lo alto y el largo exacto a lo ancho.
pub fn silueta(m: &mut Mascara, camino: &[Vec<Pt>]) {
    const N: i32 = 16;
    let mut suma = vec![0f32; m.w as usize];
    for y in 0..m.h {
        suma.fill(0.0);
        for j in 0..N {
            let yy = y as f32 + (j as f32 + 0.5) / N as f32;
            cruza(camino, yy, |a, b| suma_tramo(&mut suma, a, b));
        }
        for (p, s) in m.a[(y * m.w) as usize..].iter_mut().zip(&suma) {
            *p = (*p).max((s / N as f32 * 255.0).round().min(255.0) as u8);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_camino_entiende_relativos_numeros_pegados_y_arcos() {
        let c = camino("M2 4.5a1 1 0 0 1 1-1h3.2l1.5 1.7", 1.0);
        let fin = *c[0].last().unwrap();
        assert!((fin.0 - 7.7).abs() < 1e-4 && (fin.1 - 5.2).abs() < 1e-4, "{fin:?}");
        assert!(c[0][..17].iter().all(|p| ((p.0 - 3.0).hypot(p.1 - 4.5) - 1.0).abs() < 1e-3), "el arco gira alrededor de (3, 4.5)");
        let c = camino("m1 1 9 9M10 1l-9 9", 2.0);
        assert_eq!(c, [vec![(2.0, 2.0), (20.0, 20.0)], vec![(20.0, 2.0), (2.0, 20.0)]]);
        assert_eq!(camino("M3 14c0 1.4.6 2.5 1.5 3z", 1.0)[0].len(), 14);
    }

    #[test]
    fn dos_formas_encimadas_no_hacen_hueco() {
        let mut v = vec![];
        cruza(&camino("M0 0h6v4H0zM3 0h6v4H3z", 1.0), 2.0, |a, b| v.push((a, b)));
        assert_eq!(v, [(0.0, 9.0)]);
        v.clear();
        cruza(&camino("M0 0h9v4H0zM6 0H3v4h3z", 1.0), 2.0, |a, b| v.push((a, b)));
        assert_eq!(v, [(0.0, 3.0), (6.0, 9.0)], "al revés sí es un hueco");
    }

    #[test]
    fn una_silueta_cuadrada_cubre_lo_justo() {
        let mut m = Mascara::vacia(4, 4);
        silueta(&mut m, &camino("M1 1h1.5v2H1z", 1.0));
        assert_eq!(&m.a[4..8], &[0, 255, 128, 0]);
        assert_eq!(&m.a[12..], &[0; 4]);
    }
}
