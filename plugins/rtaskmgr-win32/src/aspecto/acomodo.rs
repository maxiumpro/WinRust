//! Layout: where everything goes. It fills WinRust's own `Lay`, so mouse, keyboard and menus keep working; what WinRust does not have (tabs, footer,
//! the search field in the bar) goes in `Extra`.
use super::{letra::{Cabe, Motor, Tipo}, pincel::con, procesos::{COL_CPU, COL_SOSPECHA}};
use crate::{app::*, data::Data, draw::*, model::*, ui::*};

pub const BARRA: f64 = 48.0;
pub const CABECERA: f64 = 104.0;
pub const PIE: f64 = 64.0;
pub const FILA: f64 = 35.0;
const SECCION: f64 = 50.0;
/// Lo que queda libre abajo de la última fila.
const COLA: f64 = 24.0;
/// Banda con el título y los botones de las páginas que conservan su dibujo.
const BANDA: f64 = 76.0;
pub const BOTON: f64 = 36.0;
/// Las columnas con ancho propio: CPU, Memoria, Disco, Red, GPU y Sospecha.
pub const ANCHAS: usize = 6;
/// Hasta dónde llega el contenido, pegado a la izquierda: en una ventana muy ancha los números se irían lejos de su nombre.
const ANCHO_MAX: f64 = 1800.0;
/// Lo menos que se le deja al nombre.
const NOMBRE_MIN: f64 = 190.0;

/// Lo que el ratón puede tocar y WinRust no tenía.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Zona {
    Mas,
    Lupa,
    Tema,
    Nucleos,
    Ubicacion,
    Fila,
    /// Rendimiento: las dos vistas del procesador, el tiempo de kernel y el pie.
    General,
    PorNucleo,
    Kernel,
    Copiar,
    Resumen,
    /// Página sin nada que tocar.
    Nada,
}

#[derive(Clone, Default)]
pub struct Extra {
    pub orilla: i32,
    /// Donde termina el contenido; la barra, los fondos y la barra de desplazar siguen hasta el final de la ventana.
    pub fin: i32,
    pub logo: R,
    pub mas: R,
    pub lupa: R,
    /// El campo de búsqueda abierto, con la lupa adentro.
    pub busca: Option<R>,
    pub tema: R,
    pub banda: Option<R>,
    pub pie: Option<R>,
    pub zonas: Vec<(R, Zona)>,
    /// Con poco ancho, las acciones del pie van sin su letrero.
    pub angosto: bool,
    pub tablero: Option<super::rendimiento::Tablero>,
}

#[cfg(test)]
impl Lay {
    pub fn vacio() -> Lay {
        let r = R::default;
        Lay {
            client: r(), nav: r(), nav_toggle: r(), nav_items: vec![], band: r(), title: r(), search: r(), search_cue: "", buttons: vec![], body: r(), header: r(), rows_area: r(), cols: vec![], col_x: vec![], vbar: r(),
            perf_list: r(), perf_items: vec![], perf_main: r(), perf_content_h: 0.0, perf_last_bottom: 0, setting_cards: vec![], run_panel: r(), run_label: r(), run_input: r(), run_ok: r(), run_cancel: r(), run_browse: r(), nuevo: None,
        }
    }
}

impl Default for R {
    fn default() -> R {
        R::new(0, 0, 0, 0)
    }
}

pub fn tipo_pestana(s: f64, activa: bool) -> Tipo {
    Tipo { familia: super::letra::Familia::Texto, px: (15.0 * s) as f32, peso: if activa { 600 } else { 400 }, aire: 0.0 }
}

pub fn letrero_supr() -> &'static str {
    t!("Del", "Del", es: "Supr", fr: "Suppr", de: "Entf")
}

/// Dónde termina el contenido de una ventana de ese ancho.
pub fn fin_de(w: i32, s: f64) -> i32 {
    w.min((ANCHO_MAX * s).round() as i32)
}

/// Las orillas de las columnas que se ven en Procesos, desde la izquierda, y el margen. `propios`: los anchos que puso el usuario (0: el de
/// fábrica). `cols`: cuáles se ven y en qué orden, como índices de `columns()`; el nombre siempre es la primera.
pub fn columnas(w: i32, s: f64, propios: &[f64], cols: &[usize]) -> (Vec<i32>, i32) {
    let w = fin_de(w, s);
    let ancho = f64::from(w) / s;
    let (orilla, col, riesgo) = if ancho <= 900.0 {
        (20.0, 88.0, 0.0)
    } else if ancho >= 1650.0 {
        (28.0, 152.0, 120.0)
    } else if ancho >= 1300.0 {
        (28.0, 128.0, 120.0)
    } else {
        (28.0, 104.0, 92.0)
    };
    // Estado se queda sin ancho: su texto va junto al nombre, que toma lo que sobra
    let mut a: Vec<f64> = cols.iter().skip(1).map(|&c| {
        let Some(i) = c.checked_sub(COL_CPU) else { return 0.0 };
        let fabrica = if c == COL_SOSPECHA { riesgo } else { col };
        propios.get(i).copied().filter(|v| *v > 0.0 && fabrica > 0.0).map_or(fabrica, |v| v.clamp(COL_MIN, COL_MAX))
    }).collect();
    let (suma, cabe) = (a.iter().sum::<f64>(), ancho - 2.0 * orilla - NOMBRE_MIN);
    if suma > cabe {
        a.iter_mut().for_each(|v| *v *= (cabe / suma).max(0.1));
    }
    let px = |v: f64| (v * s).round() as i32;
    let mut x = vec![w - px(orilla)];
    for v in a.iter().rev() {
        x.push(x.last().unwrap() - px(*v));
    }
    x.push(px(orilla));
    x.reverse();
    (x, px(orilla))
}

/// Alto de cada fila de Procesos: las secciones son más altas.
fn alto_de(r: &Row, s: f64) -> i32 {
    ((if r.header { SECCION } else { FILA }) * s).round() as i32
}

pub fn alto_total(rows: &[Row], s: f64) -> i32 {
    if rows.is_empty() { 0 } else { rows.iter().map(|r| alto_de(r, s)).sum::<i32>() + (COLA * s).round() as i32 }
}

/// (índice, arriba, abajo) de cada fila, desde el principio de la lista.
pub fn filas(rows: &[Row], s: f64) -> impl Iterator<Item = (usize, i32, i32)> {
    let mut y = 0;
    rows.iter().enumerate().map(move |(i, r)| {
        let t = y;
        y += alto_de(r, s);
        (i, t, y)
    })
}

/// Lo que ocupa la fila `i` para traerla a la vista; la primera de una sección, con su título.
pub fn tramo(rows: &[Row], s: f64, i: usize) -> (f64, f64) {
    let mut antes = 0;
    for (j, t, b) in filas(rows, s) {
        if j == i {
            return (f64::from(if i > 0 && rows[i - 1].header { antes } else { t }), f64::from(b));
        }
        antes = t;
    }
    (0.0, 0.0)
}

fn mueve(r: &mut R, dx: i32, dy: i32) {
    *r = R::new(r.l + dx, r.t + dy, r.r + dx, r.b + dy);
}

impl App {
    /// El acomodo de WinRust para el hueco que dejan la barra y la banda, corrido a su lugar; después, lo nuestro encima.
    pub(super) fn acomodo_nuevo(&self, g: &G, ui: &Ui, d: &Data, items: &[PerfItem], w: i32, h: i32) -> Lay {
        let s = g.s;
        let px = |v: f64| (v * s).round() as i32;
        let procesos = ui.page == Page::Processes;
        let nav = px(if ui.nav_open { NAV_W_OPEN } else { NAV_W });
        let arriba = px(BARRA) + if procesos { 0 } else { px(BANDA) };
        let dy = arriba - px(BAND_H);
        let mut l = self.compute_layout(g, ui, d, w + nav, h - dy);
        for r in [&mut l.body, &mut l.header, &mut l.rows_area, &mut l.vbar, &mut l.perf_list, &mut l.perf_main] {
            mueve(r, -nav, dy);
        }
        if ui.run {
            for r in [&mut l.run_panel, &mut l.run_label, &mut l.run_input, &mut l.run_ok, &mut l.run_cancel, &mut l.run_browse] {
                mueve(r, -nav, dy);
            }
        }
        l.perf_items.iter_mut().for_each(|r| mueve(r, -nav, dy));
        l.setting_cards.iter_mut().for_each(|c| mueve(&mut c.0, -nav, dy));
        l.col_x.iter_mut().for_each(|x| *x -= nav);
        l.perf_last_bottom += dy;
        let nada = R::default();
        (l.client, l.band, l.nav, l.nav_toggle, l.title, l.search) = (R::new(0, 0, w, h), R::new(0, 0, w, px(BARRA)), nada, nada, nada, nada);
        let antes = std::mem::take(&mut l.buttons);
        let mut x = Extra { orilla: px(if f64::from(w) / s <= 900.0 { 20.0 } else { 28.0 }), fin: fin_de(w, s), angosto: f64::from(w) / s <= 900.0, ..Default::default() };
        con(|t| {
            let Some(m) = &mut t.motor else { return };
            super::pestanas::acomoda(m, &mut l, &mut x, ui, s, w);
            if procesos {
                lista(&mut l, &mut x, d, s, w, h);
                pie(m, &mut l, &mut x, ui, s, antes);
            } else if !items.is_empty() {
                let sel = items.iter().position(|i| i.kind == ui.perf_sel).unwrap_or(0);
                super::rendimiento::acomoda(m, &mut l, &mut x, d, items, sel, s, w, h);
            } else {
                x.banda = Some(R::new(0, px(BARRA), w, arriba));
                l.col_x.iter_mut().for_each(|c| *c = (*c + px(8.0)).min(w)); // la primera columna, debajo del título
                botones(m, &mut l, &x, s, arriba, antes);
            }
        });
        l.nuevo = Some(Box::new(x));
        l
    }
}

fn lista(l: &mut Lay, x: &mut Extra, d: &Data, s: f64, w: i32, h: i32) {
    let px = |v: f64| (v * s).round() as i32;
    let (t, b) = (px(BARRA), h - px(PIE));
    l.header = R::new(0, t, w, t + px(CABECERA));
    l.rows_area = R::new(0, l.header.b, w, b);
    l.vbar = l.rows_area;
    (l.col_x, x.orilla) = columnas(w, s, &d.cfg.colw_new, &l.cols);
    x.pie = Some(R::new(0, b, w, h));
}

/// El programa elegido y lo que se puede hacer con él. Sin nada elegido no hay botones.
fn pie(m: &mut Motor, l: &mut Lay, x: &mut Extra, ui: &Ui, s: f64, antes: Vec<(R, Btn, &'static str, char)>) {
    let px = |v: f64| (v * s).round() as i32;
    let Some(p) = x.pie.filter(|_| ui.sel.is_some()) else { return };
    let medio = (p.t + p.b) / 2 + px(1.0); // la línea de arriba no cuenta
    let caja = |r: i32, ancho: i32, alto: f64| R::new(r - ancho, medio - px(alto / 2.0), r, medio - px(alto / 2.0) + px(alto));
    let mut r = x.fin - x.orilla;
    // «Finalizar tarea» o, para el Explorador, «Reiniciar»: lo decide el acomodo de WinRust
    if let Some(&(_, b, letrero, _)) = antes.iter().find(|b| matches!(b.1, Btn::EndTask | Btn::Restart)) {
        let atajo = if b == Btn::EndTask { m.mide(tipo_atajo(s), letrero_supr(), Cabe::Todo).0.round() as i32 + px(9.0) } else { 0 };
        let q = caja(r, m.mide(tipo_pestana(s, true), letrero, Cabe::Todo).0.round() as i32 + atajo + px(32.0), 38.0);
        l.buttons.push((q, b, letrero, ' '));
        r = q.l - px(22.0);
    }
    let q = caja(r, px(BOTON), BOTON);
    x.zonas.push((q, Zona::Fila));
    r = q.l - px(22.0);
    let mut accion = |letrero: &str| {
        let q = caja(r, px(17.0) + if x.angosto { 0 } else { m.mide(tipo_pestana(s, false), letrero, Cabe::Todo).0.round() as i32 + px(8.0) }, BOTON);
        r = q.l - px(22.0);
        q
    };
    let (ubicacion, nucleos, eficiencia) = (accion(letrero_accion(Zona::Ubicacion)), accion(letrero_accion(Zona::Nucleos)), accion(letrero_eficiencia()));
    x.zonas.extend([(ubicacion, Zona::Ubicacion), (nucleos, Zona::Nucleos)]);
    l.buttons.push((eficiencia, Btn::Efficiency, letrero_eficiencia(), ' '));
}

pub fn tipo_atajo(s: f64) -> Tipo {
    Tipo { px: (12.0 * s) as f32, ..tipo_pestana(s, false) }
}

pub fn letrero_eficiencia() -> &'static str {
    t!("Эффективность", "Efficiency", ar: "الكفاءة", es: "Eficiencia", pt: "Eficiência", fr: "Efficacité", de: "Effizienz", ja: "効率", zh: "效率", tw: "效率", tr: "Verimlilik", uk: "Ефективність")
}

pub fn letrero_accion(z: Zona) -> &'static str {
    match z {
        Zona::Ubicacion => t!("Расположение", "Location", ar: "الموقع", es: "Ubicación", pt: "Local", fr: "Emplacement", de: "Speicherort", ja: "場所", zh: "位置", tw: "位置", tr: "Konum", uk: "Розташування"),
        Zona::Nucleos => t!("Ядра", "Cores", ar: "الأنوية", es: "Núcleos", pt: "Núcleos", fr: "Cœurs", de: "Kerne", ja: "コア", zh: "核心", tw: "核心", tr: "Çekirdekler", uk: "Ядра"),
        _ => "",
    }
}

/// Los botones propios de las demás páginas, a la derecha de su título. Los que ya están en la barra no se repiten.
fn botones(m: &mut Motor, l: &mut Lay, x: &Extra, s: f64, abajo: i32, antes: Vec<(R, Btn, &'static str, char)>) {
    let px = |v: f64| (v * s).round() as i32;
    let (mut r, t) = (x.fin - x.orilla, abajo - px(54.0));
    for (_, b, letrero, glifo) in antes.into_iter().rev().filter(|b| !matches!(b.1, Btn::RunTask | Btn::More)) {
        let q = R::new(r - m.mide(tipo_pestana(s, true), letrero, Cabe::Todo).0.round() as i32 - px(32.0), t, r, t + px(36.0));
        r = q.l - px(8.0);
        l.buttons.push((q, b, letrero, glifo));
    }
}

/// El último acomodo, si ya se pintó algo con este aspecto.
pub fn extra(ui: &Ui) -> Option<(&Lay, &Extra)> {
    let l = ui.lay.as_ref()?;
    Some((l, l.nuevo.as_deref()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_columnas_a_cada_ancho_y_escala() {
        let todas: Vec<usize> = (0..columns(Page::Processes).len()).collect();
        let (x, o) = columnas(1100, 1.0, &[], &todas);
        assert_eq!((x, o), (vec![28, 460, 460, 564, 668, 772, 876, 980, 1072], 28));
        let (x, o) = columnas(870, 1.0, &[], &todas);
        assert_eq!((x[1], x[7], x[8], o), (410, 850, 850, 20), "angosta: sin Sospecha");
        assert_eq!(columnas(1700, 1.0, &[], &todas).0[1], 1700 - 28 - 120 - 5 * 152);
        // en una pantalla de 5120 las columnas se quedan junto al nombre
        let (x, _) = columnas(5120, 1.0, &[], &todas);
        assert_eq!((x[1], x[8]), (1800 - 28 - 120 - 5 * 152, 1800 - 28));
        assert_eq!(x, columnas(1800, 1.0, &[], &todas).0);
        assert_eq!(columnas(5120, 1.5, &[], &todas).0[8], 2700 - 42);
        for s in [1.0, 1.25, 1.5, 2.0] {
            for w in [860, 1000, 1100, 1300, 1700, 5120] {
                let propios = [400.0, 0.0, 300.0, 90.0, 900.0, 60.0];
                for p in [&propios[..], &[]] {
                    let (x, o) = columnas((f64::from(w) * s) as i32, s, p, &todas);
                    assert_eq!(x.len(), columns(Page::Processes).len() + 1);
                    assert!(x.windows(2).all(|q| q[0] <= q[1]));
                    assert!(f64::from(x[1] - o) >= (NOMBRE_MIN - 4.0) * s, "el nombre siempre tiene lugar: {w} {s} {x:?}");
                }
            }
        }
    }

    #[test]
    fn las_columnas_escondidas_y_movidas() {
        // red primero, Estado en medio y sin memoria: el nombre toma su lugar, y Estado no ocupa donde esté
        let (x, _) = columnas(1100, 1.0, &[], &[0, 5, 1, 2, 7]);
        assert_eq!(x, [28, 1072 - 92 - 2 * 104, 1072 - 92 - 104, 1072 - 92 - 104, 1072 - 92, 1072]);
        assert_eq!(columnas(1100, 1.0, &[], &[0]).0, [28, 1072], "solo el nombre");
        let propios = [0.0, 200.0, 0.0, 0.0, 0.0, 0.0];
        assert_eq!(columnas(1100, 1.0, &propios, &[0, 3, 2]).0, [28, 1072 - 104 - 200, 1072 - 104, 1072], "el ancho sigue a su columna");
    }

    #[test]
    fn las_filas_van_seguidas_y_la_primera_trae_su_titulo() {
        let h = || Row { header: true, ..Default::default() };
        let r = Row::default;
        let v = vec![h(), r(), r(), h(), r()];
        assert_eq!(filas(&v, 1.0).map(|f| (f.1, f.2)).collect::<Vec<_>>(), [(0, 50), (50, 85), (85, 120), (120, 170), (170, 205)]);
        assert_eq!(alto_total(&v, 1.0), 229);
        assert_eq!((tramo(&v, 1.0, 1), tramo(&v, 1.0, 2), tramo(&v, 1.0, 4)), ((0.0, 85.0), (85.0, 120.0), (120.0, 205.0)));
        assert_eq!(alto_total(&[], 1.0), 0);
    }
}
