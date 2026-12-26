//! An optional look for the window. WinRust keeps its own whole: everything else is here, and its files only get short hooks. `README.md` in this
//! folder is the guide. Names and comments are in Spanish; `aspecto` means look.
//! `colores`: the colour recipe. `trazo`, `camino`, `letra`, `cobertura`, `com`, `iconos`, `programas`, `dibujante`, `tinta`, `grafica`, `pincel`: what to paint with.
//! `acomodo`, `pestanas`, `rendimiento`: where things go. `barra`, `procesos`, `pie`, `tablero`, `faja`, `cuadro`: what is painted. `ficha`,
//! `nombres`, `equipo`: what is said about each resource, and `objetos` its drawings. `marco`: the window frame. `campo`: the search field.
//! `vista`: what is remembered. `clic`, `equipos` and `menus` hang from `app`, because they use its menus and actions.
mod acomodo;
mod barra;
mod camino;
mod campo;
mod cobertura;
mod colores;
mod com;
mod cuadro;
mod dibujante;
mod equipo;
mod faja;
mod ficha;
mod grafica;
mod iconos;
mod letra;
mod marco;
mod nombres;
mod objetos;
mod pestanas;
mod pie;
mod pincel;
mod procesos;
mod programas;
mod rendimiento;
mod tablero;
mod tinta;
mod trazo;
mod vista;

pub use acomodo::{ANCHAS, Extra, Zona, alto_total, extra, filas, letrero_accion, tramo};
pub use campo::atender;
pub use colores::{Tono, tema};
pub use ficha::existe;
pub use marco::{mensaje, preparar};
pub use pestanas::PESTANAS;
pub use pincel::{alto_de_g, ancho_de_g, redondo_de_g, sangria, texto_de_g};
pub use procesos::{COL_CPU, ayuda_de, pulgar, titulo as nombre_columna};
pub use rendimiento::Tablero;
pub use tablero::zona_en;
pub use vista::{abrir_busca, activo, alinea_menu, alinear_menu, busca_abierta, desplazar_lista, lista_desplazada, poner_tono, recien_cerrada};

use crate::{app::App, model::{Page, Row}, store::Settings, ui::Theme};

/// El tema que manda este aspecto, si es el que se usa.
pub fn tema_actual(oscuro: bool) -> Option<Theme> {
    activo().then(|| tema(&colores::paleta(vista::tono(), oscuro), oscuro))
}

/// En Procesos, lo más sospechoso primero, como los números. El clásico empieza por lo que no tiene nada.
pub fn baja_primero(page: Page, col: usize) -> bool {
    activo() && page == Page::Processes && col == procesos::COL_SOSPECHA
}

/// Las filas de Procesos, con los empates siempre en el mismo orden. El clásico y las demás páginas tienen el suyo.
pub fn ordena(rows: &mut Vec<Row>, page: Page, orden: (usize, bool)) {
    if activo() && page == Page::Processes {
        procesos::desempata(rows, orden);
    }
}

/// «Reset columns»: los anchos de este aspecto se guardan aparte.
pub fn olvida_anchos(cfg: &mut Settings, page: Page) {
    if activo() && page == Page::Processes {
        cfg.colw_new.clear();
    }
}

fn toca_nuevo(cfg: &Settings) -> bool {
    use winrust_common::style::{Style, style};
    cfg.look_new && style() != Style::Win98 && !vista::sin_letra()
}

/// Solo para las pruebas: ver la ventana a otra escala sin cambiar la de Windows.
pub fn escala_de_prueba() -> Option<f64> {
    std::env::var("RTASKMGR_SCALE").ok()?.parse().ok().filter(|s| (1.0..=3.0).contains(s) && !crate::sys::is_admin())
}

impl App {
    /// Pone el aspecto que toca (el ajuste, o el estilo de WinRust, cambiaron), con su marco, su tema y sin reiniciar. true: cambió.
    pub fn ajusta_aspecto(&self) -> bool {
        let nuevo = toca_nuevo(&self.data.borrow().cfg);
        if !vista::poner_activo(nuevo) {
            return false;
        }
        pincel::soltar();
        {
            let mut ui = self.ui.borrow_mut();
            (ui.lay, ui.tip, ui.scroll, ui.hold) = (None, None, 0.0, None);
        }
        if let Some(h) = self.win.handle.hwnd() {
            marco::rehacer(h);
        }
        self.search_rect.set(Default::default());
        self.letra_de_busca();
        self.apply_theme();
        true
    }

    /// No hay con qué pintarlo: el clásico mientras viva el programa, sin tocar el ajuste.
    fn sin_aspecto(&self) {
        vista::poner_sin_letra();
        self.ajusta_aspecto();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{parse, render};

    #[test]
    fn el_ajuste_es_clasico_de_fabrica_y_todo_se_guarda() {
        let s = parse("view=2\npsort=3\ncolw=0:255,61,84\n");
        assert!(!s.look_new && s.tone == Tono::Cpu && s.colw_new.is_empty(), "un archivo de antes");
        let s = Settings { look_new: true, tone: Tono::Gpu, colw_new: vec![0.0, 144.0, 0.0, 0.0, 90.0, 0.0], ..Settings::default() };
        assert!(render(&s).contains("\nlook=new\ntone=gpu\nnewcolw=0,144,0,0,90,0\n"));
        assert_eq!(parse(&render(&s)), s);
        assert!(render(&Settings::default()).contains("\nlook=classic\ntone=cpu\n"));
        let s = parse("look=otro\ntone=rosa\nnewcolw=80,NaN,-5,9999,1,2,3,4\n");
        assert_eq!((s.look_new, s.tone, s.colw_new), (false, Tono::Cpu, vec![80.0, 0.0, 0.0, 0.0, 1.0, 2.0]));
    }

    #[test]
    fn sin_calor_en_las_celdas_en_ningun_tema() {
        for (t, o) in Tono::TODOS.into_iter().flat_map(|t| [(t, false), (t, true)]) {
            let th = tema(&colores::paleta(t, o), o);
            assert!(th.heat0 == th.heat1 && th.dark == o);
        }
        for o in [false, true] {
            let th = crate::ui::theme(o);
            assert!(th.heat0 != th.heat1, "el clásico conserva el suyo");
        }
    }
}
