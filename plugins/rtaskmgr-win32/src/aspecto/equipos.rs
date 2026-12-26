//! The mouse on the Performance page, and the colour each device gives the window.
use super::*;

impl App {
    /// El ratón pasó de un equipo a otro en la lista: se repintan esos dos. Some(false): cambió algo más. None: no es Rendimiento.
    pub(super) fn invalida_equipos(&self, antes: Hit, ahora: Hit) -> Option<bool> {
        let v: Vec<R> = {
            let ui = self.ui.borrow();
            let (l, _) = extra(&ui).filter(|(_, e)| e.tablero.is_some() && ui.drag.is_none())?;
            [antes, ahora].iter().filter_map(|h| if let Hit::PerfItem(i) = h { l.perf_items.get(*i).copied() } else { None }).collect()
        };
        let quieto = |h| matches!(h, Hit::PerfItem(_) | Hit::None | Hit::Nuevo(Zona::Nada));
        let si = quieto(antes) && quieto(ahora);
        if si {
            v.into_iter().for_each(|r| self.invalida(r));
        }
        Some(si)
    }

    /// La rueda sobre la lista de equipos la desplaza a ella, si no caben todos. true: ya se atendió.
    pub(in crate::app) fn rueda_en_equipos(&self, delta: i16) -> bool {
        let area = {
            let ui = self.ui.borrow();
            let Some((l, _)) = extra(&ui).filter(|(l, e)| e.tablero.is_some() && l.perf_list.contains(ui.mouse.0, ui.mouse.1)) else { return false };
            let alto = l.perf_items.iter().map(R::h).sum::<i32>() + (16.0 * self.scale) as i32;
            if alto <= l.perf_list.h() {
                return false;
            }
            aspecto::desplazar_lista((aspecto::lista_desplazada() - i32::from(delta) / 2).clamp(0, alto - l.perf_list.h()));
            l.perf_list
        };
        self.invalida(area);
        true
    }

    pub(super) fn toca_tablero(&self, ui: &Ui, l: &Lay, t: &aspecto::Tablero, x: i32, y: i32) -> Hit {
        if l.perf_list.contains(x, y) {
            return l.perf_items.iter().position(|r| r.contains(x, y)).map_or(Hit::Nuevo(Zona::Nada), Hit::PerfItem);
        }
        if !l.perf_main.contains(x, y) {
            return Hit::Nuevo(Zona::Nada);
        }
        if x >= l.perf_main.r - (14.0 * self.scale) as i32 && l.perf_content_h > f64::from(l.perf_main.h()) + 0.5 {
            return Hit::VBar;
        }
        aspecto::zona_en(t, x, y + ui.scroll.round() as i32).map_or(Hit::None, Hit::Nuevo)
    }

    /// El del recurso por el que se ordena Procesos o el del equipo abierto en Rendimiento; en lo demás, el que ya tenía.
    pub fn ajusta_tono(&self) {
        if let (Ok(mut ui), Ok(d)) = (self.ui.try_borrow_mut(), self.data.try_borrow()) {
            if !aspecto::existe(&d, ui.perf_sel) {
                ui.perf_sel = PerfKind::Cpu; // lo quitaron mientras se veía
            }
        }
        let tono = {
            let (Ok(ui), Ok(d)) = (self.ui.try_borrow(), self.data.try_borrow()) else { return };
            match ui.page {
                Page::Processes => columns(Page::Processes).get(ui.sort_of(Page::Processes).0).and_then(|c| c.metric).map_or(d.cfg.tone, Tono::de_metrica),
                Page::Performance => Tono::de_equipo(ui.perf_sel),
                _ => d.cfg.tone,
            }
        };
        let Ok(mut d) = self.data.try_borrow_mut() else { return };
        d.cfg.tone = tono;
        drop(d);
        if aspecto::poner_tono(tono) {
            self.apply_theme();
        }
    }
}
