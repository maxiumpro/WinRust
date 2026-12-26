//! The search field: a borderless Windows edit control on top of the drawn field, with its font, placeholder text and keys.
use super::{acomodo::extra, colores::Paleta, vista};
use crate::app::App;
use native_windows_gui as nwg;
use std::{cell::Cell, ptr::null, rc::Rc};
use winapi::{shared::windef::{HFONT, HWND}, um::{wingdi::*, winuser::*}};

thread_local! {
    /// La letra nuestra y la que traía el control.
    static LETRAS: Cell<(isize, isize)> = const { Cell::new((0, 0)) };
}

fn muestra() -> &'static str {
    t!("Имя, издатель или PID", "Name, publisher or PID", ar: "الاسم أو الناشر أو PID", es: "Nombre, editor o PID", pt: "Nome, editor ou PID", fr: "Nom, éditeur ou PID", de: "Name, Herausgeber oder PID", uk: "Назва, видавець або PID")
}

impl App {
    /// La letra del campo según el aspecto.
    pub(super) fn letra_de_busca(&self) {
        let Some(h) = self.search.handle.hwnd() else { return };
        let (mut nuestra, mut suya) = LETRAS.get();
        unsafe {
            if vista::activo() && nuestra == 0 {
                let cara: Vec<u16> = winrust_common::style::sans_face().encode_utf16().chain([0]).collect();
                nuestra = CreateFontW(-(15.0 * self.scale).round() as i32, 0, 0, 0, 400, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, cara.as_ptr()) as isize;
                suya = SendMessageW(h, WM_GETFONT, 0, 0);
                LETRAS.set((nuestra, suya));
            }
            let pone = if vista::activo() { nuestra } else { suya };
            if nuestra != 0 {
                SendMessageW(h, WM_SETFONT, pone as usize, 1);
            }
        }
    }

    pub(super) fn paleta_de_ahora(&self) -> Option<Paleta> {
        self.ui.try_borrow().ok().map(|ui| self.paleta(&ui.th))
    }
}

/// Se llama una vez, con la ventana lista: el texto de muestra del campo y cuándo se recoge. Las teclas son las de WinRust.
pub fn atender(app: &Rc<App>) {
    app.letra_de_busca();
    let a = app.clone();
    let _ = nwg::bind_raw_event_handler(&app.search.handle, 0x10004, move |h, msg, _, _| {
        if !vista::activo() {
            return None;
        }
        match msg {
            WM_PAINT if unsafe { GetWindowTextLengthW(h) } == 0 => {
                let p = a.paleta_de_ahora()?;
                unsafe { pinta_muestra(h, &p) };
                Some(0)
            }
            WM_CHAR | WM_KEYDOWN | WM_PASTE | WM_CUT | WM_CLEAR | WM_SETTEXT => {
                unsafe { InvalidateRect(h, null(), 1) }; // que no quede el texto de muestra a medias
                None
            }
            WM_KILLFOCUS => {
                if unsafe { GetWindowTextLengthW(h) } == 0 && vista::busca_abierta() {
                    vista::cierra_sola();
                    a.invalidate();
                }
                None
            }
            _ => None,
        }
    });
}

unsafe fn pinta_muestra(h: HWND, p: &Paleta) {
    unsafe {
        let mut ps: PAINTSTRUCT = std::mem::zeroed();
        let dc = BeginPaint(h, &mut ps);
        let mut r = std::mem::zeroed();
        GetClientRect(h, &mut r);
        SetDCBrushColor(dc, p.campo2.c());
        FillRect(dc, &r, GetStockObject(DC_BRUSH as i32).cast());
        let viejo = SelectObject(dc, (SendMessageW(h, WM_GETFONT, 0, 0) as HFONT).cast());
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, p.media2.c());
        SendMessageW(h, EM_GETRECT as u32, 0, std::ptr::from_mut(&mut r) as isize);
        let t: Vec<u16> = muestra().encode_utf16().collect();
        DrawTextW(dc, t.as_ptr(), t.len() as i32, &mut r, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS);
        SelectObject(dc, viejo);
        EndPaint(h, &ps);
    }
}

/// El fondo del campo de «Ejecutar nueva tarea», que va sobre el color de la ventana y no sobre el del campo de búsqueda.
pub fn color_de_ejecutar(a: &App, dc: usize, campo: isize) -> Option<isize> {
    if a.run_input.handle.hwnd()? as isize != campo {
        return None;
    }
    let p = a.paleta_de_ahora()?;
    unsafe {
        SetTextColor(dc as _, p.tinta.c());
        SetBkColor(dc as _, p.campo.c());
        SetDCBrushColor(dc as _, p.campo.c());
        Some(GetStockObject(DC_BRUSH as i32) as isize)
    }
}

impl App {
    /// Solo para las pruebas: dónde quedó cada cosa, con los nombres del acomodo de WinRust y los nuestros.
    pub(super) fn anota_acomodo(&self, ui: &crate::app::Ui, tope: f64) {
        let Some(ruta) = std::env::var_os("RTASKMGR_LAYOUT_LOG").filter(|_| !crate::sys::is_admin()) else { return };
        let Some((l, x)) = extra(ui) else { return };
        let c = |r: crate::ui::R| (r.l, r.t, r.r, r.b);
        let mut t = format!("scale={}\nrow0={:?}\nheader={:?}\ncols={:?}\nmax_scroll={tope}\nscroll={}\nfilas={}\n", self.scale, c(l.rows_area), c(l.header), l.col_x, ui.scroll, ui.rows.len());
        l.buttons.iter().for_each(|b| t += &format!("{:?}={:?}\n", b.1, c(b.0)));
        l.nav_items.iter().enumerate().for_each(|(i, r)| t += &format!("nav{i}={:?}\n", c(*r)));
        x.tablero.iter().flat_map(|t| &t.botones).for_each(|z| t += &format!("{:?}={:?}\n", z.1, c(z.0)));
        x.tablero.iter().for_each(|b| t += &format!("grafica={:?}\n", c(b.grafica)));
        x.zonas.iter().for_each(|z| t += &format!("{:?}={:?}\n", z.1, c(z.0)));
        l.perf_items.iter().enumerate().for_each(|(i, r)| t += &format!("perf{i}={:?}\n", c(*r)));
        t += &format!("run={:?}\nrunok={:?}\nbusca={:?}\n", c(l.run_panel), c(l.run_ok), c(l.search));
        let _ = std::fs::write(ruta, t);
    }
}
