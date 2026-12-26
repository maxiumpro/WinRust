//! Text: DirectWrite lays out and draws each glyph once, in grey and at a quarter of a pixel, and the frame only copies them. GDI leaves it wide
//! and thin at these sizes. `dwrite.dll` is loaded on the first frame; hiding the window frees everything that was kept (the DLL stays: other
//! Windows code may be using it).
use super::{camino::Pt, cobertura::{raspa, tabla}, com::{Com, Contorno, Recogedor}, trazo::{Lienzo, Mascara}};
use crate::ui::Rgb;
use std::{collections::HashMap, ptr::{null, null_mut}};
use winapi::{
    Interface,
    shared::{guiddef::GUID, ntdef::HRESULT},
    um::{dwrite::*, dwrite_2::*, libloaderapi::*, unknwnbase::IUnknown},
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Familia {
    Titulo,
    Texto,
    /// Los iconos de Windows (Segoe Fluent Icons).
    Iconos,
}

/// Una letra: familia, alto en pixeles, peso y espacio extra entre letras.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tipo {
    pub familia: Familia,
    pub px: f32,
    pub peso: u16,
    pub aire: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Letra {
    pub(super) cara: u16,
    pub(super) id: u16,
    pub(super) x: f32,
    pub(super) y: f32,
}

/// Un texto ya acomodado, desde la línea base de su primer renglón.
#[derive(Default)]
pub struct Forma {
    pub ancho: f32,
    pub alto: f32,
    /// De arriba del primer renglón a su línea base.
    pub base: f32,
    pub(super) letras: Vec<Letra>,
    visto: u32,
}

struct Fuente {
    tipo: Tipo,
    formato: Com<IDWriteTextFormat>,
    puntos: Option<Com<IDWriteInlineObject>>,
    formas: HashMap<Box<str>, Forma>,
    /// El último cuadro que la usó.
    visto: u32,
}

/// Qué letra es una máscara: su cara, su número en ella, el alto en pixeles (como bits) y el cuarto de pixel donde cae.
type Marca = (u16, u16, u32, u8);

/// Cabe el texto en: lo que mida; ese ancho, y si no, puntos suspensivos; ese ancho, en los renglones que haga falta.
#[derive(Clone, Copy, PartialEq)]
pub enum Cabe {
    Todo,
    Corta(i32),
    Renglones(i32),
}

pub struct Motor {
    fuentes: Vec<Fuente>,
    caras: Vec<Com<IDWriteFontFace>>,
    marcas: HashMap<Marca, Mascara>,
    tablas: Vec<(Rgb, Box<[u8; 256]>)>,
    cifras: Option<Com<IDWriteTypography>>,
    familias: [Vec<u16>; 3],
    cuadro: u32,
    f: Com<IDWriteFactory2>,
}

impl Fuente {
    /// Lo que falta para escribir `s`: acomodado de nuevo, o el de antes.
    fn forma(&mut self, fabrica: &Com<IDWriteFactory2>, cifras: &Option<Com<IDWriteTypography>>, caras: &mut Vec<Com<IDWriteFontFace>>, cuadro: u32, s: &str, cabe: Cabe) -> &Forma {
        let clave: std::borrow::Cow<str> = match cabe {
            Cabe::Todo => s.into(),
            Cabe::Corta(w) => format!("{s}\u{1}{w}").into(),
            Cabe::Renglones(w) => format!("{s}\u{2}{w}").into(),
        };
        if !self.formas.contains_key(&*clave) {
            let f = self.acomoda(fabrica, cifras, caras, s, cabe).unwrap_or_default();
            self.formas.insert(clave.as_ref().into(), f);
        }
        let f = self.formas.get_mut(&*clave).unwrap();
        f.visto = cuadro;
        f
    }

    fn acomoda(&self, fabrica: &Com<IDWriteFactory2>, cifras: &Option<Com<IDWriteTypography>>, caras: &mut Vec<Com<IDWriteFontFace>>, s: &str, cabe: Cabe) -> Option<Forma> {
        let w: Vec<u16> = s.encode_utf16().collect();
        let n = w.len() as u32;
        let max = match cabe {
            Cabe::Todo => 1e5,
            Cabe::Corta(w) | Cabe::Renglones(w) => w.max(1) as f32,
        };
        let l = Com::pide(|p| unsafe { (*fabrica.0).CreateTextLayout(w.as_ptr(), n, self.formato.0, max, 1e5, p) })?;
        let mut m: DWRITE_TEXT_METRICS = unsafe { std::mem::zeroed() };
        let mut r = Recogedor::nuevo(caras);
        unsafe {
            (*l.0).SetWordWrapping(if matches!(cabe, Cabe::Renglones(_)) { DWRITE_WORD_WRAPPING_WRAP } else { DWRITE_WORD_WRAPPING_NO_WRAP });
            if let Some(c) = cifras {
                (*l.0).SetTypography(c.0, DWRITE_TEXT_RANGE { startPosition: 0, length: n });
            }
            if let (Cabe::Corta(_), Some(p)) = (cabe, &self.puntos) {
                (*l.0).SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, delimiter: 0, delimiterCount: 0 }, p.0);
            }
            (*l.0).GetMetrics(&mut m);
            (*l.0).Draw(null_mut(), r.como_com(), 0.0, 0.0);
        }
        // a lo que se escribe de derecha a izquierda no se le quita aire: sus letras van unidas
        let (mut letras, aire) = (r.letras, if r.al_reves { 0.0 } else { self.tipo.aire });
        let base = letras.first().map_or(0.0, |g| g.y);
        for (j, g) in letras.iter_mut().enumerate() {
            g.y -= base;
            g.x += aire * j as f32;
        }
        Some(Forma { ancho: m.widthIncludingTrailingWhitespace + aire * letras.len() as f32, alto: m.height, base, letras, visto: 0 })
    }
}

fn ancha(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Esta y «Segoe UI» es lo que hay en Windows 11 y en los anteriores.
fn hay_familia(f: &Com<IDWriteFactory2>, nombre: &[u16]) -> bool {
    let Some(todas) = Com::pide(|p| unsafe { (*f.0).GetSystemFontCollection(p, 0) }) else { return false };
    let (mut i, mut si) = (0, 0);
    unsafe { (*todas.0).FindFamilyName(nombre.as_ptr(), &mut i, &mut si) >= 0 && si != 0 }
}

/// Textos con más de esto en la memoria: se tiran los que el último cuadro no usó.
const FORMAS: usize = 900;
/// Lo mismo con las fuentes. Los tamaños que dependen del ancho de la ventana dejan una por cada uno mientras se arrastra su orilla.
const FUENTES: usize = 64;

/// El tamaño que cabe, en medios pixeles de la pantalla hacia abajo: así un número que se ajusta a su lugar pasa por pocos tamaños.
pub fn medio(px: f64, s: f64) -> f64 {
    (px * s * 2.0).floor() / 2.0 / s
}

type Crear = unsafe extern "system" fn(u32, *const GUID, *mut *mut IUnknown) -> HRESULT;

/// La función de `dwrite.dll`. La DLL se carga una sola vez por programa, aunque el motor se suelte y se rehaga al esconder la ventana.
fn crear() -> Option<Crear> {
    static CREAR: std::sync::OnceLock<Option<Crear>> = std::sync::OnceLock::new();
    *CREAR.get_or_init(|| unsafe {
        let dll = LoadLibraryExW(ancha("dwrite.dll").as_ptr(), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
        if dll.is_null() {
            return None;
        }
        let f = GetProcAddress(dll, c"DWriteCreateFactory".as_ptr());
        (!f.is_null()).then(|| std::mem::transmute::<*mut _, Crear>(f))
    })
}

impl Motor {
    pub fn nuevo() -> Option<Motor> {
        let crear = crear()?;
        unsafe {
            let f = Com::<IDWriteFactory2>::pide(|p| crear(DWRITE_FACTORY_TYPE_SHARED, &IDWriteFactory2::uuidof(), p.cast()))?;
            let cifras = Com::<IDWriteTypography>::pide(|p| (*f.0).CreateTypography(p));
            if let Some(c) = &cifras {
                for nombre in [DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES, DWRITE_FONT_FEATURE_TAG_KERNING] {
                    (*c.0).AddFontFeature(DWRITE_FONT_FEATURE { nameTag: nombre, parameter: 1 });
                }
            }
            let familias = [ancha("Segoe UI Variable Display"), ancha("Segoe UI Variable Text"), ancha(winrust_common::style::icon_face())];
            let familias = familias.map(|n| if hay_familia(&f, &n) { n } else { ancha("Segoe UI") });
            Some(Motor { fuentes: vec![], caras: vec![], marcas: HashMap::new(), tablas: vec![], cifras, familias, cuadro: 1, f })
        }
    }

    /// Empieza otro cuadro.
    pub fn cuadro(&mut self) {
        self.cuadro += 1;
        for f in &mut self.fuentes {
            if f.formas.len() > FORMAS {
                let c = self.cuadro;
                f.formas.retain(|_, v| v.visto + 2 >= c);
            }
        }
        if self.fuentes.len() > FUENTES {
            let c = self.cuadro;
            self.fuentes.retain(|f| f.visto + 2 >= c);
            let quedan: Vec<u32> = self.fuentes.iter().map(|f| f.tipo.px.to_bits()).collect();
            self.marcas.retain(|m, _| quedan.contains(&m.2));
        }
        if self.caras.len() > 60 || self.marcas.len() > 12_000 {
            // las caras se numeran: todo lo que las nombra se va junto
            self.fuentes.iter_mut().for_each(|f| f.formas.clear());
            self.marcas.clear();
            self.caras.clear();
        }
    }

    fn fuente(&mut self, t: Tipo) -> Option<usize> {
        if let Some(i) = self.fuentes.iter().position(|f| f.tipo == t) {
            self.fuentes[i].visto = self.cuadro;
            return Some(i);
        }
        let nombre = &self.familias[t.familia as usize];
        let formato = Com::pide(|p| unsafe { (*self.f.0).CreateTextFormat(nombre.as_ptr(), null_mut(), u32::from(t.peso), DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, t.px, ancha("").as_ptr(), p) })?;
        let puntos = Com::pide(|p| unsafe { (*self.f.0).CreateEllipsisTrimmingSign(formato.0, p) });
        self.fuentes.push(Fuente { tipo: t, formato, puntos, formas: HashMap::new(), visto: self.cuadro });
        Some(self.fuentes.len() - 1)
    }

    /// Lo acomoda, o lo trae si ya lo estaba.
    fn forma(&mut self, i: usize, s: &str, cabe: Cabe) -> &Forma {
        self.fuentes[i].forma(&self.f, &self.cifras, &mut self.caras, self.cuadro, s, cabe)
    }

    /// (ancho, alto, línea base) en pixeles.
    pub fn mide(&mut self, t: Tipo, s: &str, cabe: Cabe) -> (f32, f32, f32) {
        let Some(i) = self.fuente(t) else { return (0.0, 0.0, 0.0) };
        if es_cifra(s) && cabe == Cabe::Todo {
            let mut b = [0; 4];
            return s.chars().fold((0.0, 0.0, 0.0), |(w, ..), c| {
                let f = self.forma(i, c.encode_utf8(&mut b), Cabe::Todo);
                (w + f.ancho, f.alto, f.base)
            });
        }
        let f = self.forma(i, s, cabe);
        (f.ancho, f.alto, f.base)
    }

    /// Escribe `s` desde `x`, con la línea base en `y`. Devuelve su ancho.
    pub fn escribe(&mut self, l: &mut Lienzo, x: f32, y: i32, t: Tipo, s: &str, c: Rgb, cabe: Cabe) -> f32 {
        let Some(i) = self.fuente(t) else { return 0.0 };
        if es_cifra(s) && cabe == Cabe::Todo {
            // las cifras cambian cada segundo: se arman con las suyas, sin acomodar cada número
            let mut b = [0; 4];
            return s.chars().fold(0.0, |w, ch| w + self.pon(l, x + w, y, i, ch.encode_utf8(&mut b), c, cabe));
        }
        self.pon(l, x, y, i, s, c, cabe)
    }

    /// El contorno de un texto, desde su línea base, y su ancho: para dibujarlo girado o a cualquier tamaño.
    pub fn contorno(&mut self, t: Tipo, s: &str) -> (Vec<Vec<Pt>>, f32) {
        let Some(i) = self.fuente(t) else { return (vec![], 0.0) };
        self.forma(i, s, Cabe::Todo);
        let f = &self.fuentes[i].formas[s];
        let mut v = vec![];
        for g in &f.letras {
            let (mut c, cero) = (Contorno::nuevo(), 0f32);
            unsafe { (*self.caras[g.cara as usize].0).GetGlyphRunOutline(t.px, &g.id, &cero, null(), 1, 0, 0, c.como_com()) };
            v.extend(c.lineas.into_iter().map(|l| l.into_iter().map(|p| (p.0 + g.x, p.1 + g.y)).collect::<Vec<_>>()));
        }
        (v, f.ancho)
    }

    fn pon(&mut self, l: &mut Lienzo, x: f32, y: i32, i: usize, s: &str, c: Rgb, cabe: Cabe) -> f32 {
        if self.tablas.iter().all(|t| t.0 != c) {
            if self.tablas.len() > 40 {
                self.tablas.clear();
            }
            self.tablas.push((c, tabla(c)));
        }
        let Motor { marcas, tablas, caras, f, fuentes, cifras, cuadro, .. } = self;
        let tabla = tablas.iter().find(|t| t.0 == c).map(|t| &*t.1);
        let px = fuentes[i].tipo.px;
        let forma = fuentes[i].forma(f, cifras, caras, *cuadro, s, cabe);
        for g in &forma.letras {
            let cuartos = ((x + g.x) * 4.0).round() as i32;
            let (de, sub) = (cuartos >> 2, (cuartos & 3) as u8);
            let m = marcas.entry((g.cara, g.id, px.to_bits(), sub)).or_insert_with(|| raspa(f, &caras[g.cara as usize], g.id, px, f32::from(sub) / 4.0).unwrap_or_default());
            l.tinte(de, y + g.y.round() as i32, m, c, tabla);
        }
        forma.ancho
    }
}

fn es_cifra(s: &str) -> bool {
    !s.is_empty() && s.len() < 12 && s.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b','))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tipo(px: f32) -> Tipo {
        Tipo { familia: Familia::Texto, px, peso: 400, aire: 0.0 }
    }

    /// Los pixeles de `s` con ese motor.
    fn escrito(m: &mut Motor, px: f32, s: &str) -> Vec<u32> {
        let mut v = vec![0xFFFFFFu32; 160 * 120];
        let mut l = unsafe { Lienzo::nuevo(v.as_mut_ptr(), crate::ui::R::new(0, 0, 160, 120)) };
        m.escribe(&mut l, 4.0, 90, tipo(px), s, Rgb(0, 0, 0), Cabe::Todo);
        v
    }

    /// Con más de 256 tamaños guardados, cada letra sigue siendo la suya: antes, la clave de una se encimaba con la de la siguiente.
    #[test]
    fn mas_de_256_fuentes_sin_letras_cruzadas() {
        let mut m = Motor::nuevo().expect("DirectWrite");
        let tamano = |i: usize| 8.0 + i as f32 * 0.25;
        for i in 0..300 {
            escrito(&mut m, tamano(i), "abcdefgh");
        }
        assert_eq!(m.fuentes.len(), 300, "sin un cuadro de por medio no se tira ninguna");
        for i in [0, 1, 7, 43, 44, 255, 256, 257, 299] {
            let limpio = escrito(&mut Motor::nuevo().expect("DirectWrite"), tamano(i), "hgfedcba");
            assert!(limpio.iter().any(|p| *p != 0xFFFFFF) && escrito(&mut m, tamano(i), "hgfedcba") == limpio, "tamaño {}", tamano(i));
        }
    }

    #[test]
    fn las_fuentes_sin_uso_se_tiran_con_sus_letras() {
        let mut m = Motor::nuevo().expect("DirectWrite");
        for i in 0..1000 {
            m.cuadro();
            escrito(&mut m, 15.0, "fija 123");
            escrito(&mut m, 20.0 + i as f32 * 0.5, "123");
            assert!(m.fuentes.len() <= FUENTES + 2 && m.marcas.len() < 1500, "{} fuentes y {} letras", m.fuentes.len(), m.marcas.len());
        }
        let quedan: Vec<u32> = m.fuentes.iter().map(|f| f.tipo.px.to_bits()).collect();
        assert!(quedan.contains(&15f32.to_bits()), "la que se usa siempre se queda");
    }

    #[test]
    fn los_tamanos_que_se_ajustan_van_de_medio_en_medio() {
        assert_eq!((medio(40.0, 1.0), medio(23.99, 1.0), medio(24.6, 1.0)), (40.0, 23.5, 24.5));
        for s in [1.0, 1.25, 1.5] {
            for px in [13.0, 17.3, 111.9] {
                let m = medio(px, s);
                assert!(m <= px && px - m <= 0.5 / s + 1e-9 && (m * s * 2.0 - (m * s * 2.0).round()).abs() < 1e-9);
            }
        }
    }
}
