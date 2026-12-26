//! Vector drawing on a transparent image, with smooth edges. It covers the part of SVG the objects need: flat and gradient fills and strokes,
//! rounded rectangles, circles, text and transforms.
use super::{camino::{Pt, camino, cruza, suma_tramo}, cobertura::tabla, letra::{Familia, Motor, Tipo}, trazo::Imagen};
use crate::ui::Rgb;
pub use super::tinta::{Matriz, Tinta};

/// De qué color va cada pixel: la opacidad y el tono de una forma, ya en coordenadas de la imagen.
struct Pintura {
    /// 256 tonos entre la primera parada y la última.
    tonos: Vec<(Rgb, f32)>,
    /// La posición en el degradado es a·x + b·y + c.
    a: f32,
    b: f32,
    c: f32,
}

pub struct Dibujante<'a> {
    pub im: &'a mut Imagen,
    m: Matriz,
    pub motor: &'a mut Motor,
}

impl<'a> Dibujante<'a> {
    pub fn nuevo(im: &'a mut Imagen, m: Matriz, motor: &'a mut Motor) -> Dibujante<'a> {
        Dibujante { im, m, motor }
    }

    /// Lo que dibuje `f` va dentro de esa transformación.
    pub fn en(&mut self, m: Matriz, f: impl FnOnce(&mut Dibujante)) {
        let antes = self.m;
        self.m = antes.con(m);
        f(self);
        self.m = antes;
    }

    fn pintura(&self, forma: &[Vec<Pt>], t: &Tinta) -> Pintura {
        let (paradas, eje) = match t {
            Tinta::Lisa(c, q) => return Pintura { tonos: vec![(*c, *q)], a: 0.0, b: 0.0, c: 0.0 },
            Tinta::Degradado(p, e) => (p, *e),
        };
        let v = || forma.iter().flatten();
        let caja = |f: fn(&Pt) -> f32| (v().map(f).fold(f32::MAX, f32::min), v().map(f).fold(f32::MIN, f32::max));
        let ((x0, x1), (y0, y1)) = (caja(|p| p.0), caja(|p| p.1));
        let (dx, dy) = (eje[2] - eje[0], eje[3] - eje[1]);
        let inv = self.m.inversa();
        let t = |x: f32, y: f32| {
            let p = inv.punto((x, y));
            let u = ((p.0 - x0) / (x1 - x0).max(1e-6), (p.1 - y0) / (y1 - y0).max(1e-6));
            ((u.0 - eje[0]) * dx + (u.1 - eje[1]) * dy) / (dx * dx + dy * dy)
        };
        let tono = |t: f32| {
            let i = paradas.iter().position(|p| p.0 >= t).unwrap_or(paradas.len() - 1);
            let (a, b) = (&paradas[i.saturating_sub(1)], &paradas[i]);
            let k = if b.0 > a.0 { ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) } else { 1.0 };
            (a.1.lerp(b.1, k), a.2 + (b.2 - a.2) * k)
        };
        let c = t(0.0, 0.0);
        Pintura { tonos: (0..256).map(|i| tono(i as f32 / 255.0)).collect(), a: t(1.0, 0.0) - c, b: t(0.0, 1.0) - c, c }
    }

    /// Cubre una fila desde `x0` con esa cobertura.
    fn cubre(&mut self, x0: usize, y: usize, cob: &[f32], p: &Pintura) {
        let base = p.b * (y as f32 + 0.5) + p.c;
        let de = y * self.im.w as usize + x0;
        for (i, (d, &k)) in self.im.px[de..].iter_mut().zip(cob).enumerate() {
            if k <= 0.002 {
                continue;
            }
            let t = if p.tonos.len() > 1 { ((p.a * ((x0 + i) as f32 + 0.5) + base).clamp(0.0, 1.0) * 255.0 + 0.5) as usize } else { 0 };
            let (c, q) = p.tonos[t];
            *d = sobre(*d, c, k.min(1.0) * q);
        }
    }

    /// La caja de los puntos, con `margen`, dentro de la imagen: (x0, y0, x1, y1).
    fn caja(&self, v: &[Vec<Pt>], margen: f32) -> Option<(usize, usize, usize, usize)> {
        let f = |g: fn(&Pt) -> f32, tope: i32| {
            let (a, b) = v.iter().flatten().map(g).fold((f32::MAX, f32::MIN), |s, q| (s.0.min(q), s.1.max(q)));
            ((a - margen).floor().clamp(0.0, tope as f32) as usize, (b + margen).ceil().clamp(0.0, tope as f32) as usize)
        };
        let ((x0, x1), (y0, y1)) = (f(|p| p.0, self.im.w), f(|p| p.1, self.im.h));
        (x1 > x0 && y1 > y0).then_some((x0, y0, x1, y1))
    }

    fn en_la_imagen(&self, forma: &[Vec<Pt>], dx: f32) -> Vec<Vec<Pt>> {
        forma.iter().map(|l| l.iter().map(|p| self.m.punto(*p)).map(|p| (p.0 - dx, p.1)).collect()).collect()
    }

    pub fn relleno(&mut self, forma: &[Vec<Pt>], t: &Tinta) {
        self.rellena(forma, t, None);
    }

    /// `cuerpo`: la cobertura corregida para texto.
    fn rellena(&mut self, forma: &[Vec<Pt>], t: &Tinta, cuerpo: Option<&[u8; 256]>) {
        const N: usize = 16;
        let Some((x0, y0, x1, y1)) = self.caja(&self.en_la_imagen(forma, 0.0), 0.0) else { return };
        let (v, p) = (self.en_la_imagen(forma, x0 as f32), self.pintura(forma, t));
        let mut suma = vec![0f32; x1 - x0];
        for y in y0..y1 {
            suma.fill(0.0);
            for j in 0..N {
                cruza(&v, y as f32 + (j as f32 + 0.5) / N as f32, |a, b| suma_tramo(&mut suma, a, b));
            }
            suma.iter_mut().for_each(|s| *s /= N as f32);
            if let Some(c) = cuerpo {
                suma.iter_mut().for_each(|s| *s = f32::from(c[(s.min(1.0) * 255.0 + 0.5) as usize]) / 255.0);
            }
            self.cubre(x0, y, &suma, &p);
        }
    }

    /// Un trazo de ese grosor. `redondo`: con las puntas redondas; si no, cortadas a ras.
    pub fn linea(&mut self, forma: &[Vec<Pt>], grosor: f32, redondo: bool, t: &Tinta) {
        let k = (self.m.0[0].powi(2) + self.m.0[1].powi(2)).sqrt();
        let medio = grosor * k / 2.0 + 0.5;
        let Some((x0, y0, x1, y1)) = self.caja(&self.en_la_imagen(forma, 0.0), medio) else { return };
        let (v, p) = (self.en_la_imagen(forma, x0 as f32), self.pintura(forma, t));
        let w = x1 - x0;
        let mut m = vec![0f32; w * (y1 - y0)];
        for l in &v {
            let cerrada = l.len() > 2 && l.first() == l.last();
            for (n, s) in l.windows(2).enumerate() {
                let (a, b) = (s[0], s[1]);
                let d = (b.0 - a.0, b.1 - a.1);
                let largo = d.0.hypot(d.1).max(1e-6);
                let u = (d.0 / largo, d.1 / largo);
                let ras = (!redondo && !cerrada && n == 0, !redondo && !cerrada && n + 2 == l.len());
                let r = |p: f32, q: f32, tope: usize| ((p.min(q) - medio).floor().max(0.0) as usize, ((p.max(q) + medio).ceil().max(0.0) as usize).min(tope));
                let ((xa, xb), (ya, yb)) = (r(a.0, b.0, w), r(a.1 - y0 as f32, b.1 - y0 as f32, y1 - y0));
                for y in ya..yb {
                    for x in xa..xb {
                        let q = (x as f32 + 0.5 - a.0, (y + y0) as f32 + 0.5 - a.1);
                        let (lo, al) = (q.0 * u.0 + q.1 * u.1, (q.0 * u.1 - q.1 * u.0).abs());
                        let fuera = if lo < 0.0 { -lo } else { (lo - largo).max(0.0) };
                        let corte = (lo < 0.0 && ras.0) || (lo > largo && ras.1);
                        let c = if corte { (medio - al).clamp(0.0, 1.0) * (0.5 - fuera).clamp(0.0, 1.0) } else { (medio - al.hypot(fuera)).clamp(0.0, 1.0) };
                        let e = &mut m[y * w + x];
                        *e = e.max(c);
                    }
                }
            }
        }
        for (y, f) in m.chunks_exact(w).enumerate() {
            self.cubre(x0, y + y0, f, &p);
        }
    }

    pub fn camino(&mut self, d: &str, t: &Tinta) {
        self.relleno(&camino(d, 1.0), t);
    }

    pub fn trazo(&mut self, d: &str, grosor: f32, redondo: bool, t: &Tinta) {
        self.linea(&camino(d, 1.0), grosor, redondo, t);
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, t: &Tinta) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let ([a, b, c, d, ..], forma) = (self.m.0, [rectangulo(x, y, w, h, r)]);
        if b == 0.0 && c == 0.0 && a == d && a > 0.0 {
            self.sin_girar(&forma, r.min(w / 2.0).min(h / 2.0).max(0.0) * a, t);
        } else {
            self.relleno(&forma, t);
        }
    }

    /// Un rectángulo sin girar, con esquinas de `r` pixeles. Las luces lo piden decenas de veces por lectura: el largo de cada renglón sale de
    /// una cuenta y no de cruzar el contorno, y entre las esquinas todos los renglones son iguales.
    fn sin_girar(&mut self, forma: &[Vec<Pt>], r: f32, t: &Tinta) {
        const N: usize = 16;
        let Some((px0, py0, px1, py1)) = self.caja(&self.en_la_imagen(forma, 0.0), 0.0) else { return };
        let p = self.pintura(forma, t);
        let v = || forma[0].iter().map(|q| self.m.punto(*q));
        let (x0, x1) = v().fold((f32::MAX, f32::MIN), |s, q| (s.0.min(q.0), s.1.max(q.0)));
        let (y0, y1) = v().fold((f32::MAX, f32::MIN), |s, q| (s.0.min(q.1), s.1.max(q.1)));
        let mut suma = vec![0f32; px1 - px0];
        let mut de_en_medio = false;
        for y in py0..py1 {
            let (arriba, abajo) = (y as f32, y as f32 + 1.0);
            let en_medio = arriba >= y0 + r && abajo <= y1 - r;
            if !(en_medio && de_en_medio) {
                suma.fill(0.0);
                for j in 0..N {
                    let yc = arriba + (j as f32 + 0.5) / N as f32;
                    if yc < y0 || yc > y1 {
                        continue;
                    }
                    let dy = (y0 + r - yc).max(yc - (y1 - r)).max(0.0);
                    let mete = r - (r * r - dy * dy).max(0.0).sqrt();
                    suma_tramo(&mut suma, x0 + mete - px0 as f32, x1 - mete - px0 as f32);
                }
                suma.iter_mut().for_each(|s| *s /= N as f32);
            }
            de_en_medio = en_medio;
            self.cubre(px0, y, &suma, &p);
        }
    }

    pub fn elipse(&mut self, x: f32, y: f32, rx: f32, ry: f32, t: &Tinta) {
        self.relleno(&[vuelta(x, y, rx, ry)], t);
    }

    pub fn circulo(&mut self, x: f32, y: f32, r: f32, t: &Tinta) {
        self.elipse(x, y, r, r, t);
    }

    pub fn aro(&mut self, x: f32, y: f32, r: f32, grosor: f32, t: &Tinta) {
        self.linea(&[vuelta(x, y, r, r)], grosor, true, t);
    }

    pub fn ancho(&mut self, s: &str, px: f32, peso: u16, aire: f32) -> f32 {
        self.motor.contorno(Tipo { familia: Familia::Titulo, px, peso, aire }, s).1
    }

    /// Texto con la línea base en `y`; empieza en `x`, o ahí termina.
    pub fn texto(&mut self, x: f32, y: f32, s: &str, px: f32, peso: u16, aire: f32, termina: bool, t: &Tinta) {
        let (v, w) = self.motor.contorno(Tipo { familia: Familia::Titulo, px, peso, aire }, s);
        let dx = if termina { x - w } else { x };
        let v: Vec<Vec<Pt>> = v.into_iter().map(|l| l.into_iter().map(|p| (p.0 + dx, p.1 + y)).collect()).collect();
        // la misma corrección que lleva el resto de la letra
        let cuerpo = if let Tinta::Lisa(c, _) = t { Some(tabla(*c)) } else { None };
        self.rellena(&v, t, cuerpo.as_deref());
    }

    /// El tamaño, de `px` para abajo, con el que ese texto cabe en `max`.
    pub fn que_quepa(&mut self, s: &str, px: f32, peso: u16, max: f32) -> f32 {
        let w = self.ancho(s, px, peso, 0.0);
        if w <= max { px } else { px * (max / w).max(0.2) }
    }
}

fn vuelta(x: f32, y: f32, rx: f32, ry: f32) -> Vec<Pt> {
    (0..=96).map(|i| (i as f32 / 96.0 * std::f32::consts::TAU).sin_cos()).map(|(s, c)| (x + rx * c, y + ry * s)).collect()
}

fn rectangulo(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<Pt> {
    let r = r.min(w / 2.0).min(h / 2.0);
    if r <= 0.0 {
        return vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)];
    }
    let esquinas = [(x + w - r, y + r, -1.0f32), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, 1.0), (x + r, y + r, 2.0)];
    esquinas.into_iter().flat_map(|(cx, cy, k)| (0..=8).map(move |i| (k + i as f32 / 8.0) * std::f32::consts::FRAC_PI_2).map(move |a| (cx + r * a.cos(), cy + r * a.sin()))).collect()
}

/// Un color con opacidad sobre un pixel ya multiplicado por la suya.
#[inline(always)]
fn sobre(d: u32, c: Rgb, q: f32) -> u32 {
    let a = (q * 255.0 + 0.5) as u32;
    let n = 255 - a;
    let f = |s: u32, d: u32| (s * a + d * n + 127) / 255;
    f(255, d >> 24) << 24 | f(u32::from(c.0), d >> 16 & 255) << 16 | f(u32::from(c.1), d >> 8 & 255) << 8 | f(u32::from(c.2), d & 255)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn en_blanco(w: i32, h: i32) -> Imagen {
        Imagen { w, h, px: vec![0; (w * h) as usize].into() }
    }

    fn pinta(w: i32, h: i32, f: impl FnOnce(&mut Dibujante)) -> Imagen {
        let (mut im, mut motor) = (en_blanco(w, h), Motor::nuevo().expect("DirectWrite"));
        f(&mut Dibujante::nuevo(&mut im, Matriz::escala(1.0), &mut motor));
        im
    }

    #[test]
    fn el_degradado_va_de_una_parada_a_la_otra_en_su_caja() {
        let im = pinta(10, 40, |d| d.rect(2.0, 10.0, 6.0, 20.0, 0.0, &Tinta::baja(&[(0.0, Rgb(0, 0, 0)), (1.0, Rgb(200, 100, 0))])));
        let p = |x: usize, y: usize| im.px[y * 10 + x];
        assert_eq!((p(5, 9), p(5, 30), p(1, 15), p(8, 15)), (0, 0, 0, 0), "nada fuera de la forma");
        let rojo = |y| p(5, y) >> 16 & 255;
        assert!(rojo(10) < 10 && (95..=105).contains(&rojo(20)) && rojo(29) > 190);
        assert!((10..30).all(|y| p(5, y) >> 24 == 255));
    }

    /// La fórmula directa da lo mismo que cruzar el contorno, en cualquier lugar, escala y radio. El contorno hace cada esquina con 8 rectas, y
    /// por eso en una grande la orilla difiere un poco.
    #[test]
    fn un_rectangulo_sin_girar_sale_igual_por_los_dos_caminos() {
        let t = Tinta::baja(&[(0.0, Rgb(255, 0, 0)), (1.0, Rgb(0, 0, 255))]);
        for k in [0.57f32, 0.868, 1.0, 1.3] {
            for (x, y, w, h, r) in [(4.0, 4.0, 25.0, 23.0, 2.5), (5.3, 7.7, 14.5, 11.2, 2.0), (3.0, 3.0, 30.0, 1.2, 0.6), (2.5, 2.5, 20.0, 20.0, 10.0), (6.0, 6.0, 12.0, 30.0, 0.0), (-5.0, -5.0, 20.0, 20.0, 4.0)] {
                let pinta = |directo: bool| {
                    let (mut im, mut motor) = (en_blanco(60, 60), Motor::nuevo().expect("DirectWrite"));
                    let mut d = Dibujante::nuevo(&mut im, Matriz::escala(k), &mut motor);
                    if directo { d.rect(x, y, w, h, r, &t) } else { d.relleno(&[rectangulo(x, y, w, h, r)], &t) }
                    im
                };
                let (a, b) = (pinta(true), pinta(false));
                assert!(b.px.iter().any(|p| *p != 0));
                for (i, (a, b)) in a.px.iter().zip(b.px.iter()).enumerate() {
                    let lejos = (0..4).map(|c| (a >> (c * 8) & 255).abs_diff(b >> (c * 8) & 255)).max().unwrap();
                    assert!(lejos <= 20, "{x},{y} {w}x{h} r{r} a {k}: pixel {},{} difiere {lejos}", i % 60, i / 60);
                }
            }
        }
    }

    #[test]
    fn girar_noventa_grados_cambia_ancho_por_alto() {
        let im = pinta(40, 40, |d| d.en(Matriz::gira(90.0, 20.0, 20.0), |d| d.rect(10.0, 18.0, 20.0, 4.0, 0.0, &Tinta::Lisa(Rgb(255, 255, 255), 1.0))));
        let lleno = |x: usize, y: usize| im.px[y * 40 + x] >> 24 > 250;
        assert!(lleno(20, 11) && lleno(20, 28) && !lleno(11, 20) && !lleno(28, 20));
    }

    #[test]
    fn un_trazo_cortado_no_pasa_de_su_final_y_uno_redondo_si() {
        let suma = |redondo| pinta(30, 20, |d| d.trazo("M10 10h10", 6.0, redondo, &Tinta::Lisa(Rgb(255, 255, 255), 1.0))).px.iter().map(|p| p >> 24).sum::<u32>() / 255;
        assert_eq!(suma(false), 60);
        assert!((86..=91).contains(&suma(true)), "{}", suma(true));
    }

    #[test]
    fn el_texto_se_dibuja_y_se_achica_para_caber() {
        let im = pinta(120, 40, |d| {
            assert_eq!(d.que_quepa("C:", 30.0, 600, 100.0), 30.0);
            let px = d.que_quepa("D: E: F: G: H:", 30.0, 600, 100.0);
            assert!(px < 30.0 && d.ancho("D: E: F: G: H:", px, 600, 0.0) <= 101.0);
            d.texto(110.0, 30.0, "C:", 30.0, 600, 0.0, true, &Tinta::Lisa(Rgb(255, 255, 255), 1.0));
        });
        let col = |x: usize| (0..40).any(|y| im.px[y * 120 + x] >> 24 > 128);
        assert!((80..108).any(col) && !(0..70).any(col) && !(111..120).any(col));
    }
}
