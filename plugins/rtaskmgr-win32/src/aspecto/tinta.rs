//! What the drawings are painted with: flat colours and gradients, and the transform that moves, scales and rotates them.
use super::camino::Pt;
use crate::ui::Rgb;

/// Paradas de un degradado: dónde (0 a 1), color y opacidad.
pub type Paradas = Vec<(f32, Rgb, f32)>;

#[derive(Clone)]
pub enum Tinta {
    Lisa(Rgb, f32),
    /// Las paradas y su eje (x1, y1, x2, y2), en partes de la caja de la forma, como en SVG.
    Degradado(Paradas, [f32; 4]),
}

impl Tinta {
    /// De arriba abajo.
    pub fn baja(p: &[(f32, Rgb)]) -> Tinta {
        Tinta::eje(p, [0.0, 0.0, 0.0, 1.0])
    }

    pub fn eje(p: &[(f32, Rgb)], eje: [f32; 4]) -> Tinta {
        Tinta::Degradado(p.iter().map(|p| (p.0, p.1, 1.0)).collect(), eje)
    }

    /// La misma, con otra opacidad encima.
    pub fn con(&self, q: f32) -> Tinta {
        match self {
            Tinta::Lisa(c, a) => Tinta::Lisa(*c, a * q),
            Tinta::Degradado(p, e) => Tinta::Degradado(p.iter().map(|p| (p.0, p.1, p.2 * q)).collect(), *e),
        }
    }
}

/// x' = a·x + c·y + e;  y' = b·x + d·y + f.
#[derive(Clone, Copy)]
pub struct Matriz(pub [f32; 6]);

impl Matriz {
    /// Primero `o` y luego esta.
    pub fn con(self, o: Matriz) -> Matriz {
        let ([a, b, c, d, e, f], [g, h, i, j, k, l]) = (self.0, o.0);
        Matriz([a * g + c * h, b * g + d * h, a * i + c * j, b * i + d * j, a * k + c * l + e, b * k + d * l + f])
    }

    pub fn punto(self, p: Pt) -> Pt {
        let [a, b, c, d, e, f] = self.0;
        (a * p.0 + c * p.1 + e, b * p.0 + d * p.1 + f)
    }

    pub fn inversa(self) -> Matriz {
        let [a, b, c, d, e, f] = self.0;
        let n = 1.0 / (a * d - b * c);
        Matriz([d * n, -b * n, -c * n, a * n, (c * f - d * e) * n, (b * e - a * f) * n])
    }

    pub fn mueve(x: f32, y: f32) -> Matriz {
        Matriz([1.0, 0.0, 0.0, 1.0, x, y])
    }

    pub fn escala(k: f32) -> Matriz {
        Matriz([k, 0.0, 0.0, k, 0.0, 0.0])
    }

    /// `grados` alrededor de (x, y).
    pub fn gira(grados: f32, x: f32, y: f32) -> Matriz {
        let (s, c) = grados.to_radians().sin_cos();
        Matriz::mueve(x, y).con(Matriz([c, s, -s, c, 0.0, 0.0])).con(Matriz::mueve(-x, -y))
    }
}
