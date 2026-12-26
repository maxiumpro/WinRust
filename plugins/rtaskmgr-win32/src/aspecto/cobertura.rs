//! How much of each pixel a glyph covers, and the correction that makes text look just as heavy on light and on dark.
use super::{com::Com, trazo::Mascara};
use crate::ui::Rgb;
use std::ptr::null;
use winapi::{shared::windef::RECT, um::{dcommon::DWRITE_MEASURING_MODE_NATURAL, dwrite::*, dwrite_1::*, dwrite_2::*}};

/// La cobertura de una letra a ese corrimiento.
pub fn raspa(f: &Com<IDWriteFactory2>, cara: &Com<IDWriteFontFace>, id: u16, px: f32, sub: f32) -> Option<Mascara> {
    let cero = 0f32;
    let run = DWRITE_GLYPH_RUN { fontFace: cara.0, fontEmSize: px, glyphCount: 1, glyphIndices: &id, glyphAdvances: &cero, glyphOffsets: null(), isSideways: 0, bidiLevel: 0 };
    unsafe {
        let a = Com::pide(|p| (*f.0).CreateGlyphRunAnalysis(&run, null(), DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC, DWRITE_MEASURING_MODE_NATURAL, DWRITE_GRID_FIT_MODE_DEFAULT, DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE, sub, 0.0, p))?;
        let mut r: RECT = std::mem::zeroed();
        if (*a.0).GetAlphaTextureBounds(DWRITE_TEXTURE_ALIASED_1x1, &mut r) < 0 || r.right <= r.left || r.bottom <= r.top {
            return None;
        }
        let mut m = Mascara::vacia(r.right - r.left, r.bottom - r.top);
        (m.x, m.y) = (r.left, r.top);
        ((*a.0).CreateAlphaTexture(DWRITE_TEXTURE_ALIASED_1x1, &r, m.a.as_mut_ptr(), m.a.len() as u32) >= 0).then_some(m)
    }
}

/// Cuánto se engruesa la letra oscura sobre claro: medido contra el mismo texto en un navegador.
const FUERZA: f32 = 1.0;

/// La cobertura que hace que ese color se vea igual de grueso sobre claro y sobre oscuro: contraste y gama sRGB, como los navegadores.
pub fn tabla(c: Rgb) -> Box<[u8; 256]> {
    let lineal = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    let curva = |v: f32| if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    let src = curva(0.2126 * lineal(f32::from(c.0) / 255.0) + 0.7152 * lineal(f32::from(c.1) / 255.0) + 0.0722 * lineal(f32::from(c.2) / 255.0));
    let dst = 1.0 - src;
    let (ls, ld) = (lineal(src), lineal(dst));
    let fuerza = FUERZA * ld;
    Box::new(std::array::from_fn(|i| {
        let a = i as f32 / 255.0;
        let a = a + (1.0 - a) * fuerza * a;
        let r = if (dst - src).abs() < 1.0 / 256.0 { a } else { (curva(ls * a + ld * (1.0 - a)) - dst) / (src - dst) };
        (r * 255.0 + 0.5).clamp(0.0, 255.0) as u8
    }))
}
