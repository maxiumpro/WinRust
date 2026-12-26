//! Smooth shapes, written straight into the pixels of the frame: round corners, strokes and outlines. Without GDI, which leaves them jagged.
use crate::ui::{R, Rgb};

/// Cobertura de una forma, de 0 a 255 por pixel. `x`, `y`: dónde cae respecto al punto en que se pinta.
#[derive(Default)]
pub struct Mascara {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub a: Box<[u8]>,
}

impl Mascara {
    pub fn vacia(w: i32, h: i32) -> Mascara {
        Mascara { x: 0, y: 0, w, h, a: vec![0; (w * h).max(0) as usize].into() }
    }
}

/// Una imagen con transparencia, ya multiplicada por ella (BGRA).
pub struct Imagen {
    pub w: i32,
    pub h: i32,
    pub px: Box<[u32]>,
}

/// Los pixeles de la franja del cuadro que se está armando. Las medidas son las de la ventana; todo se recorta a `corte`.
pub struct Lienzo {
    px: *mut u32,
    /// Lo que cubre la franja, en la ventana.
    caja: R,
    pub corte: R,
}

// Lo que se llama por pixel o por renglón va marcado para integrarse: el programa se compila en varias unidades, y sin eso cada pixel cuesta una
// llamada.
#[inline(always)]
pub fn cruce(a: R, b: R) -> R {
    R { l: a.l.max(b.l), t: a.t.max(b.t), r: a.r.min(b.r), b: a.b.min(b.b) }
}

#[inline(always)]
fn bgr(c: Rgb) -> u32 {
    u32::from(c.0) << 16 | u32::from(c.1) << 8 | u32::from(c.2)
}

/// `a` de 0 a 256.
#[inline(always)]
fn encima(d: u32, s: u32, a: u32) -> u32 {
    let (rb, g) = (d & 0xFF00FF, d & 0x00FF00);
    let (srb, sg) = (s & 0xFF00FF, s & 0x00FF00);
    let n = 256 - a;
    ((rb * n + srb * a + 0x800080) >> 8 & 0xFF00FF) | ((g * n + sg * a + 0x8000) >> 8 & 0x00FF00)
}

impl Lienzo {
    /// # Safety
    /// `px` apunta a los pixeles de `caja` (que empieza en x = 0), vivos mientras exista el lienzo, y nadie más los toca entretanto.
    pub unsafe fn nuevo(px: *mut u32, caja: R) -> Lienzo {
        Lienzo { px, caja, corte: caja }
    }

    /// El tramo de la fila `y` entre `l` y `r`, recortado, y dónde empieza.
    #[inline(always)]
    fn fila(&mut self, y: i32, l: i32, r: i32) -> (i32, &mut [u32]) {
        let c = cruce(self.corte, self.caja);
        let (l, r) = (l.max(c.l), r.min(c.r));
        if y < c.t || y >= c.b || l >= r {
            return (l, &mut []);
        }
        // dentro de la imagen: `c` ya está recortado a ella
        (l, unsafe { std::slice::from_raw_parts_mut(self.px.add(((y - self.caja.t) * self.caja.r + l) as usize), (r - l) as usize) })
    }

    pub fn rect(&mut self, r: R, c: Rgb) {
        let (c, z) = (bgr(c), cruce(r, self.corte));
        for y in z.t..z.b {
            self.fila(y, z.l, z.r).1.fill(c);
        }
    }

    /// Rectángulo con cada esquina redondeada por su radio: arriba a la izquierda, arriba a la derecha, abajo a la derecha, abajo a la izquierda.
    pub fn esquinas(&mut self, r: R, radios: [f32; 4], c: Rgb) {
        if r.w() <= 0 || r.h() <= 0 {
            return;
        }
        let s = bgr(c);
        let tope = r.w().min(r.h()) as f32 / 2.0;
        let radios = radios.map(|q| q.clamp(0.0, tope));
        for y in r.t.max(self.corte.t)..r.b.min(self.corte.b) {
            let (arriba, abajo) = ((y - r.t) as f32 + 0.5, (r.b - y) as f32 - 0.5);
            // qué tan metida va la orilla en esta fila, por cada lado: 0 en el tramo recto
            let lado = |ra: f32, rb: f32| if arriba < ra { (ra, ra - arriba) } else if abajo < rb { (rb, rb - abajo) } else { (0.0, 0.0) };
            let (izq, der) = (lado(radios[0], radios[3]), lado(radios[1], radios[2]));
            let (ni, nd) = (izq.0.ceil() as i32, der.0.ceil() as i32);
            let curva = |(radio, dy): (f32, f32), i: i32| {
                let dx = radio - (i as f32 + 0.5);
                if dx <= 0.0 { radio + 0.5 - dy } else { radio + 0.5 - (dx * dx + dy * dy).sqrt() }.clamp(0.0, 1.0)
            };
            self.fila(y, r.l + ni, r.r - nd).1.fill(s);
            for i in 0..ni {
                self.pon(r.l + i, y, s, curva(izq, i));
            }
            for i in 0..nd {
                self.pon(r.r - 1 - i, y, s, curva(der, i));
            }
        }
    }

    pub fn redondo(&mut self, r: R, radio: f32, c: Rgb) {
        self.esquinas(r, [radio; 4], c);
    }

    /// Una sombra tenue de esa forma.
    pub fn sombra(&mut self, r: R, radio: f32, opacidad: f32) {
        for (r, q) in [(r.inset(-1), opacidad * 0.4), (r, opacidad * 0.6)] {
            for y in r.t.max(self.corte.t)..r.b.min(self.corte.b) {
                for x in r.l.max(self.corte.l)..r.r.min(self.corte.r) {
                    self.pon(x, y, 0, dentro_de_esquina(r, radio, x, y) * q);
                }
            }
        }
    }

    /// Lo de afuera de las cuatro esquinas de `r`, de ese color: redondea lo que ya está pintado.
    pub fn marco(&mut self, r: R, radio: f32, c: Rgb) {
        if r.w() <= 0 || r.h() <= 0 {
            return;
        }
        let radio = radio.clamp(0.0, r.w().min(r.h()) as f32 / 2.0);
        let n = radio.ceil() as i32;
        // con las esquinas pegadas, la fila y la columna de en medio son de una sola: pintarlas dos veces las oscurecería
        for y in (r.t..r.t + n).chain((r.b - n).max(r.t + n)..r.b) {
            for x in (r.l..r.l + n).chain((r.r - n).max(r.l + n)..r.r) {
                self.pon(x, y, bgr(c), 1.0 - dentro_de_esquina(r, radio, x, y));
            }
        }
    }

    #[inline(always)]
    pub fn punto(&mut self, x: i32, y: i32, c: Rgb, k: f32) {
        self.pon(x, y, bgr(c), k);
    }

    #[inline(always)]
    fn pon(&mut self, x: i32, y: i32, s: u32, k: f32) {
        if let Some(p) = self.fila(y, x, x + 1).1.first_mut() {
            *p = encima(*p, s, (k * 256.0) as u32);
        }
    }

    /// Tiñe la máscara. `tabla`: la cobertura corregida para texto.
    #[inline]
    pub fn tinte(&mut self, x: i32, y: i32, m: &Mascara, c: Rgb, tabla: Option<&[u8; 256]>) {
        let (s, x, y) = (bgr(c), x + m.x, y + m.y);
        for j in 0..m.h {
            let (l, fila) = self.fila(y + j, x, x + m.w);
            let de = (j * m.w + l - x).max(0) as usize;
            for (p, &a) in fila.iter_mut().zip(&m.a[de.min(m.a.len())..]) {
                if a != 0 {
                    let a = u32::from(tabla.map_or(a, |t| t[a as usize]));
                    *p = encima(*p, s, a + (a >> 7));
                }
            }
        }
    }

    pub fn imagen(&mut self, x: i32, y: i32, im: &Imagen) {
        for j in 0..im.h {
            let (l, fila) = self.fila(y + j, x, x + im.w);
            let de = (j * im.w + l - x).max(0) as usize;
            for (p, &s) in fila.iter_mut().zip(&im.px[de.min(im.px.len())..]) {
                let a = s >> 24;
                if a != 0 {
                    let a = 256 - (a + (a >> 7));
                    let (rb, g) = (*p & 0xFF00FF, *p & 0x00FF00);
                    *p = (((rb * a) >> 8 & 0xFF00FF) + (s & 0xFF00FF)) | (((g * a) >> 8 & 0x00FF00) + (s & 0x00FF00));
                }
            }
        }
    }
}

/// Cuánto del pixel (x, y) queda dentro de `r` con sus esquinas redondas.
#[inline(always)]
fn dentro_de_esquina(r: R, radio: f32, x: i32, y: i32) -> f32 {
    let lado = |p: i32, a: i32, b: i32| (radio - (p - a) as f32 - 0.5).max(radio - (b - p) as f32 + 0.5).max(0.0);
    (radio + 0.5 - lado(x, r.l, r.r).hypot(lado(y, r.t, r.b))).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lienzo(v: &mut [u32], w: i32) -> Lienzo {
        unsafe { Lienzo::nuevo(v.as_mut_ptr(), R::new(0, 0, w, v.len() as i32 / w)) }
    }

    #[test]
    fn nada_se_sale_del_corte_ni_de_la_imagen() {
        let mut v = vec![0u32; 20 * 20];
        let mut l = lienzo(&mut v, 20);
        l.corte = R::new(5, 5, 12, 12);
        l.redondo(R::new(-4, -4, 40, 40), 6.0, Rgb(255, 0, 0));
        l.rect(R::new(-100, 6, 400, 8), Rgb(0, 255, 0));
        let mut m = Mascara::vacia(30, 30);
        m.a.fill(255);
        l.corte = R::new(-9, 5, 90, 12);
        l.tinte(-3, -3, &m, Rgb(0, 0, 255), None);
        for (i, p) in v.iter().enumerate() {
            assert_eq!(*p != 0, (5..12).contains(&(i / 20)), "pixel {i}");
        }
    }

    #[test]
    fn un_rectangulo_vacio_o_al_reves_no_pinta_ni_se_cae() {
        let mut v = vec![0u32; 64];
        let mut l = lienzo(&mut v, 8);
        for r in [R::new(5, 1, 4, 6), R::new(2, 5, 7, 3), R::new(3, 3, 3, 3)] {
            l.redondo(r, 2.0, Rgb(255, 255, 255));
            l.rect(r, Rgb(255, 255, 255));
            l.sombra(r, 2.0, 0.0);
            l.marco(r, 2.0, Rgb(255, 255, 255));
        }
        assert!(v.iter().all(|p| *p == 0));
    }

    /// Un radio más grande que el rectángulo: nada fuera de él, y ningún pixel pintado dos veces.
    #[test]
    fn el_marco_no_se_sale_ni_repite_con_un_radio_enorme() {
        for (w, h) in [(5, 5), (1, 9), (8, 3), (2, 2)] {
            let r = R::new(4, 4, 4 + w, 4 + h);
            let mut v = vec![0u32; 20 * 20];
            lienzo(&mut v, 20).marco(r, 50.0, Rgb(255, 255, 255));
            let radio = w.min(h) as f32 / 2.0;
            for (i, p) in v.iter().enumerate() {
                let (x, y) = (i as i32 % 20, i as i32 / 20);
                let mut una = vec![0u32; 400];
                if r.contains(x, y) {
                    lienzo(&mut una, 20).pon(x, y, 0xFFFFFF, 1.0 - dentro_de_esquina(r, radio, x, y));
                }
                assert_eq!(*p, una[i], "{w}x{h} en {x},{y}");
            }
        }
    }

    #[test]
    fn armado_por_franjas_queda_igual_que_de_una_vez() {
        let pinta = |l: &mut Lienzo| {
            l.rect(R::new(0, 0, 30, 40), Rgb(10, 20, 30));
            l.redondo(R::new(3, 2, 28, 37), 9.0, Rgb(200, 100, 50));
        };
        let mut entero = vec![0u32; 30 * 40];
        pinta(&mut lienzo(&mut entero, 30));
        for (n, t) in (0..40).step_by(8).enumerate() {
            let mut franja = vec![0u32; 30 * 8];
            pinta(&mut unsafe { Lienzo::nuevo(franja.as_mut_ptr(), R::new(0, t, 30, t + 8)) });
            assert_eq!(franja, entero[n * 240..][..240], "franja {n}");
        }
    }

    #[test]
    fn las_esquinas_son_suaves_e_iguales_por_los_cuatro_lados() {
        let mut v = vec![0u32; 16 * 16];
        lienzo(&mut v, 16).redondo(R::new(1, 1, 15, 15), 5.0, Rgb(255, 255, 255));
        let p = |x: usize, y: usize| v[y * 16 + x] & 0xFF;
        for (x, y) in (0..16).flat_map(|y| (0..16).map(move |x| (x, y))) {
            assert_eq!(p(x, y), p(15 - x, y));
            assert_eq!(p(x, y), p(y, x));
        }
        assert_eq!((p(8, 8), p(1, 1), p(1, 8)), (255, 0, 255));
        assert!(v.iter().any(|q| (40..215).contains(&(q & 0xFF))), "la orilla de la curva lleva tonos intermedios");
    }
}
