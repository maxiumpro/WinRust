//! The Performance page, painted.
use super::{acomodo::*, barra::centrada, colores::paletas, faja::faja, grafica::{Curva, dentro}, iconos::Icono, letra::Cabe, objetos::{Dibujo, Objeto}, pincel::Pincel, rendimiento::{Tablero, letrero, letrero_resumen}, trazo::cruce};
use crate::{app::*, data::*, draw::*, ui::*};
use std::collections::VecDeque;

/// La lista y el equipo abierto.
pub fn pinta(q: &mut Pincel, ui: &Ui, d: &Data, l: &Lay, x: &Extra, items: &[PerfItem]) {
    let Some(t) = &x.tablero else { return };
    let todo = q.l.corte;
    if let Some(c) = dentro(l.perf_list, todo) {
        q.l.corte = c;
        lista(q, ui, l, t, items);
    }
    if let Some(c) = dentro(l.perf_main, todo) {
        q.l.corte = c;
        let baja = ui.scroll.round() as i32;
        encabezado(q, l, t, baja);
        if let Some(it) = items.iter().find(|i| i.kind == ui.perf_sel).or(items.first()) {
            faja(q, ui, d, t, it, baja);
        }
        numeros(q, t, baja);
        if let Some((t, b)) = pulgar_de(l.perf_main, l.perf_content_h, ui.scroll, q.s) {
            super::procesos::pinta_pulgar(q, l.perf_main.r, t, b, ui.drag.is_some() || ui.hit == Hit::VBar);
        }
    }
    q.l.corte = todo;
}

/// El cable de red entra por arriba de la ventana: su parte de la barra, antes que los letreros.
pub fn cable(q: &mut Pincel, ui: &Ui, l: &Lay, x: &Extra) {
    if let Some(t) = x.tablero.as_ref().filter(|t| t.ficha.objeto == Objeto::Red && ui.scroll < 1.0) {
        let todo = q.l.corte;
        q.l.corte = cruce(todo, l.band);
        objeto(q, t, 0);
        q.l.corte = todo;
    }
}

impl App {
    pub(super) fn dibuja_pie_rendimiento(&self, q: &mut Pincel, ui: &Ui, d: &Data, x: &Extra) {
        let Some(b) = x.pie else { return };
        let p = q.p;
        super::pie::fondo(q, b);
        let base = centrada(b.t, b.b, 15.0, q.s);
        let t = q.texto(15.0, 400);
        for (r, z) in x.zonas.iter().filter(|z| matches!(z.1, Zona::Copiar | Zona::Resumen)) {
            let (texto, dx) = if *z == Zona::Copiar { (letrero(*z), q.px(25.0)) } else { (letrero_resumen(d.cfg.summary), 0) };
            if *z == Zona::Copiar {
                q.icono(R::new(r.l, r.t, r.l + q.px(17.0), r.b), Icono::Copiar, 17.0, p.tinta);
            }
            super::pie::letrero_vivo(q, (r.l + dx) as f32, base, texto, ui.hit == Hit::Nuevo(*z));
        }
        let derecha = cada_cuanto(d.cfg.speed);
        let izq = x.zonas.iter().filter(|z| z.1 == Zona::Resumen).map(|z| z.0.r).max().unwrap_or(0) + q.px(22.0);
        let w = q.ancho(t, derecha).min((x.fin - x.orilla - izq) as f32);
        q.corto((x.fin - x.orilla) as f32 - w, base, w, t, derecha, p.media);
    }
}

fn cada_cuanto(velocidad: u8) -> &'static str {
    match velocidad {
        0 => t!("Обновление дважды в секунду", "Updates twice a second", ar: "يتم التحديث مرتين في الثانية", es: "Actualiza dos veces por segundo", de: "Aktualisierung zweimal pro Sekunde"),
        2 => t!("Обновление каждые 4 секунды", "Updates every 4 seconds", ar: "يتم التحديث كل 4 ثوانٍ", es: "Actualiza cada 4 segundos", de: "Aktualisierung alle 4 Sekunden"),
        3 => t!("Обновление приостановлено", "Updates are paused", ar: "التحديث متوقف مؤقتًا", es: "Actualización en pausa", de: "Aktualisierung angehalten"),
        _ => t!("Обновление каждую секунду", "Updates every second", ar: "يتم التحديث كل ثانية", es: "Actualiza cada segundo", de: "Aktualisierung jede Sekunde"),
    }
}

/// Dónde va el pulgar para ese contenido, si no cabe.
pub fn pulgar_de(vista: R, alto: f64, scroll: f64, s: f64) -> Option<(i32, i32)> {
    let area = f64::from(vista.h());
    if alto <= area + 0.5 || area <= 0.0 {
        return None;
    }
    let largo = (area / alto * area).max(24.0 * s).min(area);
    let t = f64::from(vista.t) + scroll / (alto - area) * (area - largo);
    Some((t as i32, (t + largo) as i32))
}

pub fn sube(r: R, n: i32) -> R {
    R::new(r.l, r.t - n, r.r, r.b - n)
}

/// Un número con su unidad en gris, que termina en `x`.
fn valor(q: &mut Pincel, x: f32, base: i32, numero: &str, unidad: &str, media: Rgb) {
    let izq = q.a_la_derecha(x, base, q.texto(12.0, 400), unidad, media);
    q.a_la_derecha(izq - q.s as f32, base, q.texto(14.0, 400), numero, q.p.tinta);
}

fn lista(q: &mut Pincel, ui: &Ui, l: &Lay, t: &Tablero, items: &[PerfItem]) {
    let p = q.p;
    let colores = paletas(ui.th.dark);
    for (i, (r, e)) in l.perf_items.iter().zip(&t.lista).enumerate() {
        if dentro(*r, q.l.corte).is_none() {
            continue;
        }
        let abierto = items[i].kind == ui.perf_sel;
        let sobre = ui.hit == Hit::PerfItem(i);
        if abierto || sobre {
            q.l.redondo(*r, (10.0 * q.s) as f32, if abierto { p.campo2 } else { p.roce });
        }
        let media = if abierto || sobre { p.media3 } else { p.media };
        let medio = (r.t + r.b) / 2;
        let x = r.l + q.px(if e.adentro { 30.0 } else { 12.0 });
        q.l.redondo(R::new(x, medio - q.px(5.0), x + q.px(10.0), medio - q.px(5.0) + q.px(10.0)), (3.0 * q.s) as f32, colores[e.tono as usize].vivo);
        let der = r.r - q.px(12.0);
        valor(q, der as f32, centrada(r.t, r.b, 14.0, q.s), &e.numero, e.unidad, media);
        let ancho_valor = if t.con_curva { q.px(66.0) } else { (q.ancho(q.texto(14.0, 400), &e.numero) + q.ancho(q.texto(12.0, 400), e.unidad)).ceil() as i32 };
        let mut fin = der - ancho_valor - q.px(11.0);
        if t.con_curva {
            let c = R::new(fin - q.px(44.0), medio - q.px(10.0), fin, medio + q.px(10.0));
            if let Some((datos, ymax)) = serie(&items[i]) {
                Curva::nueva(c, datos, ymax).linea(&mut q.l, (1.3 * q.s) as f32, p.tinta, 0.75, None);
            }
            fin = c.l - q.px(11.0);
        }
        let xt = (x + q.px(21.0)) as f32;
        let ancho = fin as f32 - xt;
        let nombre = q.texto(15.0, if abierto { 600 } else { 400 });
        if t.un_renglon {
            q.corto(xt, centrada(r.t, r.b, 15.0, q.s), ancho, nombre, &e.nombre, p.tinta);
        } else {
            q.corto(xt, medio - q.px(3.0), ancho, nombre, &e.nombre, p.tinta);
            q.corto(xt, medio + q.px(14.0), ancho, q.texto(13.0, 400), &e.detalle, media);
        }
    }
}

/// La serie que resume a un equipo en la lista.
fn serie<'a>(it: &PerfItem<'a>) -> Option<(&'a VecDeque<f32>, f32)> {
    let datos = it.thumb.as_ref().and_then(|t| t.first()).or_else(|| it.graphs.first()?.series.first())?.0;
    Some((datos, it.graphs.first()?.ymax))
}

fn objeto(q: &mut Pincel, t: &Tablero, baja: i32) {
    let (x, y, k) = t.objeto;
    let (im, dx, dy) = Dibujo::trae(q.dibujo, &t.ficha.objeto, &q.p, k, q.motor);
    q.l.imagen(x + dx, y + dy - baja, im);
}

fn encabezado(q: &mut Pincel, l: &Lay, t: &Tablero, baja: i32) {
    let (p, f) = (q.p, &t.ficha);
    let y = l.perf_main.t - baja;
    if y + q.px(300.0) < q.l.corte.t {
        return;
    }
    objeto(q, t, baja);
    let x = t.izq as f32;
    // el nombre y el aparato, sin meterse debajo del dibujo
    let (aire, izq) = if f.objeto == Objeto::Red { (3.0, 174.0) } else { (12.0, 0.0) };
    let libre = (t.objeto.0 as f32 + t.objeto.2 * izq - x - q.px(aire) as f32).max(q.px(120.0) as f32);
    let w = q.corto(x, y + q.px(47.0), libre, q.titulo(34.0, -0.015), &f.nombre, p.tinta);
    if !f.letras.is_empty() {
        let aire = q.px(9.0) as f32;
        let ligera = super::letra::Tipo { peso: 400, ..q.titulo(34.0, -0.015) };
        q.corto(x + w + aire, y + q.px(47.0), libre - w - aire, ligera, &f.letras, p.media);
    }
    let (chica, renglones) = (q.texto(15.0, 400), Cabe::Renglones(libre as i32));
    let alto = q.motor.mide(chica, &f.aparato, renglones).1;
    if q.ancho(chica, &f.aparato) > libre && alto < q.px(44.0) as f32 {
        let abajo = y + q.px(70.0);
        q.motor.escribe(&mut q.l, x, abajo, chica, &f.aparato, p.media, renglones); // en dos renglones
    } else {
        q.corto(x, y + q.px(70.0), libre, chica, &f.aparato, p.media);
    }
    let base = y + q.px(t.base);
    let w = q.escribe(x - q.px(5.0) as f32, base, q.titulo(t.letra.0, -0.045), &f.gran.0, p.tinta);
    q.escribe(x + w + q.px(1.0) as f32, base, q.titulo(t.letra.1, 0.0), &f.gran.1, p.tinta);
}

fn numeros(q: &mut Pincel, t: &Tablero, baja: i32) {
    let p = q.p;
    for ((x, y), (nombre, numero, unidad)) in t.cifras.iter().zip(&t.ficha.cifras) {
        let y = y - baja;
        if y > q.l.corte.b || y + q.px(50.0) < q.l.corte.t {
            continue;
        }
        let x = *x as f32;
        q.escribe(x, y + q.px(14.0), q.texto(13.0, 400), nombre, p.media);
        let w = q.escribe(x, y + q.px(44.0), q.titulo(25.0, -0.01), numero, p.tinta);
        q.escribe(x + w + q.px(3.0) as f32, y + q.px(44.0), q.titulo(15.0, 0.0), unidad, p.tinta);
    }
    let f = q.texto(14.0, 400);
    for (r, (nombre, valor)) in t.datos.iter().zip(&t.ficha.datos) {
        let r = sube(*r, baja);
        if dentro(r, q.l.corte).is_none() {
            continue;
        }
        q.l.rect(R::new(r.l, r.t, r.r, r.t + 1.max(q.s.floor() as i32)), p.linea);
        let base = r.t + q.px(19.0);
        let w = q.corto(r.l as f32, base, r.w() as f32 * 0.7, f, nombre, p.media);
        let libre = r.w() as f32 - w - q.px(12.0) as f32;
        if q.ancho(f, valor) <= libre {
            q.a_la_derecha(r.r as f32, base, f, valor, p.tinta);
        } else {
            let mw = q.motor.mide(f, valor, Cabe::Corta(libre as i32)).0.min(libre);
            q.corto(r.r as f32 - mw, base, libre, f, valor, p.tinta);
        }
    }
}

/// Qué zona hay en ese punto del tablero, ya desplazado.
pub fn zona_en(t: &Tablero, x: i32, y: i32) -> Option<Zona> {
    if t.grafica.contains(x, y) || t.otra.is_some_and(|o| o.1.contains(x, y)) {
        return None; // doble clic aquí: solo la gráfica
    }
    Some(t.botones.iter().find(|b| b.0.contains(x, y)).map_or(Zona::Nada, |b| b.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Acomoda y pinta la página entera por franjas, sin desplazar y hasta abajo.
    fn pinta_entero(d: &Data, items: &[PerfItem], sel: usize, abierto: PerfKind, (w, h, s): (i32, i32, f64), oscuro: bool) {
        use super::super::{acomodo::{fin_de, Extra}, colores::{Tono, paleta}, objetos::BLANCO, pincel, rendimiento::acomoda};
        pincel::abrir(0, w, 140).expect("DirectWrite");
        let mut l = Lay::vacio();
        let mut x = Extra { orilla: 28, fin: fin_de(w, s), lupa: R::new(w - (304.0 * s) as i32, 6, w - (268.0 * s) as i32, 42), ..Default::default() };
        pincel::con(|t| acomoda(t.motor.as_mut().unwrap(), &mut l, &mut x, d, items, sel, s, w, h));
        l.band = R::new(0, 0, w, l.perf_main.t);
        let mut ui = Ui {
            page: crate::model::Page::Performance, nav_open: false, last_style: winrust_common::style::style(), th: super::super::colores::tema(&paleta(Tono::Cpu, oscuro), oscuro), rows: vec![], sel: None, hold: None, hover_list: false, expanded: Default::default(), sorts: Default::default(),
            search: String::new(), hit: Hit::PerfItem(sel / 2), mouse: (0, 0), scroll: 0.0, drag: None, perf_sel: abierto, toast: None, tip: None, lay: None, last_click: None, col_drag: None, head_drag: None, run: false,
        };
        for abajo in [false, true] {
            ui.scroll = if abajo { (l.perf_content_h - f64::from(l.perf_main.h())).max(0.0) } else { 0.0 };
            for t in (0..h).step_by(140) {
                pincel::franja(t);
                pincel::pintar(R::new(0, t, w, t + 140), paleta(Tono::Cpu, ui.th.dark), ui.th.dark, s, |q| {
                    q.l.rect(q.l.corte, BLANCO);
                    pinta(q, &ui, d, &l, &x, items);
                    cable(q, &ui, &l, &x);
                });
            }
        }
        pincel::cerrar();
    }

    /// Con cualquier dato, tamaño y escala: se pinta todo sin caerse, y armado por franjas.
    #[test]
    fn se_pinta_con_cualquier_dato_y_tamano() {
        let mut d = Data::new(crate::store::Settings::default());
        d.refresh();
        let real = (d.mem_total, d.mem_used);
        let mut semilla = 7u32;
        let mut azar = move || {
            semilla = semilla.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (semilla >> 8) as f32 / (1 << 24) as f32
        };
        for vuelta in 0..10usize {
            let (w, h, s) = [(1100, 976, 1.0), (860, 521, 1.0), (1375, 1125, 1.25), (1290, 780, 1.5), (300, 200, 1.0), (2600, 700, 1.0), (40, 30, 1.0), (1650, 1350, 1.5), (870, 565, 1.0), (1720, 1130, 2.0)][vuelta];
            // la memoria, en sus orillas: casi nada modificado, nada libre, todo en uso o nada reportado
            (d.mem_total, d.mem_used) = [real, (real.0, real.0), (0, 0), (real.0, 1)][vuelta % 4];
            (d.sample.mem_modified, d.sample.mem_standby, d.sample.mem_free) = [(90 << 20, 6 << 30, 1), (0, 0, 0), (1, 1, 1), (1 << 40, 1 << 40, 0)][vuelta % 4];
            let n = [60, 0, 1, 2, 60][vuelta % 5];
            for q in [&mut d.series.cpu, &mut d.series.kernel, &mut d.series.mem] {
                *q = (0..n).map(|_| azar() * [100.0, 0.0, 250.0][vuelta % 3]).collect();
            }
            d.cfg.summary = vuelta % 4 == 1;
            d.cfg.cpu_graph = (vuelta % 2) as u8;
            d.cfg.kernel_times = vuelta % 3 == 0;
            let cuantos = perf_items_for(&d, None).len();
            for i in 0..=cuantos {
                // y uno que ya no está: queda el primero
                let (sel, i) = if i == cuantos { (PerfKind::Disk(99), 0) } else { (perf_items_for(&d, None)[i].kind, i) };
                let items = perf_items_for(&d, Some(sel));
                pinta_entero(&d, &items, i, sel, (w, h, s), vuelta % 2 == 0);
            }
        }
        super::super::pincel::soltar();
    }

    /// La ventana se enseña antes de la primera lectura: sin datos, sin equipos o sin gráficas se pinta lo que haya y nada se cae.
    #[test]
    fn sin_lecturas_sin_equipos_y_sin_graficas_no_se_cae() {
        let nueva = Data::new(crate::store::Settings::default());
        assert!(nueva.ticks == 0 && nueva.series.cpu.is_empty());
        let mut equipos = super::super::ficha::tests::equipo(); // sus series están vacías
        equipos.ticks = 0;
        let mut grupo = super::super::ficha::tests::equipo();
        grupo.pools = vec![PoolState { letters: "H:".into(), members: vec![1, 4, 99], ..Default::default() }, PoolState::default()];
        for mut d in [nueva, equipos, grupo] {
            for modo in 0..4 {
                (d.cfg.cpu_graph, d.cfg.summary, d.cfg.kernel_times) = (modo & 1, modo & 2 != 0, modo == 1);
                let kinds: Vec<PerfKind> = perf_items_for(&d, None).iter().map(|i| i.kind).collect();
                for (i, k) in kinds.into_iter().enumerate() {
                    let mut items = perf_items_for(&d, Some(k));
                    pinta_entero(&d, &items, i, k, (1100, 976, 1.0), modo & 1 == 0);
                    items.iter_mut().for_each(|it| it.graphs.clear());
                    pinta_entero(&d, &items, i, k, (870, 565, 1.0), modo & 1 == 0);
                }
            }
        }
        super::super::pincel::soltar();
    }

    #[test]
    fn el_pulgar_llega_a_las_dos_puntas() {
        let v = R::new(0, 48, 800, 512);
        assert_eq!(pulgar_de(v, 400.0, 0.0, 1.0), None);
        let (t, _) = pulgar_de(v, 900.0, 0.0, 1.0).unwrap();
        let (_, b) = pulgar_de(v, 900.0, 900.0 - 464.0, 1.0).unwrap();
        assert_eq!((t, b), (48, 512));
    }
}
