//! Quitar apps: primero un plan exacto, luego ejecutarlo. Nada se borra directo: los archivos van a la papelera.
use crate::idioma::t;
use crate::tf;
use crate::motor::{self, App, Tipo, Veredicto};
use gtk::{gio, prelude::*};
use serde::Serialize;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Default, Debug, Serialize)]
pub struct Plan {
    pub apps: Vec<String>,
    pub paquetes: Vec<String>,
    /// Todo lo que pacman va a quitar, con dependencias que ya nadie usa.
    pub salen: Vec<(String, u64)>,
    pub archivos: Vec<PathBuf>,
    pub datos: Vec<PathBuf>,
    pub bytes_datos: u64,
    pub bytes: u64,
}

/// Última barrera: sólo carpetas propias de una app dentro de tu usuario.
pub fn ruta_segura(p: &Path) -> bool {
    let c = motor::casa();
    let Ok(r) = p.strip_prefix(&c) else { return false };
    if p.components().any(|x| matches!(x, std::path::Component::ParentDir)) { return false; }
    let v: Vec<String> = r.iter().map(|x| x.to_string_lossy().into()).collect();
    let v: Vec<&str> = v.iter().map(String::as_str).collect();
    const NUNCA: &[&str] = &[".config", ".cache", ".local", ".ssh", ".gnupg", ".claude", ".pki", ".cargo", ".rustup", ".npm", ".codex", ".var", ".docker", ".password-store"];
    const COMUNES: &[&str] = &["applications", "icons", "fonts", "themes", "keyrings", "Trash", "fish", "hypr", "omarchy", "systemd", "autostart", "waybar", "mime"];
    match v.as_slice() {
        [uno] => uno.starts_with('.') && uno.len() > 2 && !NUNCA.contains(uno),
        [".config" | ".cache", x] => !COMUNES.contains(x),
        [".local", "share", "applications", x] => x.ends_with(".desktop"),
        [".local", "share" | "state" | "opt" | "lib", x] => !COMUNES.contains(x),
        [".local", "bin", _] | ["Apps" | "Applications" | "opt", _] => true,
        _ => false,
    }
}

pub fn planear(apps: &[&App]) -> Result<Plan, String> {
    let mut p = Plan::default();
    for a in apps {
        if a.veredicto == Veredicto::Protegida { return Err(tf!("{} está protegida: {}", "{} is protected: {}", a.nombre, a.motivo)); }
        if a.abierta { return Err(tf!("{} está abierta. Ciérrala y vuelve a intentar.", "{} is open. Close it and try again.", a.nombre)); }
        p.apps.push(a.nombre.clone());
        p.paquetes.extend(a.paquete.clone());
        p.archivos.extend(a.archivos.clone());
        p.datos.extend(a.datos.clone());
        p.bytes_datos += a.bytes_datos;
        if a.tipo == Tipo::Manual { p.bytes += a.bytes_programa; }
    }
    if let Some(x) = p.archivos.iter().chain(&p.datos).find(|x| !ruta_segura(x)) { return Err(tf!("No voy a tocar {}", "Refusing to touch {}", x.display())); }
    if !p.paquetes.is_empty() {
        let o = Command::new("pacman").env("LC_ALL", "C").args(["-Rs", "--print", "--print-format", "%n", "--"]).args(&p.paquetes).output().map_err(|e| e.to_string())?;
        if !o.status.success() { return Err(tf!("El sistema no permite quitarla:\n{}", "The system does not allow removing it:\n{}", String::from_utf8_lossy(&o.stderr).trim())); }
        let base = motor::paquetes();
        p.salen = String::from_utf8_lossy(&o.stdout).lines().map(|n| (n.trim().to_string(), base.get(n.trim()).map_or(0, |x| x.bytes))).collect();
        if let Some(x) = p.salen.iter().find(|x| motor::esencial(&x.0) && !motor::entorno(&x.0) && !p.paquetes.contains(&x.0)) { return Err(tf!("Se llevaría {}, que es parte de tu sistema.", "It would also remove {}, which is part of your system.", x.0)); }
        p.salen.sort_by_key(|x| (!p.paquetes.contains(&x.0), std::cmp::Reverse(x.1)));
        p.bytes += p.salen.iter().map(|x| x.1).sum::<u64>();
    }
    Ok(p)
}

pub fn ejecutar(p: &Plan, con_datos: bool) -> Result<(), String> {
    if !p.paquetes.is_empty() {
        // pkexec abre la ventana de contraseña del sistema
        let o = Command::new("pkexec").args(["pacman", "-Rs", "--noconfirm", "--"]).args(&p.paquetes).output().map_err(|e| e.to_string())?;
        match o.status.code() {
            Some(0) => {}
            Some(126 | 127) => return Err(t("Cancelaste la contraseña. No se quitó nada.", "You cancelled the password prompt. Nothing was removed.").into()),
            _ => return Err(String::from_utf8_lossy(&o.stderr).trim().chars().take(600).collect()),
        }
    }
    let mut fallas = vec![];
    for r in p.archivos.iter().chain(if con_datos { p.datos.iter() } else { [].iter() }) {
        if std::fs::symlink_metadata(r).is_err() { continue; }
        if !ruta_segura(r) { fallas.push(r.display().to_string()); continue; }
        if let Err(e) = gio::File::for_path(r).trash(gio::Cancellable::NONE) { fallas.push(format!("{}: {e}", r.display())); }
    }
    let _ = std::fs::create_dir_all(motor::estado());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(motor::estado().join("historial.jsonl")) {
        let _ = writeln!(f, "{}", serde_json::json!({ "fecha": motor::ahora(), "con_datos": con_datos, "plan": p, "fallas": fallas }));
    }
    if fallas.is_empty() { Ok(()) } else { Err(tf!("No pude mandar a la papelera:\n{}", "Could not move to the trash:\n{}", fallas.join("\n"))) }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn rutas() {
        let c = motor::casa();
        for x in [".config/Cursor", ".cache/mozilla", ".local/share/ZapZap", ".local/share/applications/x.desktop", ".vscode", "Apps/blender", ".local/bin/zapzap"] { assert!(ruta_segura(&c.join(x)), "{x}"); }
        for x in ["", ".config", ".local", ".local/share", ".local/bin", ".ssh", "DEV", "DEV/x", "Documentos", ".local/share/applications", ".config/hypr", ".local/share/keyrings", ".config/../.ssh", "Apps", ".config/a/b"] { assert!(!ruta_segura(&c.join(x)), "{x}"); }
        for x in ["/", "/usr", "/etc/x", "/home"] { assert!(!ruta_segura(Path::new(x)), "{x}"); }
    }
}
