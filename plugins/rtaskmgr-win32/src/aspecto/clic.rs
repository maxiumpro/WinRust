//! Mouse, keyboard and menus of this look. It is a module of `app` (it uses its menus and actions) that lives with the rest of the look.
use super::*;

mod equipos;
mod menus;

use crate::aspecto::{self, ANCHAS, COL_CPU, Extra, PESTANAS, Tono, Zona, activo, extra};
use winapi::shared::windef::HWND;

impl App {
    // ---- medidas de la lista, que cambian con el aspecto ----

    fn es_nueva(ui: &Ui) -> bool {
        activo() && ui.page == Page::Processes
    }

    pub fn alto_fila(&self, ui: &Ui) -> f64 {
        ((if Self::es_nueva(ui) { 35.0 } else { ROW_H }) * self.scale).round()
    }

    pub fn alto_lista(&self, ui: &Ui) -> f64 {
        if Self::es_nueva(ui) { f64::from(aspecto::alto_total(&ui.rows, self.scale)) } else { ui.rows.len() as f64 * self.alto_fila(ui) }
    }

    /// (arriba, abajo) de la fila `i` en la lista.
    pub fn tramo_fila(&self, ui: &Ui, i: usize) -> (f64, f64) {
        let h = self.alto_fila(ui);
        if Self::es_nueva(ui) { aspecto::tramo(&ui.rows, self.scale, i) } else { (i as f64 * h, (i as f64 + 1.0) * h) }
    }

    pub fn alto_contenido(&self, g: &G, ui: &Ui, l: &Lay, d: &Data) -> f64 {
        if Self::es_nueva(ui) { self.alto_lista(ui) } else { self.content_height(g, ui, l, d) }
    }

    pub fn alto_visible(&self, ui: &Ui, l: &Lay) -> f64 {
        self.scroll_area_h(ui, l)
    }

    // ---- repintar solo lo que cambió ----

    /// Cambió la lista (se desplazó). `todo`: también algo de afuera.
    pub(super) fn invalida_lista(&self, todo: bool) {
        let r = {
            let ui = self.ui.borrow();
            extra(&ui).filter(|_| !todo && Self::es_nueva(&ui)).map(|(l, _)| l.rows_area)
        };
        match r {
            Some(r) => self.invalida(r),
            None => self.invalidate(),
        }
    }

    /// El ratón pasó de una fila a otra. false: cambió algo más y hay que repintar todo.
    pub(super) fn invalida_filas(&self, antes: Hit, ahora: Hit) -> bool {
        if let Some(si) = self.invalida_equipos(antes, ahora) {
            return si;
        }
        let ui = self.ui.borrow();
        let Some((l, _)) = extra(&ui).filter(|_| Self::es_nueva(&ui) && ui.drag.is_none()) else { return false };
        let area = l.rows_area;
        let mut v = vec![];
        for h in [antes, ahora] {
            match h {
                Hit::None => {}
                Hit::Row(i) | Hit::Chevron(i) => v.extend(aspecto::filas(&ui.rows, self.scale).nth(i).map(|(_, t, b)| {
                    let de = area.t - ui.scroll as i32;
                    R::new(area.l, (de + t).max(area.t), area.r, (de + b).min(area.b))
                })),
                _ => return false,
            }
        }
        drop(ui);
        v.into_iter().for_each(|r| self.invalida(r));
        true
    }

    fn invalida(&self, r: R) {
        if let Some(h) = self.win.handle.hwnd() {
            unsafe { InvalidateRect(h, &r.rc(), 0) };
        }
    }

    // ---- ratón ----

    /// La rueda y la lectura mueven las filas debajo de un ratón quieto.
    pub fn toca_otra_vez(&self, ui: &mut Ui) {
        if ui.hover_list && ui.drag.is_none() && ui.col_drag.is_none() && ui.head_drag.is_none() {
            ui.hit = self.hit_test(ui, ui.mouse.0, ui.mouse.1);
        }
    }

    /// Qué hay en ese punto. None: lo de la página, que lo contesta WinRust.
    pub fn toca(&self, ui: &Ui, x: i32, y: i32) -> Option<Hit> {
        let (l, e) = extra(ui)?;
        if let Some(i) = l.nav_items.iter().position(|r| r.contains(x, y)) {
            return Some(Hit::Nav(i));
        }
        if let Some(b) = l.buttons.iter().find(|b| b.0.contains(x, y)) {
            return Some(Hit::Button(b.1));
        }
        if let Some(z) = e.zonas.iter().find(|z| z.0.contains(x, y)) {
            return Some(Hit::Nuevo(z.1));
        }
        if l.band.contains(x, y) || e.banda.is_some_and(|b| b.contains(x, y)) {
            return Some(Hit::None);
        }
        if let Some(t) = &e.tablero {
            return Some(self.toca_tablero(ui, l, t, x, y));
        }
        if ui.page != Page::Processes {
            return None;
        }
        Some(self.toca_lista(ui, l, e, x, y))
    }

    fn toca_lista(&self, ui: &Ui, l: &Lay, e: &Extra, x: i32, y: i32) -> Hit {
        let px = |v: f64| (v * self.scale).round() as i32;
        let xs = &l.col_x;
        if l.header.contains(x, y) {
            // la orilla izquierda de cada columna que tiene ancho; los lugares son los de las que se ven
            if let Some(i) = (1..l.cols.len()).find(|&i| l.cols[i] >= COL_CPU && (x - xs[i]).abs() <= px(5.0) && xs[i + 1] > xs[i]) {
                return Hit::ColResize(i);
            }
            return (0..xs.len() - 1).find(|&i| x >= xs[i] && x < xs[i + 1]).map_or(Hit::None, Hit::Header);
        }
        if !l.rows_area.contains(x, y) {
            return Hit::None;
        }
        if x >= l.rows_area.r - px(14.0) && aspecto::pulgar(ui, l, self.scale).is_some() {
            return Hit::VBar;
        }
        if x >= e.fin {
            return Hit::None;
        }
        let y = y - l.rows_area.t + ui.scroll as i32;
        match aspecto::filas(&ui.rows, self.scale).find(|f| y >= f.1 && y < f.2) {
            Some((i, ..)) if ui.rows[i].expandable && x >= e.orilla - px(10.0) && x < e.orilla + px(20.0) => Hit::Chevron(i),
            Some((i, ..)) if !ui.rows[i].header => Hit::Row(i),
            _ => Hit::None,
        }
    }

    /// La columna sigue al ratón por su orilla izquierda: las de la derecha no se mueven y el nombre toma o cede el resto.
    pub(super) fn arrastra_columna(&self, i: usize, x: i32) {
        let (c, ancho) = {
            let mut ui = self.ui.borrow_mut();
            ui.hit = Hit::ColResize(i);
            let Some((l, e)) = extra(&ui) else { return };
            let mide = |v: i32| f64::from(v) / self.scale;
            let Some(&c) = l.cols.get(i).filter(|c| **c >= COL_CPU) else { return };
            let libre = mide(l.col_x[i + 1] - l.col_x[i] + l.col_x[1] - e.orilla) - 200.0;
            (c, mide(l.col_x[i + 1] - x).clamp(64.0, libre.max(64.0)))
        };
        let mut d = self.data.borrow_mut();
        d.cfg.colw_new.resize(ANCHAS, 0.0);
        d.cfg.colw_new[c - COL_CPU] = ancho;
        drop(d);
        self.invalidate();
    }

    /// La de una fila de Procesos.
    pub(super) fn ayuda_de_fila(&self, ui: &Ui, l: &Lay, row: &Row, x: i32) -> Option<String> {
        aspecto::ayuda_de(l, extra(ui)?.1, row, x, self.scale).map(|t| super::mouse::tip_text(&t))
    }

    /// Lo que dice la ayuda de lo que está bajo el ratón.
    pub(super) fn ayuda(&self, ui: &Ui, hit: Hit) -> Option<String> {
        use winrust_common::shortcuts::{Action, get};
        let (l, e) = extra(ui)?;
        let con = |t: &str, a: Action| if get(a).is_none() { t.to_string() } else { format!("{t} ({})", get(a).format()) };
        Some(match hit {
            Hit::Nuevo(Zona::Lupa) => con(t!("Поиск", "Search", ar: "بحث", es: "Buscar", de: "Suchen"), Action::TaskmgrSearch),
            Hit::Nuevo(Zona::Tema) => t!("Светлая или тёмная", "Light or dark", ar: "فاتح أو داكن", es: "Claro u oscuro", de: "Hell oder dunkel").into(),
            Hit::Nuevo(Zona::Fila) => t!("Другие действия", "More actions", ar: "إجراءات أخرى", es: "Más acciones", de: "Weitere Aktionen").into(),
            Hit::Button(Btn::RunTask) => page_buttons(Page::Processes)[0].1.into(),
            Hit::Button(Btn::More) => t!("Другие параметры", "More options", ar: "خيارات أخرى", es: "Más opciones", de: "Weitere Optionen").into(),
            Hit::Button(Btn::Efficiency) if ui.page == Page::Processes => page_buttons(Page::Processes)[2].1.into(),
            Hit::Nuevo(z @ (Zona::Nucleos | Zona::Ubicacion)) if e.angosto => aspecto::letrero_accion(z).into(),
            Hit::Header(i) if ui.page == Page::Processes && l.cols.get(i).is_some_and(|c| columns(ui.page)[*c].metric == Some(Metric::Net)) && self.data.borrow().etw.is_none() => t!("Сеть каждой программы видна только с правами администратора", "The network use of each program needs administrator rights", ar: "يتطلب عرض استخدام الشبكة لكل برنامج صلاحيات المسؤول", es: "La red de cada programa solo se ve como administrador", de: "Die Netzwerknutzung je Programm ist nur mit Administratorrechten sichtbar").into(),
            _ => return None,
        })
    }

    pub(super) fn clic_nuevo(&self, h: HWND, z: Zona) {
        match z {
            Zona::Nada => return,
            Zona::General | Zona::PorNucleo => return self.do_act(Act::CpuGraph(u8::from(z == Zona::PorNucleo))),
            Zona::Kernel => return self.do_act(Act::ToggleKernelTimes),
            Zona::Copiar => return self.do_act(Act::CopyPerf),
            Zona::Resumen => return self.do_act(Act::ToggleSummary),
            _ => {}
        }
        let r = { let ui = self.ui.borrow(); extra(&ui).and_then(|(_, e)| e.zonas.iter().find(|c| c.1 == z).map(|c| c.0)) };
        let Some(r) = r else { return };
        match z {
            Zona::Tema => {
                let oscuro = self.ui.borrow().th.dark;
                self.do_act(Act::SetTheme(u8::from(!oscuro)));
            }
            Zona::Lupa if aspecto::busca_abierta() && self.ui.borrow().page_has_search() => self.cierra_busca(),
            Zona::Lupa if aspecto::recien_cerrada() => {}
            Zona::Lupa => self.abre_busca(),
            Zona::Ubicacion => self.do_act(Act::OpenDir),
            Zona::Mas => {
                let v: Vec<MI> = { let ui = self.ui.borrow(); PESTANAS.iter().filter(|p| ui.lay.as_ref().is_some_and(|l| l.nav_items[lugar(**p)].w() == 0)).map(|p| MI::Item(page_title(*p), Act::Go(*p))).collect() };
                self.despliega(h, &v, r.l, r.b, 0);
            }
            Zona::Nucleos => {
                // las mismas opciones que el menú de la fila, con la suya marcada
                let v = self.row_menu().into_iter().find_map(|m| match m {
                    MI::Sub(_, v) if v.iter().any(|i| matches!(i, MI::Item(_, Act::Affinity(_)) | MI::Radio(_, Act::Affinity(_), _) | MI::Check(_, Act::Affinity(_), _))) => Some(v),
                    _ => None,
                }).unwrap_or_default();
                self.despliega(h, &v, r.l, r.t, TPM_BOTTOMALIGN);
            }
            Zona::Fila => self.despliega(h, &self.row_menu(), r.r, r.t, TPM_BOTTOMALIGN | TPM_RIGHTALIGN),
            _ => {}
        }
    }

    /// Las teclas que cambian con este aspecto. true: ya se atendió.
    pub(super) fn tecla_nueva(&self, mods: u32, vk: u32) -> bool {
        use winrust_common::shortcuts::{Action, get};
        if !activo() {
            return false;
        }
        if get(Action::TaskmgrSearch).matches(mods, vk) {
            self.abre_busca();
            return true;
        }
        let mut ui = self.ui.borrow_mut();
        if mods == 0 && vk as i32 == VK_ESCAPE && Self::es_nueva(&ui) && ui.search.is_empty() && ui.sel.take().is_some() {
            ui.hold = None; // sin nada elegido, el pie vuelve a su línea y la lista a su orden
            drop(ui);
            self.invalidate();
            return true;
        }
        false
    }

    // ---- búsqueda ----

    /// Abre el campo y le da el teclado. Las páginas sin lista llevan a Procesos.
    pub(super) fn abre_busca(&self) {
        if !self.ui.borrow().page_has_search() {
            self.go_page(Page::Processes);
        }
        if let Some(h) = self.search.handle.hwnd() {
            unsafe {
                ShowWindow(h, SW_SHOWNA); // escondido no acepta el teclado; su lugar se lo da el siguiente cuadro
                SetFocus(h);
            }
        }
        aspecto::abrir_busca(true);
        self.invalidate();
    }

    pub fn cierra_busca(&self) {
        aspecto::abrir_busca(false);
        if !self.search.text().is_empty() {
            self.search.set_text("");
            self.on_search_changed();
        }
        if let Some(h) = self.win.handle.hwnd() {
            unsafe { SetFocus(h) };
        }
        self.invalidate();
    }

    /// El campo de verdad, encima del dibujado.
    pub(super) fn coloca_busca(&self) {
        let (r, si) = { let ui = self.ui.borrow(); extra(&ui).map_or((R::default(), false), |(l, e)| (l.search, e.busca.is_some())) };
        if self.search_rect.get() == r && self.search.visible() == si {
            return;
        }
        self.search_rect.set(r);
        let Some(h) = self.search.handle.hwnd() else { return };
        let alto = (20.0 * self.scale).round() as i32;
        unsafe {
            SetWindowPos(h, std::ptr::null_mut(), r.l, r.t + (r.h() - alto) / 2 + (2.0 * self.scale).round() as i32, r.w().max(1), alto, SWP_NOZORDER | SWP_NOACTIVATE);
            ShowWindow(h, if si { SW_SHOWNA } else { SW_HIDE });
        }
    }
}

/// El lugar de una página en `NAV`.
fn lugar(p: Page) -> usize {
    NAV.iter().position(|n| n.0 == p).unwrap_or(0)
}
