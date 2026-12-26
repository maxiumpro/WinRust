//! The COM that DirectWrite asks for: releasing pointers, and receiving the glyphs of a laid out text.
use super::{camino::Pt, letra::Letra};
use std::ptr::null_mut;
use winapi::{
    Interface,
    ctypes::c_void,
    shared::{guiddef::GUID, ntdef::HRESULT},
    um::{d2d1::*, dcommon::DWRITE_MEASURING_MODE, dwrite::*, unknwnbase::{IUnknown, IUnknownVtbl}},
};

/// Un puntero de COM que se suelta solo.
pub struct Com<T: Interface>(pub *mut T);

impl<T: Interface> Com<T> {
    /// Lo que devuelve `f` en su último argumento.
    pub fn pide(f: impl FnOnce(*mut *mut T) -> HRESULT) -> Option<Com<T>> {
        let mut p = null_mut();
        (f(&mut p) >= 0 && !p.is_null()).then_some(Com(p))
    }
}

impl<T: Interface> Drop for Com<T> {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { (*self.0.cast::<IUnknown>()).Release() };
        }
    }
}

/// Recibe de DirectWrite las letras de un texto acomodado. Vive en la pila: contar referencias no hace falta.
#[repr(C)]
pub struct Recogedor<'a> {
    v: *const IDWriteTextRendererVtbl,
    caras: &'a mut Vec<Com<IDWriteFontFace>>,
    pub letras: Vec<Letra>,
    /// Trae algo que se escribe de derecha a izquierda.
    pub al_reves: bool,
}

impl<'a> Recogedor<'a> {
    pub fn nuevo(caras: &'a mut Vec<Com<IDWriteFontFace>>) -> Recogedor<'a> {
        Recogedor { v: &TABLA, caras, letras: vec![], al_reves: false }
    }

    pub fn como_com(&mut self) -> *mut IDWriteTextRenderer {
        std::ptr::from_mut(self).cast()
    }
}

static TABLA: IDWriteTextRendererVtbl = IDWriteTextRendererVtbl {
    parent: IDWritePixelSnappingVtbl {
        parent: IUnknownVtbl { QueryInterface: pide_interfaz, AddRef: cuenta, Release: cuenta },
        IsPixelSnappingDisabled: sin_ajuste,
        GetCurrentTransform: transforma,
        GetPixelsPerDip: puntos,
    },
    DrawGlyphRun: letras,
    DrawUnderline: subrayado,
    DrawStrikethrough: tachado,
    DrawInlineObject: objeto,
};

unsafe extern "system" fn pide_interfaz(_: *mut IUnknown, _: *const GUID, p: *mut *mut c_void) -> HRESULT {
    unsafe { *p = null_mut() };
    0x8000_4002u32 as i32 // E_NOINTERFACE
}
unsafe extern "system" fn cuenta(_: *mut IUnknown) -> u32 {
    1
}
unsafe extern "system" fn sin_ajuste(_: *mut IDWritePixelSnapping, _: *mut c_void, si: *mut i32) -> HRESULT {
    unsafe { *si = 1 };
    0
}
unsafe extern "system" fn transforma(_: *mut IDWritePixelSnapping, _: *mut c_void, m: *mut DWRITE_MATRIX) -> HRESULT {
    unsafe { *m = DWRITE_MATRIX { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, dx: 0.0, dy: 0.0 } };
    0
}
unsafe extern "system" fn puntos(_: *mut IDWritePixelSnapping, _: *mut c_void, p: *mut f32) -> HRESULT {
    unsafe { *p = 1.0 };
    0
}
unsafe extern "system" fn letras(yo: *mut IDWriteTextRenderer, _: *mut c_void, x: f32, y: f32, _: DWRITE_MEASURING_MODE, r: *const DWRITE_GLYPH_RUN, _: *const DWRITE_GLYPH_RUN_DESCRIPTION, _: *mut IUnknown) -> HRESULT {
    unsafe {
        let (yo, r) = (&mut *yo.cast::<Recogedor>(), &*r);
        let cara = yo.caras.iter().position(|c| c.0 == r.fontFace).unwrap_or_else(|| {
            (*r.fontFace).AddRef();
            yo.caras.push(Com(r.fontFace));
            yo.caras.len() - 1
        }) as u16;
        let derecha = r.bidiLevel & 1 == 1; // de derecha a izquierda
        yo.al_reves |= derecha;
        let mut x = x;
        for i in 0..r.glyphCount as usize {
            let ancho = *r.glyphAdvances.add(i);
            let o = if r.glyphOffsets.is_null() { DWRITE_GLYPH_OFFSET { advanceOffset: 0.0, ascenderOffset: 0.0 } } else { *r.glyphOffsets.add(i) };
            if derecha {
                x -= ancho;
            }
            yo.letras.push(Letra { cara, id: *r.glyphIndices.add(i), x: x + if derecha { -o.advanceOffset } else { o.advanceOffset }, y: y - o.ascenderOffset });
            if !derecha {
                x += ancho;
            }
        }
    }
    0
}
unsafe extern "system" fn subrayado(_: *mut IDWriteTextRenderer, _: *mut c_void, _: f32, _: f32, _: *const DWRITE_UNDERLINE, _: *mut IUnknown) -> HRESULT {
    0
}
unsafe extern "system" fn tachado(_: *mut IDWriteTextRenderer, _: *mut c_void, _: f32, _: f32, _: *const DWRITE_STRIKETHROUGH, _: *mut IUnknown) -> HRESULT {
    0
}
unsafe extern "system" fn objeto(yo: *mut IDWriteTextRenderer, c: *mut c_void, x: f32, y: f32, o: *mut IDWriteInlineObject, lado: i32, derecha: i32, e: *mut IUnknown) -> HRESULT {
    unsafe { (*o).Draw(c, yo, x, y, lado, derecha, e) } // los puntos suspensivos
}

/// Recibe de DirectWrite el contorno de una letra, hecho puntos.
#[repr(C)]
pub struct Contorno {
    v: *const ID2D1SimplifiedGeometrySinkVtbl,
    pub lineas: Vec<Vec<Pt>>,
}

impl Contorno {
    pub fn nuevo() -> Contorno {
        Contorno { v: &TABLA_CONTORNO, lineas: vec![] }
    }

    pub fn como_com(&mut self) -> *mut IDWriteGeometrySink {
        std::ptr::from_mut(self).cast()
    }
}

type Sink = ID2D1SimplifiedGeometrySink;

static TABLA_CONTORNO: ID2D1SimplifiedGeometrySinkVtbl = ID2D1SimplifiedGeometrySinkVtbl {
    parent: IUnknownVtbl { QueryInterface: pide_interfaz, AddRef: cuenta, Release: cuenta },
    SetFillMode: modo,
    SetSegmentFlags: banderas,
    BeginFigure: empieza,
    AddLines: rectas,
    AddBeziers: curvas,
    EndFigure: termina,
    Close: cierra,
};

unsafe extern "system" fn modo(_: *mut Sink, _: D2D1_FILL_MODE) {}
unsafe extern "system" fn banderas(_: *mut Sink, _: D2D1_PATH_SEGMENT) {}
unsafe extern "system" fn termina(_: *mut Sink, _: D2D1_FIGURE_END) {}
unsafe extern "system" fn cierra(_: *mut Sink) -> HRESULT {
    0
}
unsafe extern "system" fn empieza(yo: *mut Sink, p: D2D1_POINT_2F, _: D2D1_FIGURE_BEGIN) {
    unsafe { (*yo.cast::<Contorno>()).lineas.push(vec![(p.x, p.y)]) };
}
unsafe extern "system" fn rectas(yo: *mut Sink, p: *const D2D1_POINT_2F, n: u32) {
    unsafe {
        if let Some(l) = (*yo.cast::<Contorno>()).lineas.last_mut() {
            l.extend(std::slice::from_raw_parts(p, n as usize).iter().map(|p| (p.x, p.y)));
        }
    }
}
unsafe extern "system" fn curvas(yo: *mut Sink, c: *const D2D1_BEZIER_SEGMENT, n: u32) {
    unsafe {
        let Some(l) = (*yo.cast::<Contorno>()).lineas.last_mut() else { return };
        for c in std::slice::from_raw_parts(c, n as usize) {
            let p = *l.last().unwrap_or(&(0.0, 0.0));
            super::camino::curva(l, p, [(c.point1.x, c.point1.y), (c.point2.x, c.point2.y), (c.point3.x, c.point3.y)]);
        }
    }
}
