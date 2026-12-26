//! The bottom bar of the Processes page: the selected program, why it was marked and what can be done with it.
use super::{acomodo::*, barra::{boton_lleno, centrada}, iconos::Icono, nombres::hasta_una_pausa, pincel::Pincel, procesos::{icono, nombre}};
use crate::{app::*, data::Data, ui::*};

impl App {
    pub(super) fn dibuja_pie(&self, q: &mut Pincel, ui: &Ui, d: &Data, l: &Lay, x: &Extra) {
        let Some(b) = x.pie else { return };
        let p = q.p;
        fondo(q, b);
        let t = q.texto(15.0, 400);
        let base = centrada(b.t, b.b, 15.0, q.s);
        let Some(row) = ui.sel.as_ref().and_then(|k| ui.rows.iter().find(|r| &r.key == k)) else {
            q.escribe(x.orilla as f32, base, t, t!("Выберите программу, чтобы увидеть, что с ней можно сделать", "Pick a program to see what you can do with it", ar: "اختر برنامجًا لمعرفة ما يمكنك فعله به", es: "Elige un programa para ver qué puedes hacer con él", de: "Wählen Sie ein Programm aus, um zu sehen, was Sie damit tun können"), p.media);
            return;
        };

        let accion = |z| x.zonas.iter().find(|c| c.1 == z).map_or(R::default(), |c| c.0);
        let boton = |v: Btn| l.buttons.iter().find(|c| c.1 == v);
        let eficiencia = boton(Btn::Efficiency).map_or(R::default(), |c| c.0);
        for (r, i, letrero, sobre) in [
            (eficiencia, Icono::Eficiencia, letrero_eficiencia(), ui.hit == Hit::Button(Btn::Efficiency)),
            (accion(Zona::Nucleos), Icono::Nucleos, letrero_accion(Zona::Nucleos), ui.hit == Hit::Nuevo(Zona::Nucleos)),
            (accion(Zona::Ubicacion), Icono::Carpeta, letrero_accion(Zona::Ubicacion), ui.hit == Hit::Nuevo(Zona::Ubicacion)),
        ] {
            q.icono(R::new(r.l, r.t, r.l + q.px(17.0), r.b), i, 17.0, p.tinta);
            if !x.angosto {
                letrero_vivo(q, (r.l + q.px(25.0)) as f32, base, letrero, sobre);
            }
        }
        let mas = accion(Zona::Fila);
        if ui.hit == Hit::Nuevo(Zona::Fila) {
            q.l.redondo(mas, (8.0 * q.s) as f32, p.campo2);
        }
        q.icono(mas, Icono::Mas, 17.0, p.tinta);
        for b in [Btn::EndTask, Btn::Restart] {
            if let Some((r, _, letrero, _)) = boton(b) {
                boton_lleno(q, *r, letrero, if b == Btn::EndTask { letrero_supr() } else { "" }, true, ui.hit == Hit::Button(b));
            }
        }

        // a la izquierda, lo que quede: el icono, el nombre y el motivo de la sospecha
        let fin = (eficiencia.l - q.px(22.0)) as f32;
        icono(q, d, row.icon_path.as_deref(), R::new(x.orilla, b.t, x.orilla + q.px(30.0), b.b), 30.0);
        let mut xx = (x.orilla + q.px(41.0)) as f32;
        xx += q.corto(xx, centrada(b.t, b.b, 18.0, q.s), fin - xx, q.titulo(18.0, 0.0), nombre(row), p.tinta);
        if let Some(m) = motivo(d, &row.pids) {
            xx += q.px(11.0) as f32;
            if fin - xx > q.px(60.0) as f32 {
                let m = hasta_una_pausa(m, |s| q.ancho(t, s) <= fin - xx);
                q.corto(xx, base, fin - xx, t, m, p.media);
            }
        }
    }
}

pub fn fondo(q: &mut Pincel, b: R) {
    q.l.rect(b, q.p.campo);
    q.l.rect(R::new(b.l, b.t, b.r, b.t + 1.max(q.s.floor() as i32)), q.p.linea);
}

/// El letrero de una acción, subrayado al pasar el ratón.
pub fn letrero_vivo(q: &mut Pincel, x: f32, base: i32, letrero: &str, sobre: bool) {
    let w = q.escribe(x, base, q.texto(15.0, 400), letrero, q.p.tinta);
    if sobre {
        let y = base + q.px(4.0);
        q.l.rect(R::new(x as i32, y, (x + w) as i32, y + 1.max(q.s.round() as i32)), q.p.tinta);
    }
}

/// El motivo más grave por el que se marcó alguno de estos procesos.
pub fn motivo<'a>(d: &'a Data, pids: &[u32]) -> Option<&'a str> {
    d.procs.iter().filter(|p| pids.contains(&p.pid)).flat_map(|p| &p.reasons).max_by_key(|r| r.sev).map(|r| r.text.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_pie_dice_el_motivo_mas_grave_del_grupo() {
        let mut d = Data::new(crate::store::Settings::default());
        let con = |pid, sev, texto: &str| crate::data::Proc {
            pid, ppid: 0, name: "x.exe".into(), exe: None, cmd: String::new(), start_time: 0, cpu: 0.0, avg: 0.0, mem: 0, commit: 0, disk: 0.0, net: 0.0, gpu: 0.0,
            reasons: vec![crate::suspect::Reason { sev, text: texto.into() }], title: None, user: String::new(),
        };
        d.procs = vec![con(1, 1, "sin firma"), con(2, 2, "carpeta temporal"), con(3, 3, "ajeno")];
        assert_eq!(motivo(&d, &[1, 2]), Some("carpeta temporal"));
        assert_eq!(motivo(&d, &[9]), None);
    }
}
