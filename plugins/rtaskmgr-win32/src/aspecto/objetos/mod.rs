//! The objects, one per resource. Each is drawn once per resource, theme and scale; on top of it only the lights that show live data are painted
//! again: cores, memory chips, the SSD light and the GPU bar.
use super::{colores::Paleta, dibujante::{Dibujante, Matriz, Tinta}, letra::Motor, trazo::Imagen};
use crate::ui::Rgb;

mod cpu;
mod disco;
mod gpu;
mod mem;
mod red;

/// Qué se dibuja, con lo que el equipo reporta. Un texto vacío no se dibuja.
#[derive(Clone, PartialEq, Debug)]
pub enum Objeto {
    /// Familia y modelo; por núcleo, si es de eficiencia y la carga de cada hilo (0 a 100).
    Cpu { nombre: (String, String), nucleos: Vec<(bool, Vec<f32>)> },
    /// Los GB de cada módulo y los que están en uso.
    Mem { modulos: Vec<f32>, en_uso: f32 },
    Ssd { letras: String, marca: String, capacidad: String, actividad: f32 },
    Hdd { letras: String, marca: String, capacidad: String },
    Usb { letras: String, capacidad: String },
    Red,
    Gpu { nombre: String, uso: f32 },
}

pub const BLANCO: Rgb = Rgb(255, 255, 255);
const METAL: [(f32, Rgb); 5] = [(0.0, Rgb(0xfb, 0xfc, 0xfd)), (0.18, Rgb(0xdf, 0xe3, 0xe8)), (0.52, Rgb(0xb9, 0xbf, 0xc8)), (0.8, Rgb(0xcf, 0xd4, 0xda)), (1.0, Rgb(0x8f, 0x97, 0xa2))];
const ORO: [(f32, Rgb); 3] = [(0.0, Rgb(0xfb, 0xe7, 0xa6)), (0.45, Rgb(0xd9, 0xae, 0x4c)), (1.0, Rgb(0x9a, 0x71, 0x22))];

/// El metal, con la luz desde arriba a la izquierda: hasta dónde llega el degradado a lo ancho.
fn metal(x: f32) -> Tinta {
    Tinta::eje(&METAL, [0.0, 0.0, x, 1.0])
}

fn oro() -> Tinta {
    Tinta::baja(&ORO)
}

fn hex(c: u32) -> Rgb {
    Rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

fn liso(c: Rgb) -> Tinta {
    Tinta::Lisa(c, 1.0)
}

fn blanco(q: f32) -> Tinta {
    Tinta::Lisa(BLANCO, q)
}

impl Objeto {
    /// La parte de su lienzo de 380 × 262 (y lo que se sale) que ocupa: x0, y0, x1, y1.
    fn caja(&self) -> [f32; 4] {
        match self {
            Objeto::Cpu { .. } => [28.0, 12.0, 352.0, 258.0],
            Objeto::Mem { .. } => [8.0, 2.0, 370.0, 265.0],
            Objeto::Ssd { .. } => [14.0, 42.0, 388.0, 236.0],
            Objeto::Hdd { .. } => [86.0, 0.0, 326.0, 263.0],
            Objeto::Usb { .. } => [110.0, 12.0, 302.0, 256.0],
            Objeto::Red => [160.0, -34.0, 290.0, 206.0],
            Objeto::Gpu { .. } => [0.0, 4.0, 380.0, 232.0],
        }
    }

    fn fijo(&self, d: &mut Dibujante, p: &Paleta) {
        match self {
            Objeto::Cpu { nombre, .. } => cpu::fijo(d, p, nombre),
            Objeto::Mem { modulos, .. } => mem::fijo(d, p, modulos.len()),
            Objeto::Ssd { letras, marca, capacidad, .. } => disco::ssd(d, p, letras, marca, capacidad),
            Objeto::Hdd { letras, marca, capacidad } => disco::hdd(d, p, letras, marca, capacidad),
            Objeto::Usb { letras, capacidad } => disco::usb(d, p, letras, capacidad),
            Objeto::Red => red::fijo(d, p),
            Objeto::Gpu { nombre, .. } => gpu::fijo(d, p, nombre),
        }
    }

    fn luces(&self, d: &mut Dibujante, p: &Paleta) {
        match self {
            Objeto::Cpu { nucleos, .. } => cpu::luces(d, p, nucleos),
            Objeto::Mem { modulos, en_uso } => mem::luces(d, p, modulos, *en_uso),
            Objeto::Ssd { actividad, .. } => disco::luz(d, p, *actividad),
            Objeto::Gpu { uso, .. } => gpu::luces(d, p, *uso),
            _ => {}
        }
    }

    /// Lo mismo con el dato en cero: dos que solo cambian en eso comparten el dibujo fijo.
    fn apagado(&self) -> Objeto {
        let mut o = self.clone();
        match &mut o {
            Objeto::Cpu { nucleos, .. } => nucleos.iter_mut().flat_map(|n| &mut n.1).for_each(|v| *v = 0.0),
            Objeto::Mem { en_uso, .. } => *en_uso = 0.0,
            Objeto::Ssd { actividad, .. } => *actividad = 0.0,
            Objeto::Gpu { uso, .. } => *uso = 0.0,
            _ => {}
        }
        o
    }
}

/// El dibujo guardado del equipo que se ve: el fijo y el que ya lleva sus luces.
pub struct Dibujo {
    fijo: Imagen,
    listo: Imagen,
    /// De qué son: el objeto apagado, su escala y sus colores.
    de: (Objeto, f32, Paleta),
    /// Con qué dato se pintaron las luces.
    luces: Option<Objeto>,
}

impl Dibujo {
    /// El dibujo de `o` a `k` pixeles por unidad y dónde va su esquina respecto al origen del lienzo. Aprovecha el `antes` que sirva.
    pub fn trae<'a>(antes: &'a mut Option<Dibujo>, o: &Objeto, p: &Paleta, k: f32, motor: &mut Motor) -> (&'a Imagen, i32, i32) {
        let [x0, y0, x1, y1] = o.caja();
        let (x, y) = ((x0 * k).floor(), (y0 * k).floor());
        let m = Matriz::mueve(-x, -y).con(Matriz::escala(k));
        let de = (o.apagado(), k, *p);
        if antes.as_ref().is_none_or(|a| a.de != de) {
            *antes = None; // se suelta antes de pedir el otro
            let (w, h) = ((x1 * k).ceil() as i32 - x as i32, (y1 * k).ceil() as i32 - y as i32);
            let vacia = || Imagen { w, h, px: vec![0; (w * h).max(0) as usize].into() };
            let mut fijo = vacia();
            o.fijo(&mut Dibujante::nuevo(&mut fijo, m, motor), p);
            *antes = Some(Dibujo { fijo, listo: vacia(), luces: None, de });
        }
        let a = antes.as_mut().unwrap();
        if a.luces.as_ref() != Some(o) {
            a.listo.px.copy_from_slice(&a.fijo.px);
            o.luces(&mut Dibujante::nuevo(&mut a.listo, m, motor), p);
            a.luces = Some(o.clone());
        }
        (&a.listo, x as i32, y as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::{super::colores::{Tono, paleta}, *};

    fn todos() -> Vec<(Tono, Objeto)> {
        let t = |s: &str| s.to_string();
        vec![
            (Tono::Cpu, Objeto::Cpu { nombre: (t("CORE i9"), t("13900K")), nucleos: (0..24).map(|i| (i >= 8, vec![i as f32 * 4.0; if i < 8 { 2 } else { 1 }])).collect() }),
            (Tono::Mem, Objeto::Mem { modulos: vec![8.0; 4], en_uso: 21.3 }),
            (Tono::Disk, Objeto::Ssd { letras: t("H: K: L: M: N:"), marca: t("Samsung 990 EVO"), capacidad: t("1 TB"), actividad: 40.0 }),
            (Tono::Disk, Objeto::Hdd { letras: t("K:"), marca: t("Seagate"), capacidad: t("2 TB") }),
            (Tono::Disk, Objeto::Usb { letras: t("P:"), capacidad: t("64 GB") }),
            (Tono::Net, Objeto::Red),
            (Tono::Gpu, Objeto::Gpu { nombre: t("RADEON RX 7800 XT"), uso: 46.0 }),
        ]
    }

    /// En la orilla de la imagen no queda nada cortado, salvo el cable, que entra por arriba de la ventana.
    #[test]
    fn cada_objeto_cabe_entero_en_su_caja() {
        let mut motor = Motor::nuevo().expect("DirectWrite");
        for (tono, o) in todos() {
            for k in [0.5, 330.0 / 380.0, 1.5] {
                let mut g = None;
                let (im, _, _) = Dibujo::trae(&mut g, &o, &paleta(tono, false), k, &mut motor);
                let (w, h) = (im.w as usize, im.h as usize);
                let alfa = |x: usize, y: usize| im.px[y * w + x] >> 24;
                assert!((0..w).any(|x| (0..h).any(|y| alfa(x, y) == 255)), "{o:?} vacío");
                let arriba = if o == Objeto::Red { 0 } else { (0..w).map(|x| alfa(x, 0)).max().unwrap() };
                let otras = (0..w).map(|x| alfa(x, h - 1)).chain((0..h).flat_map(|y| [alfa(0, y), alfa(w - 1, y)])).max().unwrap();
                assert!(arriba < 40 && otras < 40, "{o:?} a {k}: se corta ({arriba}, {otras})");
            }
        }
    }

    #[test]
    fn las_luces_cambian_sin_rehacer_lo_fijo_y_sin_dato_se_ve_completo() {
        let mut motor = Motor::nuevo().expect("DirectWrite");
        for (tono, o) in todos() {
            let p = paleta(tono, true);
            let mut g = None;
            let con = Dibujo::trae(&mut g, &o, &p, 0.8, &mut motor).0.px.clone();
            let fijo = g.as_ref().unwrap().fijo.px.as_ptr();
            let sin = Dibujo::trae(&mut g, &o.apagado(), &p, 0.8, &mut motor).0.px.clone();
            assert_eq!(g.as_ref().unwrap().fijo.px.as_ptr(), fijo, "{o:?}: el fijo se conserva");
            assert_eq!(con != sin, o != o.apagado(), "{o:?}");
            let lleno = |v: &[u32]| v.iter().filter(|p| *p >> 24 == 255).count();
            assert!(lleno(&sin) * 100 >= lleno(&con) * 99, "{o:?}: apagado sigue entero");
        }
    }
}
