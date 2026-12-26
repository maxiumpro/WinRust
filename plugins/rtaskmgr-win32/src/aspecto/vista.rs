//! What this look remembers between window messages, apart from `Ui`.
use std::cell::Cell;

thread_local! {
    static ACTIVO: Cell<bool> = const { Cell::new(false) };
    static SIN_LETRA: Cell<bool> = const { Cell::new(false) };
    static BUSCA: Cell<bool> = const { Cell::new(false) };
    static TONO: Cell<super::Tono> = const { Cell::new(super::Tono::Cpu) };
    static ALINEA: Cell<u32> = const { Cell::new(0) };
    /// (botón de la ventana bajo el ratón, el que está apretado) como códigos HT*; 0: ninguno.
    static BOTONES: Cell<(u32, u32)> = const { Cell::new((0, 0)) };
}

/// No se pudo cargar DirectWrite: este aspecto no se vuelve a intentar.
pub fn sin_letra() -> bool {
    SIN_LETRA.get()
}

pub fn poner_sin_letra() {
    SIN_LETRA.set(true);
}

/// ¿Se pinta con el aspecto nuevo? Lo decide `App::ajusta_aspecto`.
pub fn activo() -> bool {
    ACTIVO.get()
}

/// true si cambió.
pub fn poner_activo(si: bool) -> bool {
    ACTIVO.replace(si) != si
}

/// El usuario abrió el campo de búsqueda con la lupa o el atajo.
pub fn busca_abierta() -> bool {
    BUSCA.get()
}

pub fn abrir_busca(si: bool) {
    BUSCA.set(si);
}

/// Banderas extra para el siguiente menú (`TPM_*`); se gastan al leerlas.
pub fn alinea_menu() -> u32 {
    ALINEA.replace(0)
}

pub fn alinear_menu(banderas: u32) {
    ALINEA.set(banderas);
}

pub fn botones() -> (u32, u32) {
    BOTONES.get()
}

/// true si cambió.
pub fn poner_botones(v: (u32, u32)) -> bool {
    BOTONES.replace(v) != v
}

thread_local! {
    static LISTA: Cell<i32> = const { Cell::new(0) };
}

/// Cuánto se desplazó la lista de equipos, cuando no caben ni apretados.
pub fn lista_desplazada() -> i32 {
    LISTA.get()
}

pub fn desplazar_lista(y: i32) {
    LISTA.set(y);
}

/// El recurso que pinta la ventana ahora mismo.
pub fn tono() -> super::Tono {
    TONO.get()
}

/// true si cambió.
pub fn poner_tono(t: super::Tono) -> bool {
    TONO.replace(t) != t
}

thread_local! {
    static CERRADA: Cell<Option<std::time::Instant>> = const { Cell::new(None) };
}

/// El campo perdió el teclado estando vacío: se cierra.
pub fn cierra_sola() {
    BUSCA.set(false);
    CERRADA.set(Some(std::time::Instant::now()));
}

/// Se acaba de cerrar por el mismo clic que toca la lupa: ese clic no la vuelve a abrir.
pub fn recien_cerrada() -> bool {
    CERRADA.take().is_some_and(|t| t.elapsed().as_millis() < 250)
}
