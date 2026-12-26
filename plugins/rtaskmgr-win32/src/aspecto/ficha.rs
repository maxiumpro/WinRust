//! What the Performance page says about each device: WinRust already gathers it, and here it is split into a big number, figures and facts.
//! What the device does not report ("—") is left out.
use super::{colores::Tono, equipo, nombres::*, objetos::Objeto, procesos::velocidad};
use crate::{data::*, draw::*, model::dec};

/// Un renglón de la lista de equipos.
#[derive(Clone)]
pub struct Renglon {
    pub tono: Tono,
    pub nombre: String,
    pub detalle: String,
    pub numero: String,
    pub unidad: &'static str,
    /// Es un disco dentro de su grupo (DrivePool): va más adentro.
    pub adentro: bool,
}

/// El equipo abierto.
#[derive(Clone)]
pub struct Ficha {
    pub nombre: String,
    /// Las letras de un disco, junto a su nombre.
    pub letras: String,
    pub aparato: String,
    pub gran: (String, String),
    /// (letrero, número, unidad)
    pub cifras: Vec<(String, String, String)>,
    pub datos: Vec<(String, String)>,
    pub objeto: Objeto,
}

fn sin_letra() -> &'static str {
    t!("Без буквы", "No letter", ar: "بدون حرف", es: "Sin letra", pt: "Sem letra", fr: "Sans lettre", de: "Kein Buchstabe", uk: "Без літери")
}

fn disco(n: u32) -> String {
    tf!("Диск {n}", "Disk {n}", ar: "القرص {n}", es: "Disco {n}", pt: "Disco {n}", fr: "Disque {n}", de: "Datenträger {n}", ja: "ディスク {n}", zh: "磁盘 {n}", tw: "磁碟 {n}", tr: "Disk {n}", uk: "Диск {n}")
}

/// «Pool (H:)» → «Pool»: las letras van aparte.
fn sin_letras(titulo: &str) -> &str {
    titulo.split(['(', '（']).next().unwrap_or(titulo).trim_end()
}

/// El aparato, sin el «NVMe» que Windows le antepone a algunos discos como si fuera su marca: ya está en su tipo.
fn aparato(s: &str) -> String {
    let s = limpio(s);
    s.strip_prefix("NVMe ").filter(|r| !r.is_empty()).map(str::to_string).unwrap_or(s)
}

fn ultimo(q: &std::collections::VecDeque<f32>) -> f32 {
    q.back().copied().unwrap_or(0.0)
}

pub fn renglones(d: &Data, items: &[PerfItem]) -> Vec<Renglon> {
    items
        .iter()
        .map(|it| {
            let por_ciento = |v: f32| (dec(f64::from(v), 0), "%");
            let (nombre, detalle, (numero, unidad)) = match it.kind {
                PerfKind::Cpu => (it.title.clone(), it.line1.split("  ").nth(1).unwrap_or("").to_string(), por_ciento(ultimo(&d.series.cpu))),
                PerfKind::Mem => (it.title.clone(), it.graphs.first().map_or(String::new(), |g| g.right.clone()), por_ciento(d.mem_pct)),
                PerfKind::Pool(p) => {
                    let l = letras(&d.pools[p].letters);
                    (sin_letras(&it.title).into(), if l.is_empty() { sin_letra().into() } else { l }, por_ciento(d.pools[p].active))
                }
                PerfKind::Disk(i) | PerfKind::PoolMember(_, i) => {
                    let l = letras(&d.disks[i].letters);
                    (disco(d.disks[i].number), if l.is_empty() { sin_letra().into() } else { l }, por_ciento(d.disks[i].active))
                }
                PerfKind::Nic(i) => {
                    let v = enlace(d.nics[i].bw);
                    (it.title.clone(), if v.is_empty() { it.line1.clone() } else { v }, velocidad(d.nics[i].rx * 8.0 / 1e6))
                }
                PerfKind::Gpu(i) => (it.title.clone(), grafica_corta(&d.gpus[i].adapter.name), por_ciento(d.gpus[i].util)),
            };
            Renglon { tono: Tono::de_equipo(it.kind), nombre, detalle, numero, unidad, adentro: it.indent > 0 }
        })
        .collect()
}

/// ¿Sigue ahí? Un disco USB o un adaptador se pueden quitar mientras se ven.
pub fn existe(d: &Data, k: PerfKind) -> bool {
    perf_kinds(d).contains(&k)
}

pub fn ficha(d: &Data, it: &PerfItem) -> Ficha {
    let (mut cifras, mut datos) = (it.stats.clone(), it.facts.clone());
    let primera = cifras.first().map_or(String::new(), |s| s.1.clone());
    let (n, u) = partes(&primera);
    let mut gran = (n.to_string(), u.split(' ').next().unwrap_or("").to_string());
    let (mut nombre, mut suyas) = (it.big_title.clone(), String::new());
    let objeto = match it.kind {
        PerfKind::Cpu => {
            cifras = cifras.split_off(1.min(cifras.len())); // el uso ya está en grande
            let n = equipo::nucleos(d.cpu_count);
            let carga = |h: &usize| d.series.cores.get(*h).map_or(0.0, ultimo);
            Objeto::Cpu { nombre: procesador(&d.cpu_brand), nucleos: n.iter().map(|n| (n.e, n.hilos.iter().map(carga).collect())).collect() }
        }
        PerfKind::Mem => {
            let gb = |b: u64| (b as f64 / 1_073_741_824.0) as f32;
            let m: Vec<f32> = d.hw_mem.dimms.iter().filter(|m| m.size_mb > 0).map(|m| m.size_mb as f32 / 1024.0).collect();
            Objeto::Mem { modulos: if m.is_empty() { vec![gb(d.mem_total).max(1.0)] } else { m }, en_uso: gb(d.mem_used) }
        }
        PerfKind::Pool(p) => {
            let k = &d.pools[p];
            (nombre, suyas) = (sin_letras(&it.big_title).into(), letras(&k.letters));
            if cifras.len() == 4 {
                cifras = vec![cifras[2].clone(), cifras[3].clone(), cifras[1].clone()];
            }
            Objeto::Hdd { letras: suyas.clone(), marca: marca(&k.model), capacidad: capacidad(k.capacity) }
        }
        PerfKind::Disk(i) | PerfKind::PoolMember(_, i) => {
            let k = &d.disks[i];
            (nombre, suyas) = (disco(k.number), letras(&k.letters));
            if cifras.len() == 4 {
                cifras = vec![cifras[2].clone(), cifras[3].clone(), cifras[1].clone()]; // lectura, escritura y respuesta
            }
            if k.formatted == 0 && datos.len() >= 5 {
                datos.remove(1); // sin letra Windows no dice cuánto tiene formateado: «0 GB» sería mentira
            }
            let (letras, marca, capacidad) = (suyas.clone(), marca(&k.info.model), capacidad(k.info.capacity.max(k.formatted)));
            match (k.info.kind.as_str(), k.info.bus.as_str()) {
                ("HDD", _) => Objeto::Hdd { letras, marca, capacidad },
                (t, "USB" | "SD" | "MMC") if t != "SSD" => Objeto::Usb { letras, capacidad },
                _ => Objeto::Ssd { letras, marca, capacidad, actividad: k.active },
            }
        }
        PerfKind::Nic(i) => {
            cifras.reverse(); // recibir va primero, como el número grande
            datos.retain(|x| x.1 != it.device); // el adaptador ya está debajo del nombre
            let (n, u) = velocidad(d.nics[i].rx * 8.0 / 1e6);
            gran = (n, u.into());
            Objeto::Red
        }
        PerfKind::Gpu(i) => {
            cifras = cifras.split_off(1.min(cifras.len()));
            let g = &d.gpus[i];
            if g.adapter.npu {
                Objeto::Cpu { nombre: ("NPU".into(), String::new()), nucleos: vec![(false, vec![g.util]); 16] }
            } else {
                if !datos.is_empty() {
                    cifras.insert(0, datos.remove(0)); // la memoria dedicada, entre las cifras
                }
                if let Some(t) = cifras.pop() {
                    cifras.insert(0, t); // la temperatura, primero
                }
                Objeto::Gpu { nombre: grafica(&g.adapter.name), uso: g.util }
            }
        }
    };
    if d.ticks == 0 {
        gran = Default::default(); // todavía no llega la primera lectura: nada, y no un cero
    }
    let sin_puntos = |s: &str| s.trim_end_matches([':', '：']).trim_end().to_string();
    let hay = |v: &str| !v.is_empty() && v != "—" && !v.starts_with("—");
    Ficha {
        nombre,
        letras: suyas,
        aparato: aparato(&it.device),
        gran,
        cifras: cifras.iter().filter(|c| hay(&c.1)).map(|(k, v)| { let (n, u) = partes(v); (sin_puntos(k), miles(n).replace('/', " / "), u.to_string()) }).collect(),
        datos: datos.iter().filter(|c| hay(&c.1)).map(|(k, v)| (sin_puntos(k), v.clone())).collect(),
        objeto,
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::{gpu, hw, store::Settings};

    pub(in super::super) fn equipo() -> Data {
        let mut d = Data::new(Settings::default());
        d.ticks = 1;
        let disk = |number, letters: &str, model: &str, kind: &str, bus: &str| DiskState {
            number, letters: letters.into(), info: hw::DiskInfo { number, model: model.into(), kind: kind.into(), bus: bus.into(), capacity: 2_000_398_934_016, formatted: 0 },
            formatted: 1 << 40, active: 8.0, rd: 0.0, wr: 0.0, ms: 0.0, s_active: Default::default(), s_rd: Default::default(), s_wr: Default::default(),
        };
        d.disks = vec![disk(0, "C:", "Samsung SSD 990 EVO 1TB", "SSD", "NVMe"), disk(1, " H:  K: ", "", "HDD", "SATA"), disk(2, "", "Seagate ST2000DM008", "HDD", "SATA"), disk(3, "P:", "SanDisk Cruzer", "", "USB")];
        d.nics = vec![NicState { name: "Realtek Gaming 2.5GbE Family Controller".into(), rx: 1_000_000.0, tx: 0.0, bw: 2.5e9, s_rx: Default::default(), s_tx: Default::default() }];
        let g = |temp| GpuState { adapter: gpu::Adapter { name: "AMD Radeon RX 7800 XT".into(), vendor: 0x1002, luid: (1, 0), dedicated: 16 << 30, shared: 16 << 30, ..Default::default() }, reg: Default::default(), util: 46.0, ded_used: 0, shr_used: 0, temp, series: Default::default() };
        let mut npu = g(None);
        npu.adapter.npu = true;
        d.gpus = vec![g(Some(52.0)), g(None), npu];
        d
    }

    #[test]
    fn un_disco_sin_letra_no_lleva_parentesis() {
        let d = equipo();
        let items = perf_items_for(&d, None);
        let r = renglones(&d, &items);
        assert_eq!(r.iter().skip(2).take(4).map(|r| (r.nombre.as_str(), r.detalle.as_str())).collect::<Vec<_>>(), [("Диск 0", "C:"), ("Диск 1", "H: K:"), ("Диск 2", "Без буквы"), ("Диск 3", "P:")]);
        assert_eq!((r[6].detalle.as_str(), r[6].numero.as_str(), r[7].detalle.as_str()), ("2,5 Гбит/с", "8,0", "RX 7800 XT"));
        let f = ficha(&d, &items[4]);
        assert_eq!((f.nombre.as_str(), f.letras.as_str(), f.gran.0.as_str()), ("Диск 2", "", "8"));
        assert_eq!(f.objeto, Objeto::Hdd { letras: "".into(), marca: "Seagate".into(), capacidad: "2 ТБ".replace("ТБ", "TB") });
        assert_eq!((aparato("NVMe Samsung SSD 990"), aparato("NVMe")), ("Samsung SSD 990".into(), "NVMe".into()));
        assert!(matches!(ficha(&d, &items[2]).objeto, Objeto::Ssd { .. }) && matches!(ficha(&d, &items[5]).objeto, Objeto::Usb { .. }));
    }

    #[test]
    fn lo_que_no_se_reporta_se_omite() {
        let d = equipo();
        let items = perf_items_for(&d, None);
        let (con, sin) = (ficha(&d, &items[7]), ficha(&d, &items[8]));
        assert_eq!((con.cifras[0].1.as_str(), con.cifras[0].2.as_str()), ("52", "°C"));
        assert_eq!(sin.cifras.len(), con.cifras.len() - 1, "sin temperatura");
        let mut e = equipo();
        e.disks[2].formatted = 0;
        assert_eq!(ficha(&e, &perf_items_for(&e, None)[4]).datos.len(), ficha(&d, &items[4]).datos.len() - 1, "sin lo formateado");
        assert!(matches!(ficha(&d, &items[9]).objeto, Objeto::Cpu { nombre, .. } if nombre.0 == "NPU"));
        for f in items.iter().map(|i| ficha(&d, i)) {
            assert!(f.datos.iter().all(|x| x.1 != "—" && !x.0.ends_with(':')) && f.cifras.iter().all(|c| c.1 != "—"));
            assert!(!f.gran.0.is_empty());
        }
        assert_eq!(ficha(&d, &items[1]).objeto, Objeto::Mem { modulos: ficha_modulos(&d), en_uso: 0.0 });
    }

    fn ficha_modulos(d: &Data) -> Vec<f32> {
        let m: Vec<f32> = d.hw_mem.dimms.iter().filter(|m| m.size_mb > 0).map(|m| m.size_mb as f32 / 1024.0).collect();
        if m.is_empty() { vec![1.0] } else { m }
    }

    /// Se quitó el disco USB que se estaba viendo: en su lugar queda la CPU, completa. Y con cualquiera incompleto se arma la ficha.
    #[test]
    fn el_equipo_abierto_puede_desaparecer() {
        let d = equipo();
        let items = perf_items_for(&d, Some(PerfKind::Disk(99)));
        assert_eq!(ficha(&d, &items[0]).cifras.len(), ficha(&d, &perf_items_for(&d, None)[0]).cifras.len());
        items.iter().for_each(|it| drop(ficha(&d, it)));
        assert!(items.iter().all(|it| existe(&d, it.kind)));
        assert!([PerfKind::Disk(4), PerfKind::Nic(1), PerfKind::Gpu(3)].iter().all(|k| !existe(&d, *k)));
    }

    #[test]
    fn nada_de_lo_que_hoy_se_ensena_se_pierde() {
        let d = equipo();
        for it in perf_items_for(&d, None) {
            let f = ficha(&d, &it);
            let hay = |v: &&(String, String)| v.1 != "—";
            let antes = it.stats.iter().filter(hay).count() + it.facts.iter().filter(hay).count();
            // el uso va en grande, o el nombre del adaptador debajo del de la red
            let aparte = usize::from(it.kind != PerfKind::Mem);
            assert_eq!(f.cifras.len() + f.datos.len() + aparte, antes, "{:?}", it.kind);
        }
    }
}
