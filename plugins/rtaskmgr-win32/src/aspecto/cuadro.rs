//! One full frame: layout, page, bar and footer into an image, and from there to the window.
use super::{acomodo::extra, colores::{Paleta, paleta}, marco::RELOJ, pincel::{self, Pincel}, trazo::cruce, vista};
use crate::{app::*, draw::perf_items_for, model::Page, ui::*};
use std::ptr::null;
use winapi::{shared::windef::HWND, um::{wingdi::{BitBlt, SRCCOPY}, winuser::*}};

/// Sin otro cuadro en este rato se suelta la imagen: al desplazar o pasar el ratón sirve la misma, y entre lectura y lectura no ocupa.
const DESCANSO: u32 = 300;

/// Alto de cada franja de Procesos y Rendimiento. Las páginas de WinRust se arman enteras: repetir su dibujo por franja costaría más.
const FRANJA: i32 = 140;

impl App {
    pub(super) fn paleta(&self, th: &Theme) -> Paleta {
        paleta(vista::tono(), th.dark)
    }

    pub fn pintar_nuevo(&self, h: HWND) {
        self.ajusta_tono();
        if vista::busca_abierta() && self.search.text().is_empty() && self.search.handle.hwnd() != Some(unsafe { GetFocus() }) {
            vista::abrir_busca(false); // vacío y sin el teclado: se recoge
        }
        let (Ok(d), Ok(mut ui)) = (self.data.try_borrow(), self.ui.try_borrow_mut()) else {
            // igual que el cuadro de WinRust: alguien más arriba lo está usando
            unsafe {
                ValidateRect(h, null());
                SetTimer(h, REPAINT_TIMER, 15, None);
            }
            return;
        };
        unsafe {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(h, &mut ps);
            let mut rc = std::mem::zeroed();
            GetClientRect(h, &mut rc);
            let (w, a) = (rc.right, rc.bottom);
            let por_franjas = matches!(ui.page, Page::Processes | Page::Performance);
            if w > 0 && a > 0 {
                let dc = match pincel::abrir(h as isize, w, if por_franjas { FRANJA.min(a) } else { a }) {
                    Ok(dc) => dc,
                    Err(falta) => {
                        EndPaint(h, &ps);
                        drop((d, ui));
                        if let pincel::Falta::Imagen = falta {
                            SetTimer(h, REPAINT_TIMER, 500, None); // se queda lo que había y se intenta otra vez
                            return;
                        }
                        // sin DirectWrite no hay aspecto nuevo: se queda el clásico mientras viva el programa
                        return self.sin_aspecto();
                    }
                };
                let g = G { dc, seen: std::ptr::null_mut(), s: self.scale, th: ui.th, fonts: &self.fonts };
                let items = if ui.page == Page::Performance { perf_items_for(&d, Some(ui.perf_sel)) } else { vec![] };
                let l = self.acomodo_nuevo(&g, &ui, &d, &items, w, a);
                let area = self.alto_visible(&ui, &l);
                let tope = (self.alto_contenido(&g, &ui, &l, &d) - area).max(0.0);
                ui.scroll = ui.scroll.clamp(0.0, tope);
                ui.lay = Some(l);
                self.toca_otra_vez(&mut ui);
                let sucio = R::new(ps.rcPaint.left, ps.rcPaint.top, ps.rcPaint.right, ps.rcPaint.bottom);
                let p = self.paleta(&ui.th);
                let (l, x) = extra(&ui).expect("acaba de ponerse");
                let maximizada = IsZoomed(h) != 0;
                let paso = if por_franjas { FRANJA } else { a };
                for t in (0..a).step_by(paso as usize).filter(|t| t + paso > sucio.t && *t < sucio.b) {
                    let corte = cruce(sucio, R::new(0, t, w, t + paso));
                    let toca = |r: R| r.t < corte.b && r.b > corte.t;
                    let pintar = |f: &mut dyn FnMut(&mut Pincel)| pincel::pintar(corte, p, ui.th.dark, self.scale, |q| f(q));
                    pincel::franja(t);
                    pintar(&mut |q| {
                        q.l.rect(corte, p.campo);
                        if ui.page == Page::Processes {
                            self.dibuja_procesos(q, &ui, &d, l, x);
                            if x.pie.is_some_and(toca) {
                                self.dibuja_pie(q, &ui, &d, l, x);
                            }
                        } else if ui.page == Page::Performance {
                            super::tablero::pinta(q, &ui, &d, l, x, &items);
                            if x.pie.is_some_and(toca) {
                                self.dibuja_pie_rendimiento(q, &ui, &d, x);
                            }
                        }
                    });
                    match ui.page {
                        Page::Processes | Page::Performance => {}
                        Page::Insights => self.draw_insights(&g, &ui, &d, l),
                        Page::Settings => self.draw_settings(&g, &ui, &d, l),
                        _ => self.draw_table(&g, &ui, &d, l),
                    }
                    pintar(&mut |q| {
                        if toca(l.band) {
                            self.dibuja_barra(q, &ui, l, x, maximizada);
                        }
                        if x.banda.is_some_and(toca) {
                            self.dibuja_banda(q, &ui, &d, l, x);
                        }
                        self.dibuja_avisos(q, &ui, l);
                    });
                    self.draw_run_dialog(&g, &ui, l);
                    BitBlt(hdc, corte.l, corte.t, corte.w(), corte.h(), dc, corte.l, corte.t, SRCCOPY);
                }
                pincel::franja(0);
                pincel::cerrar();
                self.anota_acomodo(&ui, tope);
                SetTimer(h, RELOJ, DESCANSO, None);
            }
            EndPaint(h, &ps);
        }
        drop((d, ui));
        self.place_search();
        self.place_run_input();
    }

    /// La ayuda al pasar el ratón y el aviso de abajo, del tamaño de su texto.
    fn dibuja_avisos(&self, q: &mut Pincel, ui: &Ui, l: &Lay) {
        use super::letra::Cabe;
        let p = q.p;
        if let Some((texto, (x, y))) = ui.tip.as_ref().filter(|_| !ui.run) {
            let t = q.texto(13.0, 400);
            let max = q.px(430.0).min(l.client.w() - q.px(60.0));
            let (w, h, base) = q.motor.mide(t, texto, Cabe::Renglones(max));
            let (mx, my) = (q.px(12.0), q.px(8.0));
            let (w, h) = (w.ceil() as i32 + 2 * mx, h.ceil() as i32 + 2 * my);
            let x = (x + q.px(12.0)).min(l.client.r - w - q.px(8.0)).max(q.px(8.0));
            let y = if y + q.px(22.0) + h > l.client.b { y - h - q.px(8.0) } else { y + q.px(22.0) };
            let r = R::new(x, y, x + w, y + h);
            q.l.redondo(r, (8.0 * q.s) as f32, p.linea2);
            q.l.redondo(r.inset(1.max(q.px(1.0))), (7.0 * q.s) as f32, p.hoja);
            q.motor.escribe(&mut q.l, (x + mx) as f32, y + my + base.round() as i32, t, texto, p.tinta, Cabe::Renglones(max));
        }
        if let Some((texto, _)) = &ui.toast {
            let t = q.texto(15.0, 400);
            let max = (l.client.w() - q.px(120.0)) as f32;
            let w = q.ancho(t, texto).min(max).ceil() as i32 + q.px(30.0);
            let abajo = l.client.b - q.px(82.0);
            let r = R::new((l.client.w() - w) / 2, abajo - q.px(38.0), (l.client.w() + w) / 2, abajo);
            q.l.redondo(r, (8.0 * q.s) as f32, p.tinta);
            q.corto((r.l + q.px(15.0)) as f32, super::barra::centrada(r.t, r.b, 15.0, q.s), max, t, texto, p.campo);
        }
    }
}
