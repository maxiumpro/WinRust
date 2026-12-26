//! The window frame, done like `rust-settings\src\chrome.rs`: the page reaches the top edge, and the three buttons are drawn here but answered
//! as if they were Windows', so the snap layouts over maximize, the system menu, dragging and double click still work.
use super::{acomodo::{BARRA, extra}, pincel, vista};
use crate::app::App;
use native_windows_gui as nwg;
use winapi::{
    shared::{minwindef::{LPARAM, LRESULT, WPARAM}, windef::{HWND, POINT, RECT}},
    um::{shellapi::{ABM_GETAUTOHIDEBAREX, APPBARDATA, SHAppBarMessage}, wingdi::{DC_BRUSH, GetStockObject, SetDCBrushColor}, winuser::*},
};

const ANCHO: f64 = 44.0;
const ALTO: f64 = 34.0;
/// Reloj que suelta la imagen del cuadro cuando ya no se usa.
pub const RELOJ: usize = 91;

pub fn ancho_botones(s: f64) -> i32 {
    (ANCHO * 3.0 * s).round() as i32
}

/// Los botones de la ventana, de izquierda a derecha.
pub fn botones(w: i32, s: f64) -> [(u32, RECT); 3] {
    let p = |v: f64| (v * s).round() as i32;
    [(HTMINBUTTON as u32, 3.0), (HTMAXBUTTON as u32, 2.0), (HTCLOSE as u32, 1.0)].map(|(h, k)| (h, RECT { left: w - p(ANCHO * k), top: 0, right: w - p(ANCHO * (k - 1.0)), bottom: p(ALTO) }))
}

fn es_boton(h: usize) -> bool {
    matches!(h as isize, HTMINBUTTON | HTMAXBUTTON | HTCLOSE)
}

/// Qué es para Windows el punto (x, y): un botón, la orilla de arriba, la barra que arrastra la ventana, o la página.
fn que_es(x: i32, y: i32, w: i32, s: f64, maximizada: bool, control: impl FnOnce() -> bool) -> isize {
    let p = |v: f64| (v * s).round() as i32;
    // pegado a la orilla de arriba se cambia el tamaño, menos en la esquina de cerrar
    let dentro = |r: &RECT| x >= r.left && x < r.right && y >= r.top && y < r.bottom;
    if let Some((h, _)) = botones(w, s).iter().find(|(_, r)| dentro(r) && (maximizada || y >= p(4.0) || x >= w - p(ANCHO))) {
        return *h as isize;
    }
    if !maximizada && y < p(6.0) {
        return HTTOP;
    }
    if y < p(BARRA) && !control() { HTCAPTION } else { HTCLIENT }
}

/// La parte de una ventana maximizada que se ve: sin lo que cuelga fuera de la pantalla, y dos pixeles antes de cada orilla donde haya una
/// barra de tareas escondida, para que salga al tocarla.
fn maximizada(dentro: RECT, arriba: i32, ocultas: [bool; 4]) -> RECT {
    let n = |i: usize| if ocultas[i] { 2 } else { 0 };
    RECT { left: dentro.left + n(0), top: arriba + n(1), right: dentro.right - n(2), bottom: dentro.bottom - n(3) }
}

/// En qué orillas de la pantalla de esta ventana (izquierda, arriba, derecha, abajo) hay una barra que se oculta sola.
fn barras_ocultas(h: HWND) -> [bool; 4] {
    unsafe {
        let mut m: MONITORINFO = std::mem::zeroed();
        m.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut m) == 0 {
            return [false; 4];
        }
        std::array::from_fn(|i| {
            let mut a: APPBARDATA = std::mem::zeroed();
            (a.cbSize, a.uEdge, a.rc) = (size_of::<APPBARDATA>() as u32, i as u32, m.rcMonitor);
            SHAppBarMessage(ABM_GETAUTOHIDEBAREX, &mut a) != 0
        })
    }
}

unsafe fn medidas(h: HWND, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if w == 0 {
            return DefWindowProcW(h, WM_NCCALCSIZE, w, l);
        }
        let r = &mut (*(l as *mut NCCALCSIZE_PARAMS)).rgrc[0];
        let arriba = r.top;
        let v = DefWindowProcW(h, WM_NCCALCSIZE, w, l);
        *r = if IsZoomed(h) != 0 {
            maximizada(*r, arriba + GetSystemMetrics(SM_CYSIZEFRAME) + GetSystemMetrics(SM_CXPADDEDBORDER), barras_ocultas(h))
        } else {
            RECT { top: arriba, ..*r }
        };
        v
    }
}

/// Antes de que exista la aplicación, con la ventana todavía escondida: cuando se enseñe ya trae su marco y su color.
pub fn preparar(ventana: &nwg::Window, cfg: &crate::store::Settings, s: f64) {
    let nuevo = super::toca_nuevo(cfg);
    vista::poner_activo(nuevo);
    vista::poner_tono(cfg.tone);
    let oscuro = match cfg.theme {
        0 => false,
        1 => true,
        _ => crate::sys::system_dark(),
    };
    let campo = super::colores::paleta(cfg.tone, oscuro).campo;
    let _ = nwg::bind_raw_event_handler(&ventana.handle, 0x10003, move |h, msg, w, l| {
        if !vista::activo() {
            return None;
        }
        match msg {
            WM_NCCALCSIZE => Some(unsafe { medidas(h, w, l) }),
            WM_ERASEBKGND => unsafe {
                let mut r: RECT = std::mem::zeroed();
                GetClientRect(h, &mut r);
                SetDCBrushColor(w as _, campo.c());
                FillRect(w as _, &r, GetStockObject(DC_BRUSH as i32).cast());
                Some(1)
            },
            _ => None,
        }
    });
    let Some(h) = ventana.handle.hwnd() else { return };
    if nuevo {
        rehacer(h);
        // el tamaño guardado es el de adentro, y ahora adentro cabe también la barra de título: sin esto crecería en cada arranque
        let (_, (w, a)) = crate::sys::bounds(h, 1.0);
        let (dw, da) = ((f64::from(cfg.size.0) * s).round() as i32 - w as i32, (f64::from(cfg.size.1) * s).round() as i32 - a as i32);
        unsafe {
            let mut r: RECT = std::mem::zeroed();
            GetWindowRect(h, &mut r);
            SetWindowPos(h, std::ptr::null_mut(), 0, 0, r.right - r.left + dw, r.bottom - r.top + da, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
        crate::sys::set_titlebar(h, super::tema_actual(oscuro).unwrap_or_else(|| crate::ui::theme(oscuro)));
    }
}

/// Que Windows vuelva a pedir las medidas del marco: cambió el aspecto.
pub fn rehacer(h: HWND) {
    unsafe { SetWindowPos(h, std::ptr::null_mut(), 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
}

/// Los mensajes del marco y del cuadro. None: que siga su camino.
pub fn mensaje(a: &App, h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
    if !vista::activo() {
        return None;
    }
    let repinta = |v| {
        if vista::poner_botones(v) {
            a.invalidate();
        }
    };
    unsafe {
        match msg {
            WM_PAINT => {
                a.pintar_nuevo(h);
                Some(0)
            }
            WM_NCHITTEST => {
                let v = DefWindowProcW(h, msg, w, l);
                if v != HTCLIENT {
                    return Some(v);
                }
                let mut p = POINT { x: l as i16 as i32, y: (l >> 16) as i16 as i32 };
                let mut r: RECT = std::mem::zeroed();
                ScreenToClient(h, &mut p);
                GetClientRect(h, &mut r);
                Some(que_es(p.x, p.y, r.right, a.scale, IsZoomed(h) != 0, || a.ui.try_borrow().map_or(true, |ui| ui.run || a.toca(&ui, p.x, p.y).is_some_and(|t| t != crate::app::Hit::None) || extra(&ui).is_none())))
            }
            WM_NCMOUSEMOVE => {
                repinta((if es_boton(w) { w as u32 } else { 0 }, vista::botones().1));
                let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE | TME_NONCLIENT, hwndTrack: h, dwHoverTime: 0 };
                TrackMouseEvent(&mut t);
                es_boton(w).then_some(0)
            }
            WM_NCMOUSELEAVE | WM_MOUSEMOVE => {
                repinta((0, 0));
                None
            }
            // lo de Windows dibujaría sus botones viejos encima
            WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK if es_boton(w) => {
                repinta((w as u32, w as u32));
                Some(0)
            }
            WM_NCLBUTTONUP if es_boton(w) => {
                let apretado = vista::botones().1;
                repinta((w as u32, 0));
                if apretado == w as u32 {
                    let orden = match w as isize {
                        HTMINBUTTON => SC_MINIMIZE,
                        HTMAXBUTTON if IsZoomed(h) != 0 => SC_RESTORE,
                        HTMAXBUTTON => SC_MAXIMIZE,
                        _ => SC_CLOSE,
                    };
                    PostMessageW(h, WM_SYSCOMMAND, orden, 0);
                }
                Some(0)
            }
            WM_CTLCOLOREDIT => super::campo::color_de_ejecutar(a, w, l),
            WM_TIMER if w == RELOJ => {
                KillTimer(h, RELOJ);
                pincel::con(|t| t.hoja = None);
                Some(0)
            }
            WM_SHOWWINDOW if w == 0 => {
                KillTimer(h, RELOJ);
                pincel::soltar();
                None
            }
            WM_SIZE if w == SIZE_MINIMIZED => {
                KillTimer(h, RELOJ);
                pincel::soltar();
                None
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_punto_de_la_barra_es_lo_que_parece() {
        for s in [1.0, 1.25, 1.5] {
            let p = |v: f64| (v * s) as i32;
            let en = |x: f64, y: f64, max: bool, control: bool| que_es(p(x), p(y), p(1100.0), s, max, || control);
            assert_eq!([en(1090.0, 10.0, false, false), en(1030.0, 10.0, false, false), en(990.0, 10.0, false, false)], [HTCLOSE, HTMAXBUTTON, HTMINBUTTON]);
            assert_eq!(en(500.0, 2.0, false, true), HTTOP, "la orilla de arriba cambia el tamaño");
            assert_eq!(en(1030.0, 1.0, false, false), HTTOP);
            assert_eq!(en(1030.0, 1.0, true, false), HTMAXBUTTON, "maximizada, la orilla es de los botones");
            assert_eq!(en(1099.0, 1.0, false, false), HTCLOSE, "la esquina siempre cierra");
            assert_eq!((en(560.0, 24.0, false, false), en(100.0, 24.0, false, true)), (HTCAPTION, HTCLIENT));
            assert_eq!(en(560.0, 24.0, true, false), HTCAPTION, "maximizada también se arrastra");
            assert_eq!((en(560.0, 60.0, false, false), en(1090.0, 40.0, false, false)), (HTCLIENT, HTCAPTION));
        }
    }

    #[test]
    fn maximizada_deja_salir_la_barra_que_se_oculta() {
        let r = |l, t, r, b| RECT { left: l, top: t, right: r, bottom: b };
        let igual = |a: RECT, b: RECT| assert_eq!((a.left, a.top, a.right, a.bottom), (b.left, b.top, b.right, b.bottom));
        // Windows da la ventana de -8 a +8; su cálculo ya quita los lados y el fondo
        igual(maximizada(r(0, 23, 2560, 1440), 0, [false; 4]), r(0, 0, 2560, 1440));
        igual(maximizada(r(0, 23, 2560, 1440), 0, [false, false, false, true]), r(0, 0, 2560, 1438));
        igual(maximizada(r(0, 23, 2560, 1440), 0, [true, true, true, false]), r(2, 2, 2558, 1440));
    }
}
