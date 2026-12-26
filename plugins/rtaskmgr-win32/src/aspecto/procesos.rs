//! The Processes page: a header that stays put, a band down the sorted column, and rows with the units set apart.
use super::{acomodo::*, barra::centrada, iconos::Icono, letra::{Cabe, Tipo, medio}, pincel::{Pincel, con, fuente}};
use crate::{app::*, data::*, draw::*, model::*, ui::*};
use std::cmp::Ordering;

/// La primera columna con número (CPU); siguen Memoria, Disco, Red y GPU.
pub const COL_CPU: usize = 2;
pub const COL_SOSPECHA: usize = 7;
/// Dónde empieza el nombre desde la orilla: tras la flecha y el icono, o el de un proceso dentro de su grupo.
const NOMBRE_X: f64 = 54.0;
const NOMBRE_ADENTRO: f64 = 44.0;

fn gb() -> &'static str {
    t!("ГБ", "GB", fr: "Go", uk: "ГБ", de: "GB")
}
fn mb() -> &'static str {
    t!("МБ", "MB", fr: "Mo", uk: "МБ", de: "MB")
}
fn mbps() -> &'static str {
    t!("Мбит/с", "Mbps", uk: "Мбіт/с", de: "Mbit/s")
}
fn mbs() -> &'static str {
    t!("МБ/с", "MB/s", fr: "Mo/s", uk: "МБ/с", de: "MB/s")
}

/// El número y su unidad, de `Row::sortv`, que ya trae lo que se enseña: %, MB, MB/s y Mbps. None: es cero y la celda va vacía.
pub fn celda(col: usize, v: f64) -> Option<(String, &'static str)> {
    let uno = |v: f64, u| (v >= 0.05).then(|| (dec(v, 1), u));
    match col {
        2 => uno(v, "%"),
        3 if v >= 1024.0 => Some((dec(v / 1024.0, 1), gb())),
        3 => (v > 0.0).then(|| (dec(v.max(1.0), 0), mb())),
        4 => uno(v, mbs()),
        5 => uno(v, mbps()),
        6 if v >= 0.5 => Some((dec(v, 0), "%")),
        _ => None,
    }
}

/// El total de la red en tres cifras a lo más: «7,7 Mbps», «940 Mbps», «1,2 Gbps».
pub fn velocidad(mega: f64) -> (String, &'static str) {
    if mega < 0.05 {
        ("0".into(), mbps())
    } else if mega >= 999.5 { (dec(mega / 1000.0, 1), t!("Гбит/с", "Gbps", uk: "Гбіт/с", de: "Gbit/s")) } else { (dec(mega, usize::from(mega < 99.95)), mbps()) }
}

/// Título de una columna del encabezado.
pub fn titulo(col: usize) -> &'static str {
    match col {
        COL_SOSPECHA => t!("Подозрение", "Suspicion", ar: "الاشتباه", es: "Sospecha", pt: "Suspeita", fr: "Suspicion", de: "Verdacht", uk: "Підозра"),
        _ => columns(Page::Processes)[col].title,
    }
}

/// El nombre sin su «(n)», que va aparte y en gris.
pub fn nombre(r: &Row) -> &str {
    let n = r.cells.first().map_or("", String::as_str);
    if r.expandable { n.strip_suffix(&format!(" ({})", r.pids.len())).unwrap_or(n) } else { n }
}

/// Los empatados cambiaban de lugar en cada lectura: desempata la memoria, y luego la clave.
pub fn desempata(rows: &mut Vec<Row>, (col, baja): (usize, bool)) {
    let valor = |r: &Row, c: usize| r.sortv.get(c).copied().unwrap_or(f64::NAN);
    let texto = |r: &Row| r.cells.get(col).map(|s| s.to_lowercase());
    let mut grupos: Vec<Vec<Row>> = vec![];
    for r in rows.drain(..) {
        match grupos.last_mut() {
            Some(g) if r.depth > 0 => g.push(r),
            _ => grupos.push(vec![r]),
        }
    }
    let orden = |a: &Row, b: &Row| {
        let (x, y) = (valor(a, col), valor(b, col));
        // un orden total aunque se mezclen: lo que no se sabe va al final en las dos direcciones, como en WinRust, y entre sí por su texto
        let o = match (x.is_nan(), y.is_nan()) {
            (false, false) => x.total_cmp(&y),
            (true, true) => texto(a).cmp(&texto(b)),
            (falta, _) => return if falta { Ordering::Greater } else { Ordering::Less },
        };
        (if baja { o.reverse() } else { o }).then_with(|| valor(b, 3).total_cmp(&valor(a, 3))).then_with(|| a.key.cmp(&b.key))
    };
    for seccion in grupos.split_mut(|g| g[0].header) {
        seccion.iter_mut().for_each(|g| g[1..].sort_by(orden));
        seccion.sort_by(|a, b| orden(&a[0], &b[0]));
    }
    rows.extend(grupos.into_iter().flatten());
}

impl App {
    pub(super) fn dibuja_procesos(&self, q: &mut Pincel, ui: &Ui, d: &Data, l: &Lay, x: &Extra) {
        let (col, baja) = ui.sort_of(Page::Processes);
        let banda = l.cols.iter().position(|c| *c == col && (COL_CPU..COL_SOSPECHA).contains(c)).map(|i| R::new(l.col_x[i], l.header.t, l.col_x[i + 1], l.rows_area.b));
        let todo = q.l.corte;
        q.l.corte = super::trazo::cruce(todo, l.header);
        if let Some(b) = banda {
            let r = (10.0 * q.s) as f32;
            q.l.esquinas(b, [r, r, 0.0, 0.0], q.p.campo2);
        }
        if q.l.corte.t < q.l.corte.b {
            self.encabezado(q, ui, d, l, x, (col, baja));
        }
        q.l.corte = super::trazo::cruce(todo, l.rows_area);
        if let Some(b) = banda {
            q.l.rect(b, q.p.campo2);
        }
        let de = l.rows_area.t - ui.scroll as i32;
        for (i, t, b) in filas(&ui.rows, q.s) {
            let r = R::new(0, de + t, l.client.r, de + b);
            if r.b <= q.l.corte.t {
                continue;
            }
            if r.t >= q.l.corte.b {
                break;
            }
            if ui.rows[i].header { seccion(q, &ui.rows, i, r, x.orilla) } else { fila(q, ui, d, l, x, i, r, col) }
        }
        if ui.rows.is_empty() {
            let m = empty_table_msg(Page::Processes, d.ticks, &ui.search);
            q.escribe(x.orilla as f32, l.rows_area.t + q.px(55.0), q.texto(15.0, 400), m, q.p.media);
        }
        self.barra_de_desplazar(q, ui, l);
        q.l.corte = todo;
    }

    fn encabezado(&self, q: &mut Pincel, ui: &Ui, d: &Data, l: &Lay, x: &Extra, (orden, baja): (usize, bool)) {
        let p = q.p;
        let y = l.header.t;
        q.escribe(x.orilla as f32, y + q.px(64.0), q.titulo(34.0, -0.015), page_title(Page::Processes), p.tinta);
        let n = d.procs.len();
        if d.ticks > 0 {
            q.escribe(x.orilla as f32, y + q.px(86.0), q.texto(15.0, 400), &tf!("Всего: {n}", "{n} total", ar: "الإجمالي: {n}", es: "{n} en total", pt: "{n} no total", fr: "{n} au total", de: "{n} insgesamt", uk: "Усього: {n}"), p.media);
        }
        let flecha = |c: usize| if c != orden { "" } else if baja { " ↓" } else { " ↑" };
        let cols = columns(Page::Processes);
        for (i, c, m) in l.cols.iter().enumerate().filter_map(|(i, &c)| Some((i, c, cols[c].metric?))) {
            let (si, der) = (c == orden, (l.col_x[i + 1] - q.px(14.0)) as f32);
            let red = m == Metric::Net;
            let (num, u) = if red { velocidad(d.sample.net.as_ref().map_or(0.0, |n| n.rx + n.tx) * 8.0 / 1e6) } else { (dec(agg_value(d, m), 0), "%") };
            let (mut alto, aire) = if si { (if red { 32.0 } else { 40.0 }, -0.03) } else { (24.0, -0.01) };
            // siempre cabe en su columna, aunque la hayan angostado
            let (letra, unidad) = (q.titulo(alto, aire), q.titulo(if red { 13.0 } else { alto * 0.62 }, 0.0));
            let (n, resto) = (q.ancho(letra, &num), q.ancho(unidad, u) + q.px(24.0) as f32);
            let cabe = (l.col_x[i + 1] - l.col_x[i]) as f32 - resto;
            if n > cabe {
                alto = medio(alto * f64::from(cabe / n), q.s).max(13.0);
            }
            let base = y + q.px(if si { 58.0 } else if red { 60.0 } else { 61.0 });
            let (tn, tu) = (q.titulo(alto, aire), q.titulo(if red { 13.0 } else { alto * 0.62 }, 0.0));
            let izq = q.a_la_derecha(der, base, tu, u, p.tinta) - q.px(2.0) as f32;
            q.a_la_derecha(izq, base, tn, &num, p.tinta);
            let letra = if si || ui.hit == Hit::Header(i) { p.tinta } else { p.media };
            q.a_la_derecha(der, y + q.px(85.0), q.texto(14.0, if si { 600 } else { 400 }), &format!("{}{}", titulo(c), flecha(c)), letra);
        }
        if let Some((i, der)) = fin_de_sospecha(l, q.px(14.0)) {
            let c = if ui.hit == Hit::Header(i) || orden == COL_SOSPECHA { p.tinta } else { p.media };
            q.a_la_derecha(der as f32, y + q.px(85.0), q.texto(14.0, 400), &format!("{}{}", titulo(COL_SOSPECHA), flecha(COL_SOSPECHA)), c);
        }
        if let Hit::ColResize(i) = ui.hit {
            let (g, xx) = (q.px(2.0), l.col_x[i]);
            q.l.redondo(R::new(xx - g / 2, y + q.px(40.0), xx - g / 2 + g, l.header.b - q.px(12.0)), g as f32 / 2.0, p.media);
        }
        if let Some(xx) = self.drop_line(ui, l) {
            q.l.rect(R::new(xx - q.px(1.0), y + q.px(24.0), xx + q.px(1.0), l.header.b), p.tinta); // donde caería la columna que se arrastra
        }
    }

    fn barra_de_desplazar(&self, q: &mut Pincel, ui: &Ui, l: &Lay) {
        let Some((t, b)) = pulgar(ui, l, q.s) else { return };
        pinta_pulgar(q, l.vbar.r, t, b, ui.drag.is_some() || ui.hit == Hit::VBar);
    }
}

/// Si se ve Sospecha: su lugar entre las que se ven y dónde termina su texto. La última llega hasta la orilla.
fn fin_de_sospecha(l: &Lay, aire: i32) -> Option<(usize, i32)> {
    let i = l.cols.iter().position(|c| *c == COL_SOSPECHA).filter(|i| l.col_x[i + 1] > l.col_x[*i])?;
    Some((i, l.col_x[i + 1] - if i + 1 == l.cols.len() { 0 } else { aire }))
}

/// Dónde va el pulgar de la barra de desplazar, si hay algo que desplazar.
pub fn pulgar(ui: &Ui, l: &Lay, s: f64) -> Option<(i32, i32)> {
    super::tablero::pulgar_de(l.vbar, f64::from(alto_total(&ui.rows, s)), ui.scroll, s)
}

/// `der`: la orilla derecha de lo que se desplaza.
pub fn pinta_pulgar(q: &mut Pincel, der: i32, t: i32, b: i32, sobre: bool) {
    let (g, der) = (q.px(if sobre { 7.0 } else { 4.0 }), der - q.px(3.0));
    q.l.redondo(R::new(der - g, t, der, b), g as f32 / 2.0, if sobre { q.p.media } else { q.p.linea2 });
}

fn seccion(q: &mut Pincel, rows: &[Row], i: usize, r: R, orilla: i32) {
    let nombre = if rows[i].key == "section:windows" {
        t!("Открытые окна", "Open windows", ar: "النوافذ المفتوحة", es: "Ventanas abiertas", pt: "Janelas abertas", fr: "Fenêtres ouvertes", de: "Offene Fenster", uk: "Відкриті вікна")
    } else {
        t!("В фоне", "In the background", ar: "في الخلفية", es: "En segundo plano", pt: "Em segundo plano", fr: "En arrière-plan", de: "Im Hintergrund", uk: "У фоні")
    };
    let n = rows[i + 1..].iter().take_while(|r| !r.header).filter(|r| r.depth == 0).count();
    let base = r.t + q.px(37.0);
    let w = q.escribe(orilla as f32, base, q.titulo(20.0, -0.01), nombre, q.p.tinta);
    q.escribe(orilla as f32 + w + q.px(10.0) as f32, base, q.texto(15.0, 400), &n.to_string(), q.p.media);
}

fn fila(q: &mut Pincel, ui: &Ui, d: &Data, l: &Lay, x: &Extra, i: usize, r: R, orden: usize) {
    let (p, row) = (q.p, &ui.rows[i]);
    let elegida = ui.sel.as_deref() == Some(row.key.as_str());
    let sobre = matches!(ui.hit, Hit::Row(j) | Hit::Chevron(j) if j == i);
    let (orilla, w) = (x.orilla, x.fin);
    if elegida || sobre {
        q.l.redondo(R::new(orilla - q.px(10.0), r.t, w - orilla + q.px(10.0), r.b), (8.0 * q.s) as f32, if elegida { p.sel } else { p.roce });
    }
    if !elegida {
        let g = 1.max(q.s.floor() as i32);
        q.l.rect(R::new(orilla, r.b - g, w - orilla, r.b), p.linea);
    }
    let media = if elegida || sobre { p.media3 } else { p.media };
    let base = centrada(r.t, r.b, 15.0, q.s);
    let mut x = orilla;
    if row.depth > 0 {
        x += q.px(NOMBRE_ADENTRO);
    } else {
        if row.expandable {
            let c = if ui.hit == Hit::Chevron(i) { p.tinta } else { media };
            q.icono(R::new(x - q.px(6.0), r.t, x + q.px(14.0), r.b), if row.expanded { Icono::FlechaAbierta } else { Icono::Flecha }, 12.0, c);
        }
        x += q.px(24.0);
        icono(q, d, row.icon_path.as_deref(), R::new(x, r.t, x + q.px(20.0), r.b), 20.0);
        x += q.px(NOMBRE_X - 24.0);
    }
    // nombre, cuántos (o su PID) y su estado; el nombre cede el lugar
    let (detalles, tn, td, aire) = (detalles(row, l), letra_de_nombre(q.s, row), q.texto(15.0, 400), q.px(10.0) as f32);
    let ocupan: f32 = detalles.iter().map(|s| q.ancho(td, s) + aire).sum();
    let mut x = x as f32;
    x += q.corto(x, base, l.col_x[1] as f32 - x - ocupan - q.px(12.0) as f32, tn, nombre(row), p.tinta);
    for s in &detalles {
        x += aire;
        x += q.escribe(x, base, td, s, media);
    }
    let tu = q.texto(13.0, 400);
    for (i, &c) in l.cols.iter().enumerate().filter(|c| (COL_CPU..COL_SOSPECHA).contains(c.1)) {
        let Some((num, u)) = celda(c, row.sortv.get(c).copied().unwrap_or(0.0)) else { continue };
        let der = (l.col_x[i + 1] - q.px(14.0)) as f32;
        let izq = q.a_la_derecha(der, base, tu, u, if c == orden { p.media3 } else { media }) - q.px(3.0) as f32;
        q.a_la_derecha(izq, base, q.texto(15.0, if c == orden { 600 } else { 400 }), &num, p.tinta);
    }
    if let Some((_, der)) = fin_de_sospecha(l, q.px(14.0)).filter(|_| row.sev > 0) {
        let (peso, c) = if row.sev > 1 { (600, p.tinta) } else { (400, media) };
        q.a_la_derecha(der as f32, base, q.texto(14.0, peso), crate::suspect::sev_word(row.sev), c);
    }
}

/// Junto al nombre: cuántos son, o su PID, y su estado si esa columna se ve.
fn detalles(row: &Row, l: &Lay) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    if row.depth > 0 {
        v.extend(row.pids.first().map(u32::to_string));
    } else if row.expandable {
        v.push(row.pids.len().to_string());
    }
    v.extend(row.cells.get(1).filter(|s| !s.is_empty() && l.cols.contains(&1)).cloned());
    v
}

fn letra_de_nombre(s: f64, row: &Row) -> Tipo {
    fuente(s, 15.0, if row.depth > 0 { 400 } else { 600 })
}

/// Lo que explica la fila bajo el ratón: por qué es sospechosa, o su nombre entero si no cupo.
pub fn ayuda_de(l: &Lay, e: &Extra, row: &Row, x: i32, s: f64) -> Option<String> {
    let px = |v: f64| (v * s).round() as i32;
    let i = (0..l.cols.len()).find(|&i| x >= l.col_x[i] && x < l.col_x[i + 1])?;
    if l.cols[i] == COL_SOSPECHA {
        return Some(row.tip.clone()).filter(|t| !t.is_empty());
    }
    let cabe = f64::from(l.col_x[1] - e.orilla) - f64::from(px(if row.depth > 0 { NOMBRE_ADENTRO } else { NOMBRE_X }) + px(12.0));
    let ocupa = con(|t| {
        let m = t.motor.as_mut()?;
        let junto: f32 = detalles(row, l).iter().map(|d| m.mide(fuente(s, 15.0, 400), d, Cabe::Todo).0 + px(10.0) as f32).sum();
        Some(f64::from(m.mide(letra_de_nombre(s, row), nombre(row), Cabe::Todo).0 + junto))
    })?;
    (i == 0 && ocupa > cabe).then(|| nombre(row).to_string())
}

/// El icono del programa; sin él, una hoja con renglones del color de la ventana.
pub fn icono(q: &mut Pincel, _: &Data, ruta: Option<&str>, r: R, lado: f64) {
    let n = q.px(lado);
    let (x, y) = (r.l, r.t + (r.h() - n + 1) / 2);
    if let Some(im) = ruta.and_then(|p| q.programas.trae(p, n)) {
        return q.l.imagen(x, y, im);
    }
    let k = |v: f64| (v * f64::from(n) / 20.0).round() as i32;
    q.l.redondo(R::new(x + k(2.0), y + k(3.5), x + k(18.0), y + k(16.5)), k(3.0) as f32, super::colores::mezcla(q.p.campo, q.p.tinta, 0.78));
    q.icono(R::new(x, y, x + n, y + n), Icono::Renglones, lado, q.p.campo);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_cero_va_vacio_y_la_unidad_aparte() {
        let c = |i, v| celda(i, v).map(|(n, u)| format!("{n}|{u}"));
        assert_eq!((c(2, 0.04), c(2, 4.83)), (None, Some("4,8|%".into())));
        assert_eq!((c(3, 803.0), c(3, 5930.0), c(3, 0.4), c(3, 0.0)), (Some("803|МБ".into()), Some("5,8|ГБ".into()), Some("1|МБ".into()), None));
        assert_eq!((c(4, 18.4), c(4, 0.0)), (Some("18,4|МБ/с".into()), None));
        assert_eq!((c(5, 1.8), c(5, 0.0)), (Some("1,8|Мбит/с".into()), None));
        assert_eq!((c(6, 31.0), c(6, 0.0)), (Some("31|%".into()), None));
    }

    /// La celda dice lo mismo que la tabla de WinRust, venga en la unidad que venga: si cambian las de `sortv`, esto lo nota.
    #[test]
    fn la_celda_dice_lo_mismo_que_la_tabla_clasica() {
        let mut d = Data::new(crate::store::Settings::default());
        d.procs = vec![Proc {
            pid: 7, ppid: 0, name: "x.exe".into(), exe: None, cmd: String::new(), start_time: 0, cpu: 4.8, avg: 0.0, mem: 803 << 20, commit: 0,
            disk: 18.4 * 1_048_576.0, net: 225_000.0, gpu: 31.0, reasons: vec![], title: None, user: String::new(),
        }];
        let filas = build_rows(&d, &BuildCtx { page: Page::Processes, search: "", expanded: &Default::default(), sort: (2, true) });
        let r = filas.iter().find(|r| r.pids == [7]).expect("el proceso");
        for c in (COL_CPU..COL_SOSPECHA).filter(|c| *c != 5) { // sin administrador la clásica pone «—» en la red
            let (n, u) = celda(c, r.sortv[c]).expect("con dato");
            let juntas: String = r.cells[c].chars().filter(|q| !q.is_whitespace()).collect();
            assert_eq!(format!("{n}{u}"), juntas, "columna {c}");
        }
    }

    #[test]
    fn el_total_de_la_red_no_pasa_de_tres_cifras() {
        let v = |m| velocidad(m).0 + " " + velocidad(m).1;
        assert_eq!((v(0.0), v(99.94), v(99.96), v(940.4), v(2400.0)), ("0 Мбит/с".into(), "99,9 Мбит/с".into(), "100 Мбит/с".into(), "940 Мбит/с".into(), "2,4 Гбит/с".into()));
    }

    #[test]
    fn el_nombre_pierde_su_cuenta_solo_si_es_un_grupo() {
        let r = Row { expandable: true, pids: vec![1, 2], cells: vec!["Editor (2)".into()], ..Default::default() };
        assert_eq!(nombre(&r), "Editor");
        assert_eq!(nombre(&Row { expandable: false, ..r }), "Editor (2)");
    }

    /// Con números y faltantes revueltos el orden es el mismo venga como venga la lista: `sort_by` se detiene si no lo es.
    #[test]
    fn el_orden_es_total_con_faltantes() {
        let mut semilla = 5u32;
        let mut azar = move |n: u32| {
            semilla = semilla.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (semilla >> 8) % n
        };
        for baja in [true, false] {
            let mut v = vec![Row { key: "s".into(), header: true, ..Default::default() }];
            v.extend((0..400u32).map(|i| {
                let x = match azar(3) { 0 => f64::NAN, 1 => 0.0, _ => f64::from(azar(9)) / 2.0 };
                Row { key: format!("k{i}"), cells: vec![String::new(), String::new(), ["", "b", "a"][azar(3) as usize].into()], sortv: vec![f64::NAN, f64::NAN, x, f64::from(azar(4))], ..Default::default() }
            }));
            desempata(&mut v, (2, baja));
            let k = |v: &[Row]| v.iter().map(|r| r.key.clone()).collect::<Vec<_>>();
            let bien = k(&v);
            let nan = v.iter().skip(1).position(|r| r.sortv[2].is_nan()).unwrap();
            assert!(v[1 + nan..].iter().all(|r| r.sortv[2].is_nan()), "lo que no se sabe, al final");
            for _ in 0..20 {
                for i in (2..v.len()).rev() {
                    v.swap(i, 1 + azar(i as u32) as usize);
                }
                desempata(&mut v, (2, baja));
                assert_eq!(k(&v), bien);
            }
        }
    }

    #[test]
    fn los_empates_no_bailan() {
        let f = |k: &str, depth, cpu, mem| Row { key: k.into(), depth, sortv: vec![f64::NAN, f64::NAN, cpu, mem], ..Default::default() };
        let h = |k: &str| Row { key: k.into(), header: true, ..Default::default() };
        let mut v = vec![h("s1"), f("a", 0, 0.0, 5.0), f("a#1", 1, 0.0, 1.0), f("a#2", 1, 0.0, 4.0), f("b", 0, 2.0, 1.0), f("c", 0, 0.0, 9.0), h("s2"), f("e", 0, 0.0, 1.0), f("d", 0, 0.0, 1.0)];
        desempata(&mut v, (2, true));
        let k = |v: &[Row]| v.iter().map(|r| r.key.clone()).collect::<Vec<_>>();
        assert_eq!(k(&v), ["s1", "b", "c", "a", "a#2", "a#1", "s2", "d", "e"]);
        desempata(&mut v, (2, false));
        assert_eq!(k(&v), ["s1", "c", "a", "a#2", "a#1", "b", "s2", "d", "e"]);
        v.iter_mut().for_each(|r| r.cells = vec![if r.key == "b" { "Zeta" } else { "alfa" }.into()]);
        desempata(&mut v, (0, false));
        assert_eq!(k(&v), ["s1", "c", "a", "a#2", "a#1", "b", "s2", "d", "e"], "por texto también: los iguales, por memoria");
        desempata(&mut v, (0, true));
        assert_eq!(k(&v)[1], "b");
    }
}
