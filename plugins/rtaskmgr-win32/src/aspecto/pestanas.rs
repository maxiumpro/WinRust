//! The top bar layout: which tabs fit, the icons and the search field.
use super::{acomodo::*, letra::{Cabe, Motor}, vista};
use crate::{app::*, model::*, ui::*};

/// De la barra, libre siempre para arrastrar la ventana.
const LIBRE: f64 = 120.0;
const CAMPO: f64 = 190.0;

/// El orden de las pestañas; las que no caben van en «Más».
pub const PESTANAS: [Page; 11] = [
    Page::Processes, Page::Performance, Page::Startup, Page::Services, Page::Details, Page::Users,
    Page::History, Page::Insights, Page::Rules, Page::Boost, Page::Settings,
];

pub fn letrero_mas() -> &'static str {
    t!("Ещё", "More", ar: "المزيد", es: "Más", pt: "Mais", fr: "Plus", de: "Mehr", ja: "その他", zh: "更多", tw: "更多", tr: "Diğer", uk: "Ще")
}

/// Cuáles pestañas se ven: las primeras que quepan en `libre`, y siempre la activa. `anchos` ya trae el hueco que sigue a cada una.
pub fn visibles(anchos: &[f32], activa: usize, mas: f32, libre: f32) -> Vec<usize> {
    let total: f32 = anchos.iter().sum();
    if total <= libre {
        return (0..anchos.len()).collect();
    }
    (0..anchos.len())
        .rev()
        .map(|n| {
            let mut v: Vec<usize> = (0..n).collect();
            if activa >= n {
                v.push(activa);
            }
            v
        })
        .find(|v| v.iter().map(|i| anchos[*i]).sum::<f32>() + mas <= libre)
        .unwrap_or_else(|| vec![activa])
}

/// Pestañas, iconos y campo de búsqueda.
pub(super) fn acomoda(m: &mut Motor, l: &mut Lay, x: &mut Extra, ui: &Ui, s: f64, w: i32) {
    let px = |v: f64| (v * s).round() as i32;
    let mut mide = |t: &str, activa: bool| m.mide(tipo_pestana(s, activa), t, Cabe::Todo).0;
    let b = |r: i32, n: f64| R::new(r - px(n), px((BARRA - BOTON) / 2.0), r, px((BARRA + BOTON) / 2.0));
    // de derecha a izquierda, desde los botones de la ventana
    let mut r = w - super::marco::ancho_botones(s) - px(22.0);
    let paso = px(2.0);
    let mas = b(r, BOTON);
    r = mas.l - paso;
    x.tema = b(r, BOTON);
    r = x.tema.l - paso;
    let nueva = b(r, BOTON);
    r = nueva.l - paso;
    l.buttons = vec![(nueva, Btn::RunTask, "", ' '), (mas, Btn::More, "", ' ')];
    let izq = x.orilla + px(24.0 + 22.0);
    x.logo = R::new(x.orilla, px(12.0), x.orilla + px(24.0), px(36.0));

    let hueco = (20.0 * s) as f32;
    let activa = PESTANAS.iter().position(|p| *p == ui.page).unwrap_or(0);
    let anchos: Vec<f32> = PESTANAS.iter().enumerate().map(|(i, p)| mide(page_title(*p), i == activa) + hueco).collect();
    let ancho_mas = mide(letrero_mas(), false) + (17.0 * s) as f32;
    // hasta dónde llega la barra de pestañas con el campo cerrado
    let fin = |campo: i32| r - px(BOTON) - campo - px(22.0);
    let buscable = ui.page_has_search();
    let mut v = visibles(&anchos, activa, ancho_mas, (fin(0) - izq - px(LIBRE)) as f32);
    let largo = |v: &[usize]| v.iter().map(|i| anchos[*i]).sum::<f32>() + if v.len() < anchos.len() { ancho_mas } else { -hueco };
    let campo = px(CAMPO);
    let cabe = izq as f32 + largo(&v) + (24.0 * s) as f32 <= fin(campo) as f32;
    let abierta = buscable && !ui.run && (cabe || vista::busca_abierta() || !ui.search.is_empty());
    if abierta && !cabe {
        v = visibles(&anchos, activa, ancho_mas, (fin(campo) - izq - px(20.0)) as f32);
    }
    x.lupa = b(r - if abierta { campo } else { 0 }, BOTON);
    if abierta {
        let q = R::new(x.lupa.l, x.lupa.t, r, x.lupa.b);
        x.busca = Some(q);
        l.search = R::new(x.lupa.r, q.t, q.r - px(10.0), q.b);
    }
    l.nav_items = vec![R::default(); NAV.len()];
    let mut p = izq as f32;
    let caja = |p: f32, ancho: f32| R::new(p.round() as i32, px(8.0), (p + ancho).round() as i32, px(40.0));
    for i in &v {
        let n = NAV.iter().position(|n| n.0 == PESTANAS[*i]).unwrap_or(0);
        l.nav_items[n] = caja(p, anchos[*i] - hueco);
        p += anchos[*i];
    }
    if v.len() < anchos.len() {
        x.mas = caja(p, ancho_mas);
    }
    x.zonas = vec![(x.mas, Zona::Mas), (x.lupa, Zona::Lupa), (x.tema, Zona::Tema)];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_pestana_activa_siempre_se_ve() {
        let a = [80.0, 100.0, 60.0, 70.0, 60.0, 70.0, 160.0, 90.0, 50.0, 70.0, 100.0];
        assert_eq!(visibles(&a, 0, 50.0, 2000.0), (0..11).collect::<Vec<_>>(), "si todas caben no hay «Más»");
        assert_eq!(visibles(&a, 1, 50.0, 430.0), [0, 1, 2, 3, 4]);
        assert_eq!(visibles(&a, 10, 50.0, 430.0), [0, 1, 2, 10]);
        for libre in (0..1000).step_by(7) {
            for activa in 0..a.len() {
                let libre = libre as f32;
                let v = visibles(&a, activa, 50.0, libre);
                assert!(v.contains(&activa));
                assert!(v.len() == 1 || v.iter().map(|i| a[*i]).sum::<f32>() + if v.len() < a.len() { 50.0 } else { 0.0 } <= libre);
                assert!(v.windows(2).all(|p| p[0] < p[1]));
            }
        }
    }

    #[test]
    fn las_once_paginas_tienen_pestana() {
        let v: std::collections::HashSet<_> = PESTANAS.into_iter().collect();
        assert_eq!(v.len(), NAV.len());
    }
}
