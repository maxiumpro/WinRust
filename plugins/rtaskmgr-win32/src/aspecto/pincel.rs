//! What a frame is painted with: the image it is built in, the text, the icons and the colours. It also answers for `G` while WinRust's own pages
//! draw on that image, so that their text and corners come out just as clean.
use super::{colores::Paleta, iconos::{Icono, Iconos}, letra::{Cabe, Familia, Motor, Tipo}, objetos::Dibujo, programas::Programas, trazo::Lienzo};
use crate::ui::{Font, G, R, Rgb};
use std::{cell::{Cell, RefCell}, ptr::null_mut};
use winapi::{
    shared::windef::{HBITMAP, HDC, HGDIOBJ},
    um::{wingdi::*, winuser::*},
};

/// La imagen donde se arma el cuadro: GDI pinta en su `dc` y nosotros en sus pixeles. Puede ser más baja que la ventana; entonces el
/// cuadro se arma por franjas, que caben en la memoria rápida del procesador, y `arriba` dice cuál es la de ahora.
pub struct Hoja {
    pub dc: HDC,
    bmp: HBITMAP,
    viejo: HGDIOBJ,
    px: *mut u32,
    w: i32,
    h: i32,
    arriba: i32,
}

impl Hoja {
    fn nueva(w: i32, h: i32) -> Option<Hoja> {
        unsafe {
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..bi.bmiHeader };
            let mut px = null_mut();
            let dc = CreateCompatibleDC(null_mut());
            if dc.is_null() {
                return None;
            }
            let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut px, null_mut(), 0);
            let viejo = if bmp.is_null() || px.is_null() { null_mut() } else { SelectObject(dc, bmp.cast()) };
            if viejo.is_null() {
                DeleteDC(dc);
                if !bmp.is_null() {
                    DeleteObject(bmp.cast());
                }
                return None;
            }
            Some(Hoja { dc, bmp, viejo, px: px.cast(), w, h, arriba: 0 })
        }
    }

    fn lienzo(&self) -> Lienzo {
        unsafe {
            GdiFlush(); // lo que GDI tenga pendiente va debajo
            Lienzo::nuevo(self.px, R::new(0, self.arriba, self.w, self.arriba + self.h))
        }
    }
}

impl Drop for Hoja {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.viejo);
            DeleteObject(self.bmp.cast());
            DeleteDC(self.dc);
        }
    }
}

/// Lo que se guarda entre cuadros. Se suelta entero al esconder la ventana.
#[derive(Default)]
pub struct Taller {
    pub motor: Option<Motor>,
    pub iconos: Iconos,
    pub programas: Option<Programas>,
    /// El objeto del equipo que se ve en Rendimiento.
    pub dibujo: Option<Dibujo>,
    pub hoja: Option<Hoja>,
}

thread_local! {
    static TALLER: RefCell<Taller> = RefCell::default();
    /// El DC del cuadro que se está pintando; 0 fuera de él.
    static EN_CURSO: Cell<isize> = const { Cell::new(0) };
}

pub fn con<T>(f: impl FnOnce(&mut Taller) -> T) -> T {
    TALLER.with_borrow_mut(f)
}

/// Suelta todo: letra, iconos e imagen.
pub fn soltar() {
    drop(TALLER.take());
}

/// Por qué no se pudo abrir un cuadro.
#[derive(Debug)]
pub enum Falta {
    /// No hay DirectWrite, y no lo va a haber.
    Letra,
    /// No hubo memoria u objetos de Windows para la imagen; en un rato puede haber.
    Imagen,
}

/// Prepara un cuadro de ese tamaño y devuelve su DC.
pub fn abrir(ventana: isize, w: i32, h: i32) -> Result<HDC, Falta> {
    con(|t| {
        if t.motor.is_none() {
            t.motor = Motor::nuevo();
        }
        t.motor.as_mut().ok_or(Falta::Letra)?.cuadro();
        t.programas.get_or_insert_with(|| Programas::nuevo(ventana));
        if t.hoja.as_ref().is_none_or(|i| (i.w, i.h) != (w, h)) {
            t.hoja = None; // primero se suelta la anterior
            t.hoja = Hoja::nueva(w, h);
        }
        let dc = t.hoja.as_ref().ok_or(Falta::Imagen)?.dc;
        EN_CURSO.set(dc as isize);
        Ok(dc)
    })
}

/// La imagen es ahora la franja de la ventana que empieza en `y`.
pub fn franja(y: i32) {
    con(|t| {
        if let Some(h) = &mut t.hoja {
            h.arriba = y;
            unsafe { SetViewportOrgEx(h.dc, 0, -y, null_mut()) };
        }
    });
}

pub fn cerrar() {
    EN_CURSO.set(0);
}

pub struct Pincel<'a> {
    pub l: Lienzo,
    pub motor: &'a mut Motor,
    pub iconos: &'a mut Iconos,
    pub programas: &'a mut Programas,
    pub dibujo: &'a mut Option<Dibujo>,
    pub p: Paleta,
    pub oscuro: bool,
    pub s: f64,
}

/// Letra de texto, en pixeles lógicos.
pub fn fuente(s: f64, px: f64, peso: u16) -> Tipo {
    Tipo { familia: Familia::Texto, px: (px * s) as f32, peso, aire: 0.0 }
}

/// Letra de título. `aire`: espacio entre letras, en partes del alto.
pub fn titulo(s: f64, px: f64, aire: f64) -> Tipo {
    Tipo { familia: Familia::Titulo, px: (px * s) as f32, peso: 600, aire: (px * s * aire) as f32 }
}

/// Pinta en el cuadro abierto, dentro de `corte`.
pub fn pintar<T>(corte: R, p: Paleta, oscuro: bool, s: f64, f: impl FnOnce(&mut Pincel) -> T) -> Option<T> {
    con(|t| {
        let (Some(h), Some(motor), Some(programas)) = (&t.hoja, &mut t.motor, &mut t.programas) else { return None };
        let mut l = h.lienzo();
        l.corte = corte;
        Some(f(&mut Pincel { l, motor, iconos: &mut t.iconos, programas, dibujo: &mut t.dibujo, p, oscuro, s }))
    })
}

impl Pincel<'_> {
    pub fn px(&self, v: f64) -> i32 {
        (v * self.s).round() as i32
    }

    pub fn texto(&self, px: f64, peso: u16) -> Tipo {
        fuente(self.s, px, peso)
    }

    pub fn titulo(&self, px: f64, aire: f64) -> Tipo {
        titulo(self.s, px, aire)
    }

    pub fn ancho(&mut self, t: Tipo, s: &str) -> f32 {
        self.motor.mide(t, s, Cabe::Todo).0
    }

    pub fn escribe(&mut self, x: f32, base: i32, t: Tipo, s: &str, c: Rgb) -> f32 {
        self.motor.escribe(&mut self.l, x, base, t, s, c, Cabe::Todo)
    }

    /// Termina en `x`. Devuelve dónde empieza.
    pub fn a_la_derecha(&mut self, x: f32, base: i32, t: Tipo, s: &str, c: Rgb) -> f32 {
        let x = x - self.ancho(t, s);
        self.escribe(x, base, t, s, c);
        x
    }

    /// En `max` pixeles: si no cabe, termina en puntos suspensivos. Devuelve lo que ocupó.
    pub fn corto(&mut self, x: f32, base: i32, max: f32, t: Tipo, s: &str, c: Rgb) -> f32 {
        if max < 4.0 {
            return 0.0;
        }
        if self.ancho(t, s) <= max {
            return self.escribe(x, base, t, s, c);
        }
        self.motor.escribe(&mut self.l, x, base, t, s, c, Cabe::Corta(max as i32)).min(max)
    }

    /// El icono de `lado` (lógico) al centro de `r`.
    pub fn icono(&mut self, r: R, i: Icono, lado: f64, c: Rgb) {
        let n = self.px(lado);
        let m = self.iconos.trae(i, n);
        self.l.tinte(r.l + (r.w() - n + 1) / 2, r.t + (r.h() - n + 1) / 2, m, c, None);
    }
}

// ---- lo que `G` pregunta mientras se arma el cuadro ----

fn es_nuestro(g: &G) -> bool {
    let c = EN_CURSO.get();
    c != 0 && c == g.dc as isize
}

fn tipo(g: &G, f: Font) -> Tipo {
    let (familia, px, peso) = match f {
        Font::Ui => (Familia::Texto, 13.0, 400),
        Font::Small => (Familia::Texto, 12.0, 400),
        Font::Semibold => (Familia::Texto, 13.0, 600),
        Font::Title => (Familia::Titulo, 22.0, 600),
        Font::Big => (Familia::Titulo, 20.0, 400),
        Font::Huge => (Familia::Titulo, 30.0, 400),
        Font::Icons => (Familia::Iconos, 16.0, 400),
        Font::IconsSm => (Familia::Iconos, 13.0, 400),
    };
    Tipo { familia, px: (px * g.s) as f32, peso, aire: 0.0 }
}

/// El lienzo del cuadro en curso, recortado como tenga el DC.
fn lienzo<T>(g: &G, f: impl FnOnce(&mut Lienzo, &mut Motor) -> T) -> Option<T> {
    if !es_nuestro(g) {
        return None;
    }
    con(|t| {
        let (h, m) = (t.hoja.as_ref()?, t.motor.as_mut()?);
        let mut l = h.lienzo();
        unsafe {
            let mut r = std::mem::zeroed();
            GetClipBox(g.dc, &mut r);
            l.corte = R::new(r.left, r.top, r.right, r.bottom);
        }
        Some(f(&mut l, m))
    })
}

/// `G::text_in`. false: que lo pinte GDI.
pub fn texto_de_g(g: &G, r: R, s: &str, f: Font, c: Rgb, flags: u32) -> bool {
    lienzo(g, |l, m| {
        let t = tipo(g, f);
        let (mut w, mut h, mut base) = m.mide(t, s, Cabe::Todo);
        let mut cabe = Cabe::Todo;
        if flags & DT_WORDBREAK != 0 {
            cabe = Cabe::Renglones(r.w());
        } else if flags & DT_END_ELLIPSIS != 0 && w > r.w() as f32 {
            cabe = Cabe::Corta(r.w());
        }
        if cabe != Cabe::Todo {
            (w, h, base) = m.mide(t, s, cabe);
            w = w.min(r.w() as f32);
        }
        let libre = r.w() as f32 - w;
        let x = r.l as f32 + if flags & DT_RIGHT != 0 { libre } else if flags & DT_CENTER != 0 { (libre / 2.0).round() } else { 0.0 };
        let y = r.t as f32 + if flags & DT_VCENTER != 0 { (r.h() as f32 - h) / 2.0 } else { 0.0 };
        l.corte = super::trazo::cruce(l.corte, r); // como DrawText, que recorta a su rectángulo
        if flags & (DT_RIGHT | DT_CENTER) != 0 || f as usize >= Font::Icons as usize {
            l.corte.l -= 2; // la primera letra puede asomar un poco
        }
        m.escribe(l, x, (y + base).round() as i32, t, s, c, cabe);
    })
    .is_some()
}

/// También fuera del cuadro: la ayuda de una celda cortada pregunta cuánto mide su texto.
pub fn ancho_de_g(g: &G, s: &str, f: Font) -> Option<i32> {
    super::activo().then(|| con(|t| t.motor.as_mut().map(|m| m.mide(tipo(g, f), s, Cabe::Todo).0.ceil() as i32)))?
}

pub fn alto_de_g(g: &G, s: &str, f: Font, w: i32) -> Option<i32> {
    lienzo(g, |_, m| m.mide(tipo(g, f), s, Cabe::Renglones(w)).1.ceil() as i32)
}

/// Lo que se corre la primera columna de las tablas de WinRust: así empieza donde su encabezado y el título de la página.
pub fn sangria(g: &G) -> i32 {
    if super::activo() { g.px(8.0) } else { 0 }
}

/// `G::round`. false: que lo pinte GDI.
pub fn redondo_de_g(g: &G, r: R, radio: i32, fondo: Option<Rgb>, borde: Option<Rgb>) -> bool {
    let (Some(f), b) = (fondo, borde) else { return false };
    lienzo(g, |l, _| {
        if let Some(b) = b {
            l.redondo(r, radio as f32, b);
        }
        let grosor = if b.is_some() { 1.max(g.px(1.0)) } else { 0 };
        l.redondo(r.inset(grosor), (radio - grosor) as f32, f);
    })
    .is_some()
}
