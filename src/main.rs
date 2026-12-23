mod idioma;
mod motor;
mod quitar;
mod ui;

use idioma::t;
use motor::{hace, tamano, App, Veredicto};

const AYUDA: &str = "despeje                          abre el panel
despeje lista [--sugeridas] [--json]
despeje ver ID
despeje recomendar ID \"motivo\"    deja una nota visible en el panel
despeje recomendar ID --borrar
despeje quitar ID... [--con-datos] [--confirmar]   sin --confirmar sólo muestra el plan
despeje idioma es|en";
const HELP: &str = "despeje                          opens the panel
despeje list [--suggested] [--json]
despeje show ID
despeje recommend ID \"reason\"     leaves a note visible in the panel
despeje recommend ID --delete
despeje remove ID... [--with-data] [--confirm]     without --confirm it only shows the plan
despeje language es|en";

fn fila(a: &App) {
    let v = match a.veredicto { Veredicto::Sugerida => t("sugerida", "suggested"), Veredicto::Revisar => t("revisar", "check"), Veredicto::Conservar => t("conservar", "keep"), Veredicto::Protegida => t("protegida", "protected") };
    println!("{v:10} {:28} {:>8} {:>8}  {}", a.id, tamano(a.bytes_programa), tamano(a.bytes_datos), a.motivo);
}

fn main() -> std::process::ExitCode {
    idioma::iniciar();
    let ayuda = t(AYUDA, HELP);
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Cada opción se acepta en los dos idiomas
    let tiene = |es: &str, en: &str| args.iter().any(|a| a == es || a == en);
    let falla = |m: String| { eprintln!("{m}"); std::process::ExitCode::FAILURE };
    let no_hay = |i: &str| tf!("No encuentro {}", "Cannot find {}", i);
    let ids: Vec<&String> = args.iter().skip(1).filter(|a| !a.starts_with("--")).collect();
    match args.first().map(String::as_str) {
        None | Some("--captura") => return ui::abrir(args.get(1).cloned()),
        Some("idioma" | "language") => match ids.first().map(|s| s.as_str()) {
            Some("es") => idioma::elegir(false),
            Some("en") => idioma::elegir(true),
            _ => return falla(ayuda.into()),
        },
        Some("lista" | "list") => {
            let mut v = motor::inventario();
            motor::guardar(&v);
            if tiene("--sugeridas", "--suggested") { v.retain(|a| a.veredicto == Veredicto::Sugerida); }
            if tiene("--json", "--json") { println!("{}", serde_json::to_string_pretty(&v).unwrap()); } else { v.iter().for_each(fila); }
        }
        Some("ver" | "show") => {
            let v = motor::inventario();
            let Some(i) = ids.first() else { return falla(ayuda.into()) };
            let Some(a) = v.iter().find(|a| a.id == **i) else { return falla(no_hay(i)) };
            println!("{}", serde_json::to_string_pretty(a).unwrap());
            if let Some(s) = a.ultima_senal { println!("{}: {}", t("última señal", "last signal"), hace(s)); }
        }
        Some("recomendar" | "recommend") => {
            let Some(id) = ids.first() else { return falla(ayuda.into()) };
            let mut n = motor::notas();
            if tiene("--borrar", "--delete") { n.remove(*id); } else if let Some(x) = ids.get(1) {
                if !motor::inventario().iter().any(|a| a.id == **id) { return falla(no_hay(id)); }
                n.insert(id.to_string(), x.to_string());
            } else { return falla(ayuda.into()); }
            let _ = std::fs::create_dir_all(motor::estado());
            if let Err(e) = std::fs::write(motor::estado().join("notas.json"), serde_json::to_vec_pretty(&n).unwrap()) { return falla(e.to_string()); }
        }
        Some("quitar" | "remove") => {
            let v = motor::inventario();
            let mut el = vec![];
            for i in &ids { match v.iter().find(|a| a.id == **i) { Some(a) => el.push(a), None => return falla(no_hay(i)) } }
            if el.is_empty() { return falla(ayuda.into()); }
            let p = match quitar::planear(&el) { Ok(p) => p, Err(e) => return falla(e) };
            let (datos, basura) = (tiene("--con-datos", "--with-data"), t("papelera", "trash"));
            println!("{} {}", t("Libera", "Frees"), tamano(p.bytes + if datos { p.bytes_datos } else { 0 }));
            for (n, b) in &p.salen { println!("  {:9} {n} ({})", t("paquete", "package"), tamano(*b)); }
            for r in &p.archivos { println!("  {basura:9} {}", r.display()); }
            for r in &p.datos { println!("  {:9} {}", if datos { basura } else { t("se queda", "kept") }, r.display()); }
            if tiene("--confirmar", "--confirm") { if let Err(e) = quitar::ejecutar(&p, datos) { return falla(e); } println!("{}", t("Listo", "Done")); }
            else { println!("{}", t("Sólo es el plan. Para hacerlo: --confirmar", "This is only the plan. To run it: --confirm")); }
        }
        _ => println!("{ayuda}"),
    }
    std::process::ExitCode::SUCCESS
}
