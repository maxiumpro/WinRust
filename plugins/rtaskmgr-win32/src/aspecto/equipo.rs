//! The cores of the processor: which logical processors share one, and which are performance or efficiency cores.
use crate::hw::CoreKind;
use std::sync::OnceLock;
use windows_sys::Win32::System::SystemInformation::{GetSystemCpuSetInformation, SYSTEM_CPU_SET_INFORMATION};

#[derive(Clone, PartialEq, Debug)]
pub struct Nucleo {
    /// Sus procesadores lógicos, por número.
    pub hilos: Vec<usize>,
    /// De eficiencia, en un procesador con núcleos de dos clases.
    pub e: bool,
}

/// `(grupo, lógico, núcleo, clase)` de cada procesador lógico.
fn agrupa(cpus: &[(u16, u8, u8, u8)]) -> Vec<Nucleo> {
    let mayor = cpus.iter().map(|c| c.3).max().unwrap_or(0);
    let mut v: Vec<((u16, u8), Nucleo)> = vec![];
    for &(grupo, logico, nucleo, clase) in cpus {
        let n = usize::from(grupo) * 64 + usize::from(logico);
        match v.iter_mut().find(|x| x.0 == (grupo, nucleo)) {
            Some(x) => x.1.hilos.push(n),
            None => v.push(((grupo, nucleo), Nucleo { hilos: vec![n], e: clase < mayor })),
        }
    }
    let mut v: Vec<Nucleo> = v.into_iter().map(|x| x.1).collect();
    v.iter_mut().for_each(|n| n.hilos.sort_unstable());
    v.sort_by_key(|n| (n.e, n.hilos[0]));
    v
}

fn lee() -> Vec<Nucleo> {
    let mut largo = 0u32;
    unsafe { GetSystemCpuSetInformation(std::ptr::null_mut(), 0, &mut largo, std::ptr::null_mut(), 0) };
    let mut b = vec![0u64; largo as usize / 8 + 1];
    if unsafe { GetSystemCpuSetInformation(b.as_mut_ptr().cast(), (b.len() * 8) as u32, &mut largo, std::ptr::null_mut(), 0) } == 0 {
        return vec![];
    }
    let (mut cpus, mut i, largo) = (vec![], 0, (largo as usize).min(b.len() * 8));
    while i + size_of::<SYSTEM_CPU_SET_INFORMATION>() <= largo {
        let c = unsafe { std::ptr::read_unaligned(b.as_ptr().cast::<u8>().add(i).cast::<SYSTEM_CPU_SET_INFORMATION>()) };
        if c.Size == 0 {
            break;
        }
        if c.Type == 0 {
            let s = unsafe { c.Anonymous.CpuSet };
            cpus.push((s.Group, s.LogicalProcessorIndex, s.CoreIndex, s.EfficiencyClass));
        }
        i += c.Size as usize;
    }
    agrupa(&cpus)
}

/// Los de este equipo, primero los de rendimiento. Si Windows no lo dice, uno por cada procesador lógico.
pub fn nucleos(logicos: usize) -> &'static [Nucleo] {
    static N: OnceLock<Vec<Nucleo>> = OnceLock::new();
    N.get_or_init(|| {
        let v = lee();
        if v.is_empty() { (0..logicos.max(1)).map(|i| Nucleo { hilos: vec![i], e: false }).collect() } else { v }
    })
}

/// Cómo se llama cada procesador lógico en la cuadrícula: «P3», «E12» o «LP1» si hay de varias clases; si no, su número. `clases`: la de cada
/// procesador lógico según WinRust.
pub fn letreros(n: &[Nucleo], logicos: usize, clases: Option<&[CoreKind]>) -> Vec<String> {
    let mut v: Vec<String> = (0..logicos).map(|i| i.to_string()).collect();
    let de = |c: &Nucleo| match clases.and_then(|k| k.get(*c.hilos.first()?)) {
        Some(CoreKind::LowPower) => "LP",
        Some(CoreKind::Eff) => "E",
        Some(CoreKind::Perf) => "P",
        None => if c.e { "E" } else { "P" },
    };
    if clases.is_some() || n.iter().any(|n| n.e) {
        for letra in ["P", "E", "LP"] {
            for (i, c) in n.iter().filter(|c| de(c) == letra).enumerate() {
                for h in c.hilos.iter().filter(|h| **h < logicos) {
                    v[*h] = format!("{letra}{}", i + 1);
                }
            }
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hibrida_con_dos_hilos_en_los_p() {
        let cpus: Vec<_> = (0..32u8).map(|i| if i < 16 { (0, i, i & !1, 1) } else { (0, i, i, 0) }).collect();
        let n = agrupa(&cpus);
        assert_eq!((n.len(), n.iter().filter(|n| n.e).count()), (24, 16));
        assert_eq!((n[1].hilos.clone(), n[8].hilos.clone()), (vec![2, 3], vec![16]));
        let l = letreros(&n, 32, None);
        assert_eq!((l[0].as_str(), l[1].as_str(), l[15].as_str(), l[16].as_str(), l[31].as_str()), ("P1", "P1", "P8", "E1", "E16"));
    }

    #[test]
    fn los_de_bajo_consumo_se_cuentan_aparte() {
        let n = agrupa(&[(0, 0, 0, 2), (0, 1, 0, 2), (0, 2, 2, 1), (0, 3, 3, 1), (0, 4, 4, 0)]);
        let k = [CoreKind::Perf, CoreKind::Perf, CoreKind::Eff, CoreKind::Eff, CoreKind::LowPower];
        assert_eq!(letreros(&n, 5, Some(&k)), ["P1", "P1", "E1", "E2", "LP1"]);
        assert_eq!(letreros(&n, 5, Some(&k[..2])), ["P1", "P1", "E1", "E2", "E3"], "de los que no se sabe, por su clase");
    }

    #[test]
    fn sin_clases_ni_limite_de_sesenta_y_cuatro() {
        let cpus: Vec<_> = (0..2u16).flat_map(|g| (0..64u8).map(move |i| (g, i, i & !1, 0))).collect();
        let n = agrupa(&cpus);
        assert_eq!(n.len(), 64);
        assert!(n.iter().all(|n| !n.e && n.hilos.len() == 2));
        assert_eq!(n[63].hilos, [126, 127]);
        assert_eq!(letreros(&n, 4, None), ["0", "1", "2", "3"]);
        assert!(agrupa(&[]).is_empty());
    }

    #[test]
    fn los_de_esta_pc_cubren_todos_sus_procesadores() {
        let total = std::thread::available_parallelism().map_or(1, |n| n.get());
        let n = nucleos(total);
        let mut v: Vec<usize> = n.iter().flat_map(|n| n.hilos.clone()).collect();
        v.sort_unstable();
        v.dedup();
        assert_eq!(v.len(), n.iter().map(|n| n.hilos.len()).sum::<usize>(), "ninguno repetido");
        assert!(!v.is_empty());
    }
}
