//! The middle strip of the Performance page: the graph of the open device, or one per core, and what goes under it.
use super::{acomodo::Zona, barra::{centrada, interruptor}, colores::{Paleta, contraste, mezcla}, equipo, grafica::{Curva, dentro, pico, reja}, objetos::BLANCO, pincel::Pincel, procesos::velocidad, rendimiento::{Tablero, letrero}, tablero::sube};
use crate::{app::*, data::*, draw::*, model::dec, ui::*};

/// Los colores de una gráfica sobre su fondo: por fila cambian donde pasa la cuadrícula.
struct Tonos {
    area: Rgb,
    en_reja: Rgb,
    kernel: Rgb,
    kernel_reja: Rgb,
}

impl Tonos {
    fn nuevos(p: &Paleta, fondo: Rgb, opacidad: f64) -> Tonos {
        let de = |f: Rgb| (mezcla(f, p.vivo, opacidad), mezcla(mezcla(f, p.vivo, opacidad), p.vivo, 0.5));
        let ((area, kernel), (en_reja, kernel_reja)) = (de(fondo), de(mezcla(fondo, p.tinta, 0.13)));
        Tonos { area, en_reja, kernel, kernel_reja }
    }
}

/// El área, el tiempo de kernel si va, la segunda serie punteada y la línea.
fn curvas(q: &mut Pincel, r: R, g: &GraphSpec, con_reja: bool, fondo: Rgb, grosor: f64, opacidad: f64) {
    let p = q.p;
    let gr = 1.max(q.s.floor() as i32);
    let rayas = if con_reja { reja(r, gr) } else { vec![] };
    for (i, y) in rayas.iter().enumerate() {
        q.l.rect(*y, mezcla(fondo, p.tinta, if i == 4 { 0.5 } else { 0.13 }));
    }
    let Some(&(datos, _)) = g.series.first() else { return };
    let t = Tonos::nuevos(&p, fondo, opacidad);
    let en_raya = |y: i32| rayas.iter().take(4).any(|r| y >= r.t && y < r.b);
    let c = Curva::nueva(r, datos, g.ymax);
    c.area(&mut q.l, r.b, |y| if en_raya(y) { t.en_reja } else { t.area });
    if let Some((k, _)) = g.shade {
        Curva::nueva(r, k, g.ymax).area(&mut q.l, r.b, |y| if en_raya(y) { t.kernel_reja } else { t.kernel });
    }
    if let Some(&(otra, _)) = g.series.get(1) {
        Curva::nueva(r, otra, g.ymax).linea(&mut q.l, (1.5 * q.s) as f32, p.tinta, 0.55, Some((4.0 * q.s) as f32));
    }
    c.linea(&mut q.l, (grosor * q.s) as f32, p.tinta, 1.0, None);
}

/// La etiqueta blanca del pico, arriba de su punto y sin salirse.
fn etiqueta(q: &mut Pincel, r: R, g: &GraphSpec, texto: impl Fn(f32) -> String) {
    let Some(&(datos, _)) = g.series.first() else { return };
    let Some((i, p)) = pico(datos, g.ymax).and_then(|i| Some((i, Curva::nueva(r, datos, g.ymax).punto(i)?))) else { return };
    let (s, t) = (texto(datos[i]), q.texto(13.0, 600));
    let (w, h) = (q.ancho(t, &s).round() as i32 + q.px(14.0), q.px(21.0));
    let x = (p.0 as i32 - w / 2).clamp(r.l, (r.r - w).max(r.l));
    let y = (p.1 as i32 - (f64::from(h) * 1.28) as i32).max(r.t - q.px(8.0));
    let e = R::new(x, y, x + w, y + h);
    let radio = (5.0 * q.s) as f32;
    q.l.sombra(sube(e, -q.px(1.0)), radio, 0.10);
    q.l.redondo(e, radio, q.p.pega);
    q.escribe((x + q.px(7.0)) as f32, centrada(y, y + h - q.px(1.0), 13.0, q.s), t, &s, q.p.pegat);
}

pub fn faja(q: &mut Pincel, ui: &Ui, d: &Data, t: &Tablero, it: &PerfItem, baja: i32) {
    let p = q.p;
    let Some(primera) = it.graphs.first() else { return };
    let r = sube(t.faja, baja);
    if dentro(r, q.l.corte).is_none() {
        return;
    }
    q.l.rect(r, p.campo2);
    let chica = q.texto(14.0, 400);
    let (m, g) = (sube(t.modos, baja), sube(t.grafica, baja));
    let base = centrada(m.t, m.b, 14.0, q.s);
    let tope = if primera.right == "100%" { "100 %".to_string() } else { primera.right.clone() };
    let fin = q.a_la_derecha(m.r as f32, base, chica, &tope, p.media2);
    // qué quiere decir cada letra de los núcleos, si queda lugar
    let clases = it.legend.iter().map(|l| l.1).collect::<Vec<_>>().join("   ");
    let libre = fin - q.px(28.0) as f32 - t.botones.last().map_or(m.l, |b| b.0.r) as f32 - q.px(28.0) as f32;
    if !clases.is_empty() && q.ancho(chica, &clases) <= libre {
        q.a_la_derecha(fin - q.px(28.0) as f32, base, chica, &clases, p.media2);
    }
    if t.botones.is_empty() {
        q.escribe(m.l as f32, base, chica, &titulo_de(it, 0), p.media2);
    }
    for (b, z) in &t.botones {
        let b = sube(*b, baja);
        let si = (*z == Zona::PorNucleo) == (it.layout == GLayout::Tiles) && *z != Zona::Kernel;
        let c = if si || ui.hit == Hit::Nuevo(*z) { p.tinta } else { p.media2 };
        let base = centrada(b.t, b.b, 15.0, q.s);
        q.escribe(b.l as f32, base, q.texto(15.0, if si { 600 } else { 400 }), letrero(*z), c);
        if si {
            q.l.rect(R::new(b.l, b.t + q.px(25.0), b.r, b.t + q.px(27.0)), p.tinta);
        } else if *z == Zona::Kernel {
            let y = (b.t + b.b) / 2 - q.px(10.0);
            interruptor(q, R::new(b.r - q.px(34.0), y, b.r, y + q.px(20.0)), d.cfg.kernel_times);
        }
    }

    if primera.series.first().is_none_or(|s| s.0.is_empty()) {
        let (f, s) = (q.texto(15.0, 400), empty_table_msg(crate::model::Page::Processes, 0, ""));
        let x = (g.l + g.r) as f32 / 2.0 - q.ancho(f, s) / 2.0;
        curvas(q, g, primera, true, p.campo2, 2.0, 0.34); // la cuadrícula
        q.escribe(x, centrada(g.t, g.b, 15.0, q.s), f, s, p.media2);
    } else if it.layout == GLayout::Tiles {
        por_nucleo(q, d, g, it);
    } else {
        curvas(q, g, primera, true, p.campo2, 2.0, 0.34);
        if it.kind != PerfKind::Mem {
            let red = matches!(it.kind, PerfKind::Nic(_));
            etiqueta(q, g, primera, |v| if red { let (n, u) = velocidad(f64::from(v) / 1000.0); format!("{n} {u}") } else { format!("{} %", dec(f64::from(v), 0)) });
        }
    }
    if let Some(((letra, otra), segunda)) = t.otra.zip(it.graphs.get(1)) {
        let (letra, otra) = (sube(letra, baja), sube(otra, baja));
        let base = centrada(letra.t, letra.b, 14.0, q.s);
        q.escribe(letra.l as f32, base, chica, &titulo_de(it, 1), p.media2);
        q.a_la_derecha(letra.r as f32, base, chica, &segunda.right, p.media2);
        curvas(q, otra, segunda, false, p.campo2, 2.0, 0.34);
    }
    let eje = t.eje - baja + q.px(20.0);
    q.escribe(g.l as f32, eje, q.texto(13.0, 400), &graph_span(d.tick_ms), p.media2);
    q.a_la_derecha(g.r as f32, eje, q.texto(13.0, 400), "0", p.media2);
    for (r, (i, g)) in t.chicas.iter().zip(it.graphs.iter().enumerate().skip(1)) {
        let r = sube(*r, baja);
        let ultimo = g.series.first().and_then(|s| s.0.back()).copied().unwrap_or(0.0);
        let v = format!("{} %", dec(f64::from(ultimo / g.ymax.max(1e-6) * 100.0), 0));
        let izq = q.a_la_derecha(r.r as f32, r.t + q.px(14.0), q.texto(13.0, 700), &v, p.tinta);
        let (chica, libre, (largo, breve)) = (q.texto(13.0, 400), izq - r.l as f32 - q.px(6.0) as f32, titulo_chico(it, i));
        let letrero = if q.ancho(chica, &largo) <= libre { largo } else { breve };
        q.corto(r.l as f32, r.t + q.px(14.0), libre, chica, &letrero, p.media2);
        curvas(q, R::new(r.l, r.t + q.px(22.0), r.r, r.b), g, false, p.campo2, 1.4, 0.34);
    }
    if let Some(r) = t.composicion {
        composicion(q, d, sube(r, baja));
    }
}

/// El letrero de cada gráfica. Donde hay dos series se dice cuál va punteada.
fn titulo_de(it: &PerfItem, i: usize) -> String {
    match it.kind {
        PerfKind::Nic(_) => t!("Приём; отправка — пунктиром", "Receive, and send dashed", ar: "الاستقبال، والإرسال بخط متقطع", es: "Recibir, y enviar en punteado", de: "Empfangen, Senden gestrichelt").into(),
        PerfKind::Disk(_) | PerfKind::Pool(_) | PerfKind::PoolMember(..) if i == 1 => t!("Передача: чтение; запись — пунктиром", "Transfer: read, and write dashed", ar: "النقل: القراءة، والكتابة بخط متقطع", es: "Transferencia: lectura, y escritura en punteado", de: "Übertragung: Lesen, Schreiben gestrichelt").into(),
        _ => it.graphs[i].label.clone(),
    }
}

/// El de una gráfica chica, y uno más breve por si no cabe: los de WinRust son frases, y con lo que las distingue basta.
fn titulo_chico(it: &PerfItem, i: usize) -> (String, String) {
    let (largo, breve) = match (it.kind, i) {
        (PerfKind::Gpu(_), 2) => (t!("Кодирование", "Encode", ar: "الترميز", es: "Codificación", pt: "Codificação", fr: "Encodage", de: "Codierung"), t!("Код.", "Encode", ar: "الترميز", es: "Codif.", pt: "Codif.", fr: "Encod.", de: "Cod.")),
        (PerfKind::Gpu(_), 3) => (t!("Декодирование", "Decode", ar: "فك الترميز", es: "Decodificación", pt: "Decodificação", fr: "Décodage", de: "Decodierung"), t!("Декод.", "Decode", ar: "فك الترميز", es: "Decodif.", pt: "Decodif.", fr: "Décod.", de: "Decod.")),
        (PerfKind::Gpu(_), 4) => (t!("Выделенная память", "Dedicated memory", ar: "الذاكرة المخصصة", es: "Memoria dedicada", pt: "Memória dedicada", fr: "Mémoire dédiée", de: "Dedizierter Speicher"), t!("Выделен.", "Dedicated", ar: "مخصصة", es: "Dedicada", pt: "Dedicada", fr: "Dédiée", de: "Dediziert")),
        (PerfKind::Gpu(_), 5) => (t!("Общая память", "Shared memory", ar: "الذاكرة المشتركة", es: "Memoria compartida", pt: "Memória compartilhada", fr: "Mémoire partagée", de: "Gemeinsamer Speicher"), t!("Общая", "Shared", ar: "مشتركة", es: "Compart.", pt: "Compart.", fr: "Partagée", de: "Gemeinsam")),
        _ => return (it.graphs[i].label.clone(), it.graphs[i].label.clone()),
    };
    (largo.into(), breve.into())
}

/// Un recuadro por procesador lógico.
fn por_nucleo(q: &mut Pincel, d: &Data, r: R, it: &PerfItem) {
    let p = q.p;
    let n = it.graphs.len() as i32;
    let sep = q.px(6.0);
    let cols = tile_cols(n, r.w(), r.h()).max(1);
    let filas = (n + cols - 1) / cols;
    let (w, h) = (f64::from(r.w() - sep * (cols - 1)) / f64::from(cols), f64::from(r.h() - sep * (filas - 1)) / f64::from(filas));
    let nombres = equipo::letreros(equipo::nucleos(d.cpu_count), n as usize, d.sysinfo.core_kinds.as_deref());
    for (i, g) in it.graphs.iter().enumerate() {
        let (cx, cy) = (f64::from(i as i32 % cols), f64::from(i as i32 / cols));
        let (x, y) = (f64::from(r.l) + cx * (w + f64::from(sep)), f64::from(r.t) + cy * (h + f64::from(sep)));
        let c = R::new(x.round() as i32, y.round() as i32, (x + w).round() as i32, (y + h).round() as i32);
        let Some(corte) = dentro(c, q.l.corte) else { continue };
        q.l.redondo(c, (5.0 * q.s) as f32, p.campo);
        // el letrero va arriba de la curva: con el núcleo casi lleno, encima no se leería
        let con_letrero = c.h() >= q.px(36.0);
        let area = if con_letrero { R::new(c.l, c.t + q.px(21.0), c.r, c.b) } else { c };
        let antes = std::mem::replace(&mut q.l.corte, corte);
        curvas(q, area, g, false, p.campo, 1.4, 0.4);
        q.l.corte = antes;
        q.l.marco(c, (5.0 * q.s) as f32, p.campo2); // las esquinas, otra vez redondas encima de la curva
        if con_letrero {
            let base = c.t + q.px(16.0);
            let v = dec(f64::from(g.series.first().and_then(|s| s.0.back()).copied().unwrap_or(0.0)), 0);
            let izq = q.a_la_derecha((c.r - q.px(8.0)) as f32, base, q.texto(12.0, 700), &v, p.tinta);
            let t = q.texto(12.0, 400);
            if izq - q.ancho(t, &nombres[i]) > (c.l + q.px(12.0)) as f32 {
                q.escribe((c.l + q.px(8.0)) as f32, base, t, &nombres[i], p.media);
            }
        }
    }
}

/// Lo que ocupa la memoria: en uso, modificada, en espera y libre.
fn tonos_de_memoria(p: &Paleta, oscuro: bool) -> [(Rgb, Rgb); 4] {
    let c = if oscuro { p.base } else { p.som };
    [0.95, 0.6, 0.34, 0.12].map(|q| {
        let f = mezcla(p.campo2, c, q);
        (f, if contraste(BLANCO, f) >= contraste(p.tinta, f) { BLANCO } else { p.tinta })
    })
}

/// Reparte `ancho` entre las partes según lo que miden, dejando `sep` entre ellas y por lo menos `min` a cada una: (izquierda, derecha).
fn reparte(partes: &[u64], ancho: i32, sep: i32, min: i32) -> Vec<(i32, i32)> {
    let n = partes.len() as i32;
    let libre = f64::from((ancho - sep * (n - 1)).max(0));
    let min = f64::from(min).min(libre / f64::from(n.max(1)));
    let suma = partes.iter().map(|p| *p as f64).sum::<f64>().max(1.0);
    let mut x = 0.0;
    partes
        .iter()
        .map(|p| {
            let de = x;
            x += min + *p as f64 / suma * (libre - min * f64::from(n));
            let v = (f64::round(de) as i32, f64::round(x) as i32);
            x += f64::from(sep);
            v
        })
        .collect()
}

fn composicion(q: &mut Pincel, d: &Data, r: R) {
    let s = &d.sample;
    let libre = d.mem_total.saturating_sub(d.mem_used);
    let espera = s.mem_standby.min(libre);
    let partes = [
        (t!("Используется", "In use", ar: "قيد الاستخدام", es: "En uso", pt: "Em uso", fr: "Utilisée", de: "In Verwendung", uk: "Використовується"), d.mem_used),
        (t!("Изменено", "Modified", ar: "معدّلة", es: "Modificada", de: "Geändert"), s.mem_modified),
        (t!("Ожидание", "Standby", ar: "الاستعداد", es: "En espera", de: "Standby"), espera),
        (t!("Свободно", "Free", ar: "حرة", es: "Libre", de: "Frei"), s.mem_free),
    ];
    let v: Vec<_> = partes.into_iter().zip(tonos_de_memoria(&q.p, q.oscuro)).filter(|v| v.0.1 > 0).collect();
    let lugares = reparte(&v.iter().map(|v| v.0.1).collect::<Vec<_>>(), r.w(), q.px(2.0), q.px(3.0));
    let radio = (7.0 * q.s) as f32;
    let n = v.len();
    for (i, (((nombre, bytes), (fondo, letra)), (de, a))) in v.into_iter().zip(lugares).enumerate() {
        let c = R::new(r.l + de, r.t, r.l + a, r.b);
        let (a, b) = (if i == 0 { radio } else { 0.0 }, if i + 1 == n { radio } else { 0.0 });
        q.l.esquinas(c, [a, b, b, a], fondo);
        let numero = dec(bytes as f64 / 1_073_741_824.0, 1);
        let (tn, tv) = (q.texto(13.0, 400), q.texto(13.0, 700));
        let (wn, wv) = (q.ancho(tn, nombre), q.ancho(tv, &numero));
        if wn + wv + q.px(28.0) as f32 <= c.w() as f32 {
            let base = centrada(c.t, c.b, 13.0, q.s);
            let dx = q.escribe((c.l + q.px(10.0)) as f32, base, tn, nombre, letra);
            q.escribe((c.l + q.px(17.0)) as f32 + dx, base, tv, &numero, letra);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{super::colores::{Tono, paleta}, *};

    #[test]
    fn las_partes_de_la_memoria_llenan_la_barra_sin_encimarse() {
        for (partes, ancho) in [(vec![27, 1, 4, 1], 728), (vec![25_000_000_000, 90_000_000, 7_000_000_000, 1], 910), (vec![1, 1, 1, 1 << 40], 400), (vec![5], 300), (vec![0, 0], 90), (vec![9, 9, 9, 9], 8), (vec![], 50)] {
            let v = reparte(&partes, ancho, 2, 3);
            assert_eq!(v.len(), partes.len());
            assert!(v.iter().all(|c| c.1 >= c.0) && v.windows(2).all(|p| p[1].0 >= p[0].1), "{partes:?}: {v:?}");
            if ancho > 90 {
                assert_eq!((v[0].0, v[v.len() - 1].1), (0, ancho));
                assert!(v.iter().all(|c| c.1 - c.0 >= 2), "{v:?}");
            }
        }
    }

    #[test]
    fn la_composicion_se_lee_en_claro_y_oscuro() {
        for o in [false, true] {
            for (f, l) in tonos_de_memoria(&paleta(Tono::Mem, o), o) {
                assert!(contraste(f, l) >= 4.5, "oscuro={o}: {:.2}", contraste(f, l));
            }
        }
    }
}
