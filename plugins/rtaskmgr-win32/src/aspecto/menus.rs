//! The menus of this look: the usual ones, plus sorting in the ⋯ menu. The entry that switches looks is in both.
use super::*;

impl App {
    /// Abre un menú de Windows junto a su botón y hace lo que se elija.
    pub(super) fn despliega(&self, h: HWND, v: &[MI], x: i32, y: i32, banderas: u32) {
        let (x, y) = self.to_screen(h, x, y);
        aspecto::alinear_menu(banderas);
        if let Some(a) = self.show_menu(h, v, x, y) {
            self.do_act(a);
        }
    }

    /// Lo que se agrega al ⋯: el orden, porque Estado ya no tiene encabezado, y el cambio de aspecto, que está en los dos.
    pub(in crate::app) fn menu_aspecto(&self, v: &mut Vec<MI>) {
        let (page, orden) = { let ui = self.ui.borrow(); (ui.page, ui.sort_of(ui.page).0) };
        let nuevo = self.data.borrow().cfg.look_new;
        if activo() {
            let en = v.iter().position(|i| matches!(i, MI::Sep)).map_or(0, |i| i + 1);
            let mut mas = vec![];
            if page == Page::Processes {
                let columnas = (0..columns(page).len()).map(|i| MI::Radio(aspecto::nombre_columna(i), Act::Ordenar(i), i == orden)).collect();
                mas.push(MI::Sub(t!("Сортировать по", "Sort by", ar: "الفرز حسب", es: "Ordenar por", pt: "Ordenar por", fr: "Trier par", de: "Sortieren nach", uk: "Сортувати за"), columnas));
            }
            mas.extend([self.menu_velocidad(), MI::Item(t!("Обновить сейчас", "Refresh now", ar: "التحديث الآن", es: "Actualizar ahora", de: "Jetzt aktualisieren"), Act::RefreshNow)]);
            v.splice(en..en, mas);
        }
        let en = v.iter().rposition(|i| matches!(i, MI::Item(_, Act::Go(Page::Settings)))).unwrap_or(v.len());
        v.insert(en, MI::Check(t!("Новый вид", "New look", ar: "المظهر الجديد", es: "Aspecto nuevo", pt: "Nova aparência", fr: "Nouvelle apparence", de: "Neues Aussehen", uk: "Новий вигляд"), Act::Aspecto, nuevo));
    }

    /// La velocidad de actualización, que antes solo estaba en Rendimiento.
    fn menu_velocidad(&self) -> MI {
        let v = self.data.borrow().cfg.speed;
        let opciones = [t!("Высокая", "High", ar: "عالية", es: "Alta", de: "Hoch"), t!("Обычная", "Normal", ar: "عادي", es: "Normal", de: "Normal"), t!("Низкая", "Low", ar: "منخفضة", es: "Baja", de: "Niedrig"), t!("Приостановлено", "Paused", ar: "متوقف مؤقتًا", es: "En pausa", de: "Angehalten")];
        MI::Sub(t!("Частота обновления", "Update speed", ar: "سرعة التحديث", es: "Velocidad de actualización", de: "Aktualisierungsgeschwindigkeit"), opciones.into_iter().zip(0u8..).map(|(t, i)| MI::Radio(t, Act::SetSpeed(i), v == i)).collect())
    }

    pub(in crate::app) fn act_aspecto(&self, act: Act) {
        match act {
            Act::Aspecto => {
                {
                    let mut d = self.data.borrow_mut();
                    d.cfg.look_new = !d.cfg.look_new;
                }
                self.ajusta_aspecto();
                self.save_settings();
            }
            Act::Ordenar(i) => {
                {
                    let mut ui = self.ui.borrow_mut();
                    let (p, col) = (ui.page, columns(ui.page)[i]);
                    let antes = ui.sort_of(p);
                    ui.sorts.insert(p, if antes.0 == i { (i, !antes.1) } else { (i, col.align == Align::Right || aspecto::baja_primero(p, i)) });
                    ui.hold = None;
                    ui.rows.clear();
                }
                self.rebuild();
            }
            _ => {}
        }
        self.invalidate();
    }
}
