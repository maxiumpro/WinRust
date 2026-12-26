//! The Performance page layout: the list of devices and, for the open one, its big number, its drawing, the graph, the figures and the facts.
//! What does not fit scrolls. In a very wide window only the graph uses the full width.
use super::{acomodo::{BARRA, Extra, PIE, Zona}, ficha::{Ficha, Renglon, ficha, renglones}, letra::{Cabe, Motor, medio}, objetos::Objeto, pincel::{fuente, titulo}};
use crate::{app::*, data::Data, draw::*, ui::*};

const TITULO: f64 = 236.0;
const FAJA_MIN: f64 = 292.0;
const MARGEN: f64 = 32.0;

/// Lo de Rendimiento en `Extra`. Todo sin desplazar: al pintar y al tocar se le resta lo desplazado.
#[derive(Clone)]
pub struct Tablero {
    pub lista: Vec<Renglon>,
    /// Con la ventana angosta la lista va sin gráfica chica; con muchos equipos, en un solo renglón cada uno.
    pub con_curva: bool,
    pub un_renglon: bool,
    pub ficha: Ficha,
    /// Dónde empieza el texto.
    pub izq: i32,
    /// Alto de la letra del número grande y de su unidad, en pixeles lógicos.
    pub letra: (f64, f64),
    /// Su línea base, desde arriba de la página, también en pixeles lógicos.
    pub base: f64,
    /// Esquina del lienzo del dibujo y pixeles por unidad.
    pub objeto: (i32, i32, f32),
    pub faja: R,
    pub modos: R,
    pub grafica: R,
    /// La segunda gráfica y su letrero.
    pub otra: Option<(R, R)>,
    pub eje: i32,
    pub chicas: Vec<R>,
    pub composicion: Option<R>,
    /// Esquina de cada cifra.
    pub cifras: Vec<(i32, i32)>,
    pub datos: Vec<R>,
    /// Uso general, Por núcleo y Kernel, solo en el procesador.
    pub botones: Vec<(R, Zona)>,
}

pub fn letrero(z: Zona) -> &'static str {
    match z {
        Zona::General => t!("Общая загрузка", "Overall", ar: "الإجمالي", es: "Uso general", pt: "Uso geral", fr: "Global", de: "Gesamt", uk: "Загалом"),
        Zona::PorNucleo => t!("По ядрам", "By core", ar: "حسب النواة", es: "Por núcleo", pt: "Por núcleo", fr: "Par cœur", de: "Pro Kern", uk: "За ядрами"),
        Zona::Kernel => t!("Ядро ОС", "Kernel", ar: "النواة", es: "Kernel", pt: "Kernel", fr: "Noyau", de: "Kernel", uk: "Ядро ОС"),
        Zona::Copiar => t!("Копировать", "Copy", ar: "نسخ", es: "Copiar", pt: "Copiar", fr: "Copier", de: "Kopieren", ja: "コピー", zh: "复制", tw: "複製", tr: "Kopyala", uk: "Копіювати"),
        _ => "",
    }
}

/// «Solo la gráfica», o cómo volver.
pub fn letrero_resumen(resumen: bool) -> &'static str {
    if resumen {
        t!("Показать всё", "Show everything", ar: "إظهار الكل", es: "Ver todo", pt: "Ver tudo", fr: "Tout afficher", de: "Alles anzeigen", uk: "Показати все")
    } else {
        t!("Только график", "Graph only", ar: "الرسم البياني فقط", es: "Solo la gráfica", pt: "Só o gráfico", fr: "Graphique seul", de: "Nur Diagramm", uk: "Лише графік")
    }
}

/// Alto de cada renglón de la lista: 50, o menos para que quepan todos; por debajo de 28 ya no se lee y se desplaza.
fn alto_renglon(n: i32, cabe: i32, s: f64) -> i32 {
    let px = |v: f64| (v * s).round() as i32;
    (cabe / n.max(1)).clamp(px(28.0), px(50.0))
}

/// Columnas y ancho de cada dato en `ancho`: de 236 para arriba, separadas 36.
fn columnas_de_datos(ancho: i32, s: f64) -> (i32, f64) {
    let (sep, min) = (36.0 * s, 236.0 * s);
    let n = ((f64::from(ancho) + sep) / (min + sep)).floor().max(1.0);
    (n as i32, (f64::from(ancho) - sep * (n - 1.0)) / n)
}

pub fn acomoda(m: &mut Motor, l: &mut Lay, x: &mut Extra, d: &Data, items: &[PerfItem], sel: usize, s: f64, w: i32, h: i32) {
    let px = |v: f64| (v * s).round() as i32;
    let resumen = d.cfg.summary;
    let (arriba, abajo) = (px(BARRA), h - px(PIE));
    let angosta = f64::from(w) / s <= 900.0;
    let ancho_lista = if resumen { 0 } else { px(if angosta { 216.0 } else { 308.0 }) };
    l.body = R::new(0, arriba, w, abajo);
    x.pie = Some(R::new(0, abajo, w, h));
    l.perf_list = R::new(0, arriba, ancho_lista, abajo);
    l.perf_main = R::new(ancho_lista, arriba, w, abajo);
    l.vbar = l.perf_main;

    // ---- lista
    let n = items.len() as i32;
    let alto = alto_renglon(n, l.perf_list.h() - px(16.0), s);
    let baja = if resumen { 0 } else { super::vista::lista_desplazada().clamp(0, (n * alto + px(16.0) - l.perf_list.h()).max(0)) };
    l.perf_items = if resumen { vec![] } else { (0..n).map(|i| arriba + px(8.0) + i * alto - baja).map(|t| R::new(px(16.0), t, ancho_lista - px(12.0), t + alto)).collect() };

    // ---- arriba: nombre, número y dibujo
    let Some(abierto) = items.get(sel) else { return };
    let f = ficha(d, abierto);
    let (izq, der) = (ancho_lista + px(MARGEN), x.fin - px(MARGEN));
    let red = f.objeto == Objeto::Red;
    let k = if red { 400.0 / 380.0 * s } else { (330.0 * s).min(0.46 * f64::from(x.fin - ancho_lista)) / 380.0 };
    let (ox, oy) = if red {
        // el cable pasa entre las pestañas y la lupa, que es lo primero a su derecha
        let ox = f64::from(x.fin) - 562.0 * s;
        (ox.min(f64::from(x.lupa.l) - 8.0 * s - 236.0 * k), 34.0 * s)
    } else {
        (f64::from(x.fin) - 36.0 * s - 380.0 * k, 42.0 * s)
    };
    let mut letra = if red { (92.0, 34.0) } else { (if angosta { 84.0 } else { 112.0 }, 44.0) };
    let libre = ox + k * match f.objeto { Objeto::Red => 176.0, Objeto::Cpu { .. } => 30.0, Objeto::Hdd { .. } => 90.0, Objeto::Usb { .. } => 112.0, _ => 4.0 } - f64::from(izq) - 12.0 * s;
    let mide = |m: &mut Motor, (g, u): (f64, f64)| f64::from(m.mide(titulo(s, g, -0.045), &f.gran.0, Cabe::Todo).0 + m.mide(titulo(s, u, 0.0), &f.gran.1, Cabe::Todo).0) + 6.0 * s;
    let base = match (red, angosta) {
        (false, false) => 188.0,
        (false, true) => 167.0,
        (true, false) => 182.0,
        (true, true) => 172.0,
    };
    let ocupa = mide(m, letra);
    if ocupa > libre {
        let q = (libre / ocupa).max(0.25);
        letra = (medio(letra.0 * q, s), medio(letra.1 * q, s));
    }

    // ---- cifras y datos, que dicen cuánto queda para la gráfica
    let (chico, valor, unidad) = (fuente(s, 13.0, 400), titulo(s, 25.0, -0.01), titulo(s, 15.0, 0.0));
    let (mut cifras, mut cx, mut cy) = (vec![], izq, 0);
    if !resumen {
        let mut anchos = vec![];
        for (nombre, numero, u) in &f.cifras {
            anchos.push(m.mide(chico, nombre, Cabe::Todo).0.max(m.mide(valor, numero, Cabe::Todo).0 + if u.is_empty() { 0.0 } else { m.mide(unidad, u, Cabe::Todo).0 + (3.0 * s) as f32 }).ceil() as i32);
        }
        // si por poco no caben en un renglón, se juntan
        let justo = (der - izq - anchos.iter().sum::<i32>()) / (anchos.len() as i32 - 1).max(1);
        let sep = if justo >= px(20.0) { justo.min(px(36.0)) } else { px(36.0) };
        for a in anchos {
            if cx > izq && cx + a > der {
                (cx, cy) = (izq, cy + px(65.5));
            }
            cifras.push((cx, cy));
            cx += a + sep;
        }
    }
    let alto_cifras = if cifras.is_empty() { 0 } else { px(18.0) + cy + px(53.5) };
    let (nc, ancho_dato) = columnas_de_datos(der - izq, s);
    let cuantos = if resumen { 0 } else { f.datos.len() as i32 };
    let alto_datos = if cuantos == 0 { if resumen { 0 } else { px(20.0) } } else { px(12.0 + 20.0) + (cuantos + nc - 1) / nc * px(28.0) };

    // ---- la faja con la gráfica
    let tf = arriba + px(TITULO);
    let faja = R::new(ancho_lista, tf, w, tf + px(FAJA_MIN).max(l.perf_main.h() - px(TITULO) - alto_cifras - alto_datos));
    let ancha = (izq, w - px(MARGEN)); // la gráfica sí usa todo el ancho
    let modos = R::new(ancha.0, faja.t + px(12.0), ancha.1, faja.t + px(42.0));
    let Some(it) = items.get(sel) else { return };
    let (con_chicas, con_barra) = (it.layout == GLayout::Grid && it.graphs.len() > 1, it.kind == PerfKind::Mem);
    let fin = faja.b - px(14.0 + 26.0) - if con_chicas { px(96.0) } else { 0 } - if con_barra { px(46.0) } else { 0 };
    let mut grafica = R::new(ancha.0, modos.b + px(10.0), ancha.1, fin);
    let mut otra = None;
    if it.layout == GLayout::Stack && it.graphs.len() > 1 {
        let queda = grafica.h() - px(42.0);
        let corte = grafica.t + (f64::from(queda) * 1.7 / 2.7).round() as i32;
        otra = Some((R::new(ancha.0, corte + px(8.0), ancha.1, corte + px(38.0)), R::new(ancha.0, corte + px(42.0), ancha.1, fin)));
        grafica.b = corte;
    }
    let bajo_eje = fin + px(26.0);
    let chicas = if con_chicas {
        let n = it.graphs.len() as i32 - 1;
        let a = f64::from(ancha.1 - ancha.0 - (n - 1) * px(18.0)) / f64::from(n);
        (0..n).map(|i| (f64::from(ancha.0) + f64::from(i) * (a + 18.0 * s), a)).map(|(x, a)| R::new(x.round() as i32, bajo_eje + px(10.0), (x + a).round() as i32, bajo_eje + px(96.0))).collect()
    } else {
        vec![]
    };
    let composicion = con_barra.then(|| R::new(ancha.0, bajo_eje + px(12.0), ancha.1, bajo_eje + px(46.0)));

    let mut botones = vec![];
    if it.kind == PerfKind::Cpu {
        let mut bx = izq as f32;
        for (z, si) in [(Zona::General, it.layout != GLayout::Tiles), (Zona::PorNucleo, it.layout == GLayout::Tiles), (Zona::Kernel, false)] {
            let a = m.mide(fuente(s, 15.0, if si { 600 } else { 400 }), letrero(z), Cabe::Todo).0 + if z == Zona::Kernel { (43.0 * s) as f32 } else { 0.0 };
            botones.push((R::new(bx.round() as i32, modos.t, (bx + a).round() as i32, modos.b), z));
            bx += a + (20.0 * s) as f32;
        }
    }

    let tc = faja.b + px(18.0);
    cifras.iter_mut().for_each(|c| c.1 += tc);
    let td = faja.b + alto_cifras + px(12.0);
    let datos = (0..cuantos)
        .map(|i| {
            let x = f64::from(izq) + f64::from(i % nc) * (ancho_dato + 36.0 * s);
            let y = td + i / nc * px(28.0);
            R::new(x.round() as i32, y, (x + ancho_dato).round() as i32, y + px(28.0))
        })
        .collect();
    let alto_total = faja.b + alto_cifras + alto_datos - arriba;
    l.perf_content_h = f64::from(alto_total);
    l.perf_last_bottom = arriba + alto_total;
    x.tablero = Some(Tablero {
        lista: renglones(d, items), con_curva: !angosta, un_renglon: alto < px(40.0), ficha: f, izq, letra, base, objeto: (ox.round() as i32, oy.round() as i32, k as f32), faja, modos, grafica, otra, eje: fin, chicas, composicion, cifras, datos, botones,
    });

    // ---- pie
    let medio = (abajo + h) / 2;
    let mut zx = x.orilla;
    let mut zona = |z, t: &str, extra: f64| {
        let a = m.mide(fuente(s, 15.0, 400), t, Cabe::Todo).0.round() as i32 + px(extra);
        x.zonas.push((R::new(zx, medio - px(18.0), zx + a, medio + px(18.0)), z));
        zx += a + px(22.0);
    };
    zona(Zona::Copiar, letrero(Zona::Copiar), 25.0);
    zona(Zona::Resumen, letrero_resumen(resumen), 0.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_datos_se_reparten_en_columnas() {
        assert_eq!(columnas_de_datos(728, 1.0), (2, 346.0));
        assert_eq!(columnas_de_datos(1428, 1.0).0, 5);
        assert_eq!(columnas_de_datos(200, 1.0).0, 1, "por angosta que esté");
        for s in [1.0, 1.25, 1.5] {
            assert_eq!(columnas_de_datos((728.0 * s) as i32, s).0, 2);
        }
    }

    #[test]
    fn la_lista_se_aprieta_antes_de_desplazarse() {
        assert_eq!(alto_renglon(14, 848, 1.0), 50);
        assert_eq!(alto_renglon(14, 437, 1.0), 31);
        assert_eq!(alto_renglon(40, 437, 1.0), 28);
        assert_eq!(alto_renglon(0, 437, 1.0), 50);
    }

    /// En cualquier ventana, equipo y escala: lo de arriba y lo de abajo dentro del contenido, la gráfica a todo lo ancho y nada encimado.
    #[test]
    fn todo_en_su_lugar_en_cualquier_ventana() {
        let mut m = Motor::nuevo().expect("DirectWrite");
        let mut d = Data::new(crate::store::Settings::default());
        d.refresh();
        for resumen in [false, true] {
            d.cfg.summary = resumen;
            let items = perf_items_for(&d, None);
            for s in [1.0, 1.25, 1.5] {
                for (w, h) in [(860, 521), (870, 565), (1100, 976), (1700, 1000), (5120, 1440)] {
                    let (w, h) = ((f64::from(w) * s) as i32, (f64::from(h) * s) as i32);
                    for sel in 0..items.len() {
                        let fin = super::super::acomodo::fin_de(w, s);
                        let mut x = Extra { orilla: 28, fin, lupa: R::new(w - (304.0 * s) as i32, 6, w - (268.0 * s) as i32, 42), ..Default::default() };
                        let mut l = Lay::vacio();
                        acomoda(&mut m, &mut l, &mut x, &d, &items, sel, s, w, h);
                        let t = x.tablero.unwrap();
                        let que = format!("{w}x{h} a {s}, equipo {sel}, resumen {resumen}");
                        assert_eq!((t.faja.l, t.faja.r), (l.perf_main.l, w), "{que}");
                        assert!(t.grafica.r > w - (40.0 * s) as i32 && t.grafica.h() >= (55.0 * s) as i32, "{que}: {:?}", t.grafica.h());
                        let der = fin - (MARGEN * s).round() as i32;
                        assert!(t.datos.iter().all(|r| r.r <= der + 1) && t.objeto.0 > t.izq, "{que}");
                        assert!(t.datos.windows(2).all(|p| p[1].t > p[0].t || p[1].l >= p[0].r), "{que}");
                        assert!(t.cifras.windows(2).all(|p| p[1].1 > p[0].1 || p[1].0 > p[0].0), "{que}");
                        assert!(resumen || l.perf_content_h >= f64::from(l.perf_main.h() - 2), "{que}: llena la ventana");
                        assert_eq!(l.perf_items.len(), if resumen { 0 } else { items.len() });
                    }
                }
            }
        }
    }
}
