//! The top bar: tabs, search, icons and the window buttons. Also the band with the title and buttons of the pages that keep WinRust's drawing.
use super::{acomodo::*, iconos::Icono, marco, pestanas::letrero_mas, pincel::Pincel, vista};
use crate::{app::*, data::Data, model::*, ui::*};
use winapi::um::winuser::{HTCLOSE, HTMAXBUTTON, HTMINBUTTON};

/// La línea base que deja un texto de `px` al centro entre `t` y `b`.
pub fn centrada(t: i32, b: i32, px: f64, s: f64) -> i32 {
    (f64::from(t + b) / 2.0 + 0.414 * px * s).floor() as i32
}

pub fn interruptor(q: &mut Pincel, r: R, si: bool) {
    let c = if si { q.p.tinta } else { super::colores::mezcla(q.p.campo, q.p.tinta, 0.26) };
    q.l.redondo(r, r.h() as f32 / 2.0, c);
    let (m, n) = (q.px(3.0), q.px(14.0));
    let x = if si { r.r - m - n } else { r.l + m };
    q.l.redondo(R::new(x, r.t + m, x + n, r.t + m + n), n as f32 / 2.0, q.p.campo);
}

impl App {
    pub(super) fn dibuja_barra(&self, q: &mut Pincel, ui: &Ui, l: &Lay, x: &Extra, maximizada: bool) {
        let p = q.p;
        let zona = |z: Zona| ui.hit == Hit::Nuevo(z);
        q.l.rect(l.band, p.campo);
        super::tablero::cable(q, ui, l, x);
        q.l.redondo(R::new(x.logo.l + q.px(2.0), x.logo.t + q.px(3.0), x.logo.r - q.px(2.0), x.logo.b - q.px(3.0)), (5.0 * q.s) as f32, p.tinta);
        q.icono(x.logo, Icono::Pulso, 24.0, p.marca);

        let base = centrada(0, l.band.b, 15.0, q.s);
        for (i, r) in l.nav_items.iter().enumerate().filter(|(_, r)| r.w() > 0) {
            let activa = NAV[i].0 == ui.page;
            let c = if activa || ui.hit == Hit::Nav(i) { p.tinta } else { p.media };
            q.escribe(r.l as f32, base, tipo_pestana(q.s, activa), NAV[i].2, c);
        }
        if x.mas.w() > 0 {
            let c = if zona(Zona::Mas) { p.tinta } else { p.media };
            q.escribe(x.mas.l as f32, base, tipo_pestana(q.s, false), letrero_mas(), c);
            q.icono(R::new(x.mas.r - q.px(11.0), x.mas.t, x.mas.r, x.mas.b), Icono::Abajo, 11.0, c);
        }

        let radio = (8.0 * q.s) as f32;
        if let Some(r) = x.busca {
            q.l.redondo(r, radio, p.campo2);
        }
        let boton = |b: Btn| l.buttons.iter().find(|x| x.1 == b).map_or(R::default(), |x| x.0);
        for (r, i, sobre) in [
            (x.lupa, Icono::Lupa, zona(Zona::Lupa)),
            (boton(Btn::RunTask), Icono::Nueva, ui.hit == Hit::Button(Btn::RunTask)),
            (x.tema, Icono::Tema, zona(Zona::Tema)),
            (boton(Btn::More), Icono::Mas, ui.hit == Hit::Button(Btn::More)),
        ] {
            if sobre && !(i == Icono::Lupa && x.busca.is_some()) {
                q.l.redondo(r, radio, p.campo2);
            }
            q.icono(r, i, 17.0, p.tinta);
        }

        let (sobre, apretado) = vista::botones();
        for (h, r) in marco::botones(l.client.r, q.s) {
            let r = R::new(r.left, r.top, r.right, r.bottom);
            let cierra = h as isize == HTCLOSE;
            if sobre == h {
                let c = if cierra { Rgb(196, 43, 28) } else { p.campo2 };
                q.l.rect(r, if apretado == h { super::colores::mezcla(c, p.campo, 0.4) } else { c });
            }
            let i = match h as isize {
                HTMINBUTTON => Icono::Minimizar,
                HTMAXBUTTON if maximizada => Icono::Restaurar,
                HTMAXBUTTON => Icono::Maximizar,
                _ => Icono::Cerrar,
            };
            q.icono(r, i, 11.0, if cierra && sobre == h { Rgb(255, 255, 255) } else { p.tinta });
        }
    }

    /// El título de la página, con la misma letra que Procesos, y sus botones.
    pub(super) fn dibuja_banda(&self, q: &mut Pincel, ui: &Ui, d: &Data, l: &Lay, x: &Extra) {
        let Some(b) = x.banda else { return };
        let p = q.p;
        q.l.rect(b, p.campo);
        let t = q.titulo(34.0, -0.015);
        q.escribe(b.l as f32 + x.orilla as f32, b.t + q.px(46.0), t, page_title(ui.page), p.tinta);
        for (r, btn, letrero, _) in l.buttons.iter().filter(|b| !b.2.is_empty()) {
            boton_lleno(q, *r, letrero, "", self.btn_enabled(ui, d, *btn), ui.hit == Hit::Button(*btn));
        }
    }
}

/// Botón de fondo oscuro sobre claro (o al revés), con su atajo. Sin nada elegido va apagado.
pub fn boton_lleno(q: &mut Pincel, r: R, letrero: &str, atajo: &str, sirve: bool, sobre: bool) {
    let p = q.p;
    let (fondo, letra) = if !sirve { (p.campo2, p.media2) } else { (if sobre { super::colores::mezcla(p.tinta, p.campo, 0.14) } else { p.tinta }, p.campo) };
    q.l.redondo(r, (8.0 * q.s) as f32, fondo);
    let r = R::new(r.l, r.t - q.px(1.0), r.r, r.b - q.px(1.0)); // la letra, un poco arriba del centro
    let base = centrada(r.t, r.b, 15.0, q.s);
    let w = q.escribe(r.l as f32 + q.px(16.0) as f32, base, tipo_pestana(q.s, true), letrero, letra);
    if !atajo.is_empty() {
        q.escribe(r.l as f32 + q.px(16.0) as f32 + w + q.px(9.0) as f32, centrada(r.t, r.b, 12.0, q.s), tipo_atajo(q.s), atajo, super::colores::mezcla(fondo, letra, 0.75));
    }
}
