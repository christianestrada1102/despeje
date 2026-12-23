mod motor;
mod quitar;
mod ui;

use motor::{hace, tamano, App, Veredicto};

const AYUDA: &str = "despeje                          abre el panel
despeje lista [--sugeridas] [--json]
despeje ver ID
despeje recomendar ID \"motivo\"    deja una nota visible en el panel
despeje recomendar ID --borrar
despeje quitar ID... [--con-datos] [--confirmar]   sin --confirmar sólo muestra el plan";

fn fila(a: &App) { println!("{:10} {:28} {:>8} {:>8}  {}", format!("{:?}", a.veredicto).to_lowercase(), a.id, tamano(a.bytes_programa), tamano(a.bytes_datos), a.motivo); }

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let tiene = |x: &str| args.iter().any(|a| a == x);
    let falla = |m: String| { eprintln!("{m}"); std::process::ExitCode::FAILURE };
    let ids: Vec<&String> = args.iter().skip(1).filter(|a| !a.starts_with("--")).collect();
    match args.first().map(String::as_str) {
        None | Some("--captura") => return ui::abrir(args.get(1).cloned()),
        Some("lista") => {
            let mut v = motor::inventario();
            motor::guardar(&v);
            if tiene("--sugeridas") { v.retain(|a| a.veredicto == Veredicto::Sugerida); }
            if tiene("--json") { println!("{}", serde_json::to_string_pretty(&v).unwrap()); } else { v.iter().for_each(fila); }
        }
        Some("ver") => {
            let v = motor::inventario();
            let Some(a) = ids.first().and_then(|i| v.iter().find(|a| a.id == **i)) else { return falla("No encuentro esa app".into()) };
            println!("{}", serde_json::to_string_pretty(a).unwrap());
            if let Some(t) = a.ultima_senal { println!("última señal: {}", hace(t)); }
        }
        Some("recomendar") => {
            let Some(id) = ids.first() else { return falla(AYUDA.into()) };
            let mut n = motor::notas();
            if tiene("--borrar") { n.remove(*id); } else if let Some(t) = ids.get(1) {
                if !motor::inventario().iter().any(|a| a.id == **id) { return falla("No encuentro esa app".into()); }
                n.insert(id.to_string(), t.to_string());
            } else { return falla(AYUDA.into()); }
            let _ = std::fs::create_dir_all(motor::estado());
            if let Err(e) = std::fs::write(motor::estado().join("notas.json"), serde_json::to_vec_pretty(&n).unwrap()) { return falla(e.to_string()); }
        }
        Some("quitar") => {
            let v = motor::inventario();
            let mut el = vec![];
            for i in &ids { match v.iter().find(|a| a.id == **i) { Some(a) => el.push(a), None => return falla(format!("No encuentro {i}")) } }
            if el.is_empty() { return falla(AYUDA.into()); }
            let p = match quitar::planear(&el) { Ok(p) => p, Err(e) => return falla(e) };
            println!("Libera {}", tamano(p.bytes + if tiene("--con-datos") { p.bytes_datos } else { 0 }));
            for (n, b) in &p.salen { println!("  paquete   {n} ({})", tamano(*b)); }
            for r in &p.archivos { println!("  papelera  {}", r.display()); }
            for r in &p.datos { println!("  {}  {}", if tiene("--con-datos") { "papelera" } else { "se queda" }, r.display()); }
            if tiene("--confirmar") { if let Err(e) = quitar::ejecutar(&p, tiene("--con-datos")) { return falla(e); } println!("Listo"); }
            else { println!("Sólo es el plan. Para hacerlo: --confirmar"); }
        }
        _ => println!("{AYUDA}"),
    }
    std::process::ExitCode::SUCCESS
}
