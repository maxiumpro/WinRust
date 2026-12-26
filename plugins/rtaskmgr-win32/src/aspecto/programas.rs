//! Program icons at the size they are shown: a thread takes the big one from the exe, trims its empty border and scales it down with care.
use super::trazo::Imagen;
use std::{collections::HashMap, ptr::null_mut, sync::mpsc::{Receiver, Sender, channel}};
use winapi::{
    shared::windef::HICON,
    um::{wingdi::*, winuser::*},
};

#[link(name = "user32")]
unsafe extern "system" {
    fn PrivateExtractIconsW(archivo: *const u16, indice: i32, ancho: i32, alto: i32, iconos: *mut HICON, ids: *mut u32, cuantos: u32, banderas: u32) -> u32;
}

type Clave = (String, i32);

pub struct Programas {
    /// None: pedido, o el exe no trae icono.
    listos: HashMap<Clave, Option<Imagen>>,
    pide: Sender<Clave>,
    llega: Receiver<(Clave, Option<Imagen>)>,
}

impl Programas {
    pub fn nuevo(ventana: isize) -> Programas {
        let (pide, pedidos) = channel::<Clave>();
        let (da, llega) = channel();
        std::thread::spawn(move || {
            let mut siguiente = pedidos.recv().ok();
            while let Some(c) = siguiente {
                let im = saca(&c.0, c.1);
                if da.send((c, im)).is_err() {
                    return;
                }
                siguiente = pedidos.try_recv().ok().or_else(|| {
                    unsafe { InvalidateRect(ventana as _, std::ptr::null(), 0) }; // ya están todos los pedidos
                    pedidos.recv().ok()
                });
            }
        });
        Programas { listos: HashMap::new(), pide, llega }
    }

    pub fn trae(&mut self, ruta: &str, lado: i32) -> Option<&Imagen> {
        while let Ok((c, im)) = self.llega.try_recv() {
            self.listos.insert(c, im);
        }
        let c = (ruta.to_lowercase(), lado);
        if !self.listos.contains_key(&c) {
            let _ = self.pide.send(c.clone());
            self.listos.insert(c.clone(), None);
        }
        self.listos.get(&c)?.as_ref()
    }
}

/// El icono de 48 (o 64, en pantallas densas) del exe, sin orilla y a `lado` pixeles.
fn saca(ruta: &str, lado: i32) -> Option<Imagen> {
    let mut w: Vec<u16> = ruta.encode_utf16().chain([0]).collect();
    if w.len() > 260 {
        return None;
    }
    w.resize(260, 0);
    let grande = if lado > 32 { 64 } else { 48 };
    let (mut h, mut id): (HICON, u32) = (null_mut(), 0);
    unsafe {
        let n = PrivateExtractIconsW(w.as_ptr(), 0, grande, grande, &mut h, &mut id, 1, 0);
        if n == 0 || n == u32::MAX || h.is_null() {
            return None;
        }
        let px = pixeles(h, grande);
        DestroyIcon(h);
        reduce(&px?, grande as usize, lado as usize)
    }
}

/// Los pixeles del icono, multiplicados por su transparencia.
unsafe fn pixeles(h: HICON, lado: i32) -> Option<Vec<u32>> {
    unsafe {
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: lado, biHeight: -lado, biPlanes: 1, biBitCount: 32, ..bi.bmiHeader };
        let mut bits = null_mut();
        let dc = CreateCompatibleDC(null_mut());
        let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bmp.is_null() || bits.is_null() {
            DeleteDC(dc);
            return None;
        }
        let viejo = SelectObject(dc, bmp.cast());
        let v = std::slice::from_raw_parts_mut(bits.cast::<u32>(), (lado * lado) as usize);
        // sobre negro y sobre blanco: de la diferencia sale la transparencia, traiga el icono canal alfa o solo máscara
        DrawIconEx(dc, 0, 0, h, lado, lado, 0, null_mut(), 3 /* DI_NORMAL */);
        GdiFlush();
        let negro = v.to_vec();
        v.fill(0xFF_FFFF);
        DrawIconEx(dc, 0, 0, h, lado, lado, 0, null_mut(), 3 /* DI_NORMAL */);
        GdiFlush();
        let r = negro.iter().zip(&*v).map(|(n, b)| (255 - ((b >> 8 & 0xFF).saturating_sub(n >> 8 & 0xFF))) << 24 | n & 0xFF_FFFF).collect();
        SelectObject(dc, viejo);
        DeleteObject(bmp.cast());
        DeleteDC(dc);
        Some(r)
    }
}

/// Recorta la orilla transparente (dejándolo cuadrado) y promedia cada pixel con todo lo que cubre.
fn reduce(v: &[u32], de: usize, a: usize) -> Option<Imagen> {
    let lleno = |x: usize, y: usize| v[y * de + x] >> 24 > 12;
    let col = |x: &usize| (0..de).any(|y| lleno(*x, y));
    let ren = |y: &usize| (0..de).any(|x| lleno(x, *y));
    let (x0, x1, y0, y1) = ((0..de).find(col)?, (0..de).rev().find(col)? + 1, (0..de).find(ren)?, (0..de).rev().find(ren)? + 1);
    let lado = (x1 - x0).max(y1 - y0) as f32;
    let (ox, oy) = ((x0 + x1) as f32 / 2.0 - lado / 2.0, (y0 + y1) as f32 / 2.0 - lado / 2.0);
    let k = lado / a as f32;
    // qué pixeles de origen cubre cada uno de destino, y cuánto
    let pesos = |o: f32| -> Vec<Vec<(usize, f32)>> {
        (0..a)
            .map(|i| {
                let (p, q) = (o + i as f32 * k, o + (i + 1) as f32 * k);
                ((p.max(0.0) as usize)..(q.ceil() as usize).min(de)).map(|j| (j, (q.min(j as f32 + 1.0) - p.max(j as f32)).max(0.0) / k)).collect()
            })
            .collect()
    };
    let (px, py) = (pesos(ox), pesos(oy));
    let r = py.iter().flat_map(|fy| px.iter().map(move |fx| (fx, fy))).map(|(fx, fy)| {
        let mut c = [0f32; 4];
        for &(y, wy) in fy {
            for &(x, wx) in fx {
                let b = v[y * de + x].to_le_bytes();
                (0..4).for_each(|i| c[i] += f32::from(b[i]) * wx * wy);
            }
        }
        u32::from_le_bytes(c.map(|q| (q + 0.5).min(255.0) as u8))
    });
    Some(Imagen { w: a as i32, h: a as i32, px: r.collect() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_icono_chico_en_su_caja_la_llena() {
        let mut v = vec![0u32; 48 * 48];
        for (x, y) in (8..40).flat_map(|y| (8..40).map(move |x| (x, y))) {
            v[y * 48 + x] = 0xFF10_2030;
        }
        let im = reduce(&v, 48, 20).unwrap();
        assert_eq!((im.w, im.h, im.px.len()), (20, 20, 400));
        assert!(im.px.iter().all(|p| *p == 0xFF10_2030));
        assert!(reduce(&vec![0; 48 * 48], 48, 20).is_none(), "vacío: como si no trajera");
    }

    #[test]
    fn el_de_un_programa_de_windows_sale_con_transparencia() {
        let im = saca(r"C:\Windows\System32\notepad.exe", 20).or_else(|| saca(r"C:\Windows\explorer.exe", 20)).expect("alguno trae icono");
        assert!(im.px.iter().any(|p| p >> 24 == 255) && im.px.iter().all(|p| p.to_le_bytes()[..3].iter().all(|c| *c <= (p >> 24) as u8)), "multiplicado por su alfa");
        assert!(saca(r"C:\no\hay.exe", 20).is_none());
    }
}
