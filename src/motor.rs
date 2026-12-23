//! Inventario: qué apps hay, cuánto ocupan, qué señales de uso dejan y si es seguro quitarlas.
use crate::idioma::{en, t};
use crate::tf;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

pub const DIA: i64 = 86400;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tipo { Paquete, Manual, Acceso }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Veredicto { Sugerida, Revisar, Conservar, Protegida }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct App {
    pub id: String,
    pub nombre: String,
    pub descripcion: String,
    pub icono: String,
    pub tipo: Tipo,
    pub paquete: Option<String>,
    pub version: String,
    pub instalada: Option<i64>,
    /// Archivos propios de una app instalada a mano (se mandan a la papelera).
    pub archivos: Vec<PathBuf>,
    /// Configuración, sesión y caché (sólo si el usuario lo pide).
    pub datos: Vec<PathBuf>,
    pub bytes_programa: u64,
    pub bytes_datos: u64,
    pub ultima_senal: Option<i64>,
    pub abierta: bool,
    pub veredicto: Veredicto,
    pub motivo: String,
    pub avisos: Vec<String>,
    pub nota_claude: Option<String>,
    #[serde(skip)]
    pub ejecutable: String,
}
impl App { pub fn total(&self) -> u64 { self.bytes_programa + self.bytes_datos } }

pub fn casa() -> PathBuf { PathBuf::from(std::env::var_os("HOME").expect("HOME")) }
pub fn estado() -> PathBuf { casa().join(".local/state/despeje") }
pub fn ahora() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64) }

pub fn tamano(b: u64) -> String {
    let b = b as f64;
    if b >= 1e9 { format!("{:.1} GB", b / 1e9) } else if b >= 1e6 { format!("{:.0} MB", b / 1e6) } else if b >= 1e3 { format!("{:.0} kB", b / 1e3) } else { "—".into() }
}
pub fn hace(cuando: i64) -> String {
    match (ahora() - cuando) / DIA {
        i64::MIN..=0 => t("hoy", "today").into(), 1 => t("ayer", "yesterday").into(), d @ 2..=59 => tf!("hace {} días", "{} days ago", d), d => tf!("hace {} meses", "{} months ago", d / 30),
    }
}
/// Para comparar nombres: "Google Chrome" == "google-chrome".
fn norma(s: &str) -> String { s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect() }

// ---------- paquetes ----------
#[derive(Default, Clone)]
pub struct Paquete { pub nombre: String, version: String, descripcion: String, pub instalado: i64, pub bytes: u64, depende: Vec<String>, provee: Vec<String>, dir: PathBuf }

fn sin_version(s: &str) -> &str { s.split(['<', '>', '=', ':']).next().unwrap_or(s).trim() }

pub fn paquetes() -> HashMap<String, Paquete> {
    let mut m = HashMap::new();
    for e in fs::read_dir("/var/lib/pacman/local").into_iter().flatten().flatten() {
        let Ok(t) = fs::read_to_string(e.path().join("desc")) else { continue };
        let mut c: HashMap<&str, Vec<&str>> = HashMap::new();
        for b in t.split("\n\n") {
            let mut l = b.trim().lines();
            if let Some(k) = l.next() { c.insert(k.trim_matches('%'), l.collect()); }
        }
        let uno = |k: &str| c.get(k).and_then(|v| v.first()).map(|s| s.to_string()).unwrap_or_default();
        let varios = |k: &str| c.get(k).map(|v| v.iter().map(|s| sin_version(s).to_string()).collect()).unwrap_or_default();
        let p = Paquete { nombre: uno("NAME"), version: uno("VERSION"), descripcion: uno("DESC"), instalado: uno("INSTALLDATE").parse().unwrap_or(0),
            bytes: uno("SIZE").parse().unwrap_or(0), depende: varios("DEPENDS"), provee: varios("PROVIDES"), dir: e.path() };
        m.insert(p.nombre.clone(), p);
    }
    m
}
impl Paquete {
    fn archivos(&self) -> Vec<String> {
        fs::read_to_string(self.dir.join("files")).unwrap_or_default().lines().skip(1).take_while(|l| !l.is_empty()).map(|l| format!("/{l}")).collect()
    }
}
/// Quién necesita a cada paquete.
pub fn necesitado_por(p: &HashMap<String, Paquete>) -> HashMap<String, Vec<String>> {
    let mut provee: HashMap<&str, Vec<&str>> = HashMap::new();
    for x in p.values() { for v in x.provee.iter().chain([&x.nombre]) { provee.entry(v).or_default().push(&x.nombre); } }
    let mut r: HashMap<String, Vec<String>> = HashMap::new();
    for x in p.values() {
        for d in &x.depende {
            // Si varios lo proveen, quitar uno no rompe nada
            if let Some(v) = provee.get(d.as_str()) { if v.len() == 1 && v[0] != x.nombre { r.entry(v[0].into()).or_default().push(x.nombre.clone()); } }
        }
    }
    for v in r.values_mut() { v.sort(); v.dedup(); }
    r
}

// ---------- accesos .desktop ----------
#[derive(Clone, Default)]
struct Entrada { ruta: PathBuf, clave: String, nombre: String, comentario: String, exec: String, icono: String, wmclass: String, oculta: bool }

fn leer_desktop(ruta: &Path) -> Option<Entrada> {
    let t = fs::read_to_string(ruta).ok()?;
    let mut c: HashMap<&str, &str> = HashMap::new();
    let mut dentro = false;
    for l in t.lines() {
        if l.starts_with('[') { dentro = l.trim() == "[Desktop Entry]"; continue; }
        if dentro { if let Some((k, v)) = l.split_once('=') { c.entry(k.trim()).or_insert(v.trim()); } }
    }
    let g = |k: &str| c.get(k).unwrap_or(&"").to_string();
    let loc = |k: &str| { if en() { return g(k); } let a = g(&format!("{k}[es_MX]")); if !a.is_empty() { return a; } let a = g(&format!("{k}[es]")); if a.is_empty() { g(k) } else { a } };
    let si = |k: &str| g(k).eq_ignore_ascii_case("true");
    if !g("Type").is_empty() && g("Type") != "Application" { return None; }
    Some(Entrada { clave: ruta.file_stem()?.to_string_lossy().into(), ruta: ruta.into(), nombre: g("Name"), comentario: loc("Comment"), exec: g("Exec"),
        icono: g("Icon"), wmclass: g("StartupWMClass"), oculta: si("NoDisplay") || si("Hidden") || g("Exec").is_empty() })
}
/// Primer programa real de una línea Exec.
fn programa(exec: &str) -> String {
    let mut partes = vec![];
    let (mut act, mut com) = (String::new(), false);
    for ch in exec.chars() { match ch { '"' => com = !com, ' ' if !com => { if !act.is_empty() { partes.push(std::mem::take(&mut act)); } } _ => act.push(ch) } }
    if !act.is_empty() { partes.push(act); }
    partes.into_iter().find(|p| p != "env" && !(p.contains('=') && !p.starts_with('/')) && !p.starts_with('-')).unwrap_or_default()
}
fn resolver(p: &str) -> PathBuf {
    if p.starts_with('/') { return p.into(); }
    ["/usr/bin", "/usr/local/bin"].iter().map(|d| Path::new(d).join(p)).chain([casa().join(".local/bin").join(p)]).find(|x| x.exists()).unwrap_or_else(|| p.into())
}
fn base(p: &str) -> String { Path::new(p).file_name().map(|x| x.to_string_lossy().into()).unwrap_or_default() }

// ---------- disco ----------
pub fn peso(r: &Path) -> u64 {
    let Ok(m) = fs::symlink_metadata(r) else { return 0 };
    let mut n = m.blocks() * 512;
    if m.is_dir() { for e in fs::read_dir(r).into_iter().flatten().flatten() { n += peso(&e.path()); } }
    n
}
fn reciente(r: &Path, prof: u8) -> i64 {
    let Ok(m) = fs::symlink_metadata(r) else { return 0 };
    let mut t = m.mtime();
    if m.is_dir() && prof > 0 { for e in fs::read_dir(r).into_iter().flatten().flatten() { t = t.max(reciente(&e.path(), prof - 1)); } }
    t
}

// ---------- reglas ----------
/// Sin esto el escritorio o el arranque dejan de funcionar.
const ESENCIAL: &[&str] = &["qt6-multimedia", "quickshell", "linux", "plasma", "kwin", "systemsettings", "konsole", "gnome-shell", "gnome-control", "gnome-session", "gnome-settings", "gdm", "niri", "sway", "cosmic", "ghostty", "foot", "amd-ucode", "intel-ucode", "vulkan", "pacman", "sudo", "grub", "nvidia", "mesa", "hypr", "waybar", "omarchy", "walker", "elephant", "fcitx5", "polkit", "systemd", "networkmanager", "network-manager", "pipewire", "wireplumber",
    "sddm", "xdg-", "limine", "snapper", "btrfs", "cachyos", "gnome-keyring", "gcr", "blueman", "biopass", "nm-connection", "nautilus", "kitty", "alacritty", "uwsm", "java-", "jdk", "jre", "cups", "avahi", "electron", "zenity", "sushi", "xorg", "cloudflare-warp", "scx"];
const NO_DATOS: &[&str] = &["applications", "icons", "fonts", "themes", "systemd", "autostart", "hypr", "omarchy", "waybar", "bin", "lib", "opt", "share", "state", "trash", "mime", "gtk30", "gtk40", "dconf", "pulse", "fish", "nvim", "claude", "keyrings", "code_", "user"];
/// Carpetas de datos que no se llaman como la app.
const ALIAS: &[(&str, &[&str])] = &[("visual-studio-code-bin", &["Code", ".vscode"]), ("cursor-bin", &["Cursor", ".cursor"]), ("intellij-idea-community-edition-bin", &["JetBrains"]), ("intellij-idea-community-edition", &["JetBrains"]), ("beeper-bin", &["BeeperTexts", "Beeper"]), ("firefox", &["mozilla", ".mozilla"]),
    ("signal-desktop", &["Signal"]), ("obs-studio-browser", &["obs-studio"]), ("1password-beta", &["1Password"]), ("ChatGPT-Desktop", &["Codex"]), ("heroic-games-launcher-bin", &["heroic"]),
    ("davinci-resolve", &["DaVinciResolve"]), ("davinci-resolve-studio", &["DaVinciResolve"]), ("warp-terminal-bin", &["warp-terminal"]), ("spotify", &["spotify"]), ("xournalpp", &["xournalpp"])];

/// Entornos que sí pueden irse junto con la única app que los usaba.
pub fn entorno(p: &str) -> bool { ["electron", "jdk", "jre", "java-"].iter().any(|e| p.starts_with(e)) }

/// Vienen con el sistema pero nada depende de ellas.
const PRESCINDIBLE: &[&str] = &["cachyos-hello", "cachyos-packageinstaller"];
pub fn esencial(p: &str) -> bool { !PRESCINDIBLE.contains(&p) && ESENCIAL.iter().any(|e| p.starts_with(e)) }

fn apodos(e: &Entrada, paquete: Option<&str>) -> Vec<String> {
    let mut v = vec![norma(&e.clave), norma(e.clave.rsplit('.').next().unwrap_or("")), norma(&e.wmclass), norma(&e.nombre), norma(&base(&programa(&e.exec)))];
    if let Some(p) = paquete {
        let corto = ["-bin", "-git", "-beta", "-desktop", "-fresh", "-browser", "-launcher"].iter().fold(p.to_string(), |s, x| s.trim_end_matches(x).to_string());
        v.extend([norma(p), norma(&corto)]);
    }
    v.retain(|s| s.len() >= 3 && !NO_DATOS.contains(&s.as_str()));
    v.sort();
    v.dedup();
    v
}

/// Texto de tu configuración, sin comentarios ni respaldos, para saber qué se usa ahí.
fn configuracion() -> Vec<(String, String)> {
    let c = casa();
    let mut r = vec![];
    fn andar(d: &Path, r: &mut Vec<(String, String)>, prof: u8) {
        for e in fs::read_dir(d).into_iter().flatten().flatten() {
            let (p, n) = (e.path(), e.file_name().to_string_lossy().to_string());
            if n.contains(".bak") || n.contains("backup") { continue; }
            if p.is_dir() { if prof > 0 { andar(&p, r, prof - 1); } continue; }
            if fs::metadata(&p).map_or(true, |m| m.len() > 200_000) { continue; }
            if let Ok(t) = fs::read_to_string(&p) {
                r.push((n, t.lines().filter(|l| { let l = l.trim_start(); !l.starts_with('#') && !l.starts_with("//") }).collect::<Vec<_>>().join("\n")));
            }
        }
    }
    for (d, p) in [(".config/hypr", 2), (".config/waybar", 2), (".config/autostart", 0), (".config/systemd/user", 1), (".local/bin", 0)] { andar(&c.join(d), &mut r, p); }
    r
}
fn menciona(t: &str, palabra: &str) -> bool {
    let limite = |c: Option<char>| c.is_none_or(|c| !(c.is_alphanumeric() || c == '-' || c == '_' || c == '.'));
    t.match_indices(palabra).any(|(i, _)| limite(t[..i].chars().next_back()) && limite(t[i + palabra.len()..].chars().next()))
}

fn historial_fish() -> HashMap<String, i64> {
    let t = fs::read(casa().join(".local/share/fish/fish_history")).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let (mut m, mut cmd) = (HashMap::new(), String::new());
    for l in t.lines() {
        if let Some(c) = l.strip_prefix("- cmd: ") { cmd = base(c.split_whitespace().find(|p| *p != "sudo" && !p.contains('=')).unwrap_or("")); }
        else if let Some(w) = l.trim().strip_prefix("when: ") { let w = w.parse().unwrap_or(0); let e = m.entry(cmd.clone()).or_insert(0); *e = w.max(*e); }
    }
    m
}
fn procesos() -> Vec<String> {
    fs::read_dir("/proc").into_iter().flatten().flatten().filter_map(|e| fs::read_link(e.path().join("exe")).ok()).map(|p| p.to_string_lossy().into_owned()).collect()
}
pub fn notas() -> BTreeMap<String, String> {
    fs::read_to_string(estado().join("notas.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Rutas propias de una app manual: sólo carpetas que se llaman como ella.
fn archivos_manuales(e: &Entrada, prog: &Path, ap: &[String]) -> Vec<PathBuf> {
    let c = casa();
    let raices: Vec<PathBuf> = [".local/share", ".local/opt", ".local/lib", "Apps", "Applications", "opt"].iter().map(|r| c.join(r)).collect();
    let mut v = BTreeSet::from([e.ruta.clone()]);
    if prog.starts_with(c.join(".local/bin")) && prog.exists() { v.insert(prog.into()); }
    let mut textos = vec![prog.to_string_lossy().into_owned()];
    if let Ok(d) = fs::read_link(prog) { textos.push(d.to_string_lossy().into_owned()); }
    if fs::metadata(prog).is_ok_and(|m| m.len() < 64_000) { if let Ok(t) = fs::read_to_string(prog) { textos.push(t.replace("$HOME", &c.to_string_lossy()).replace('~', &c.to_string_lossy())); } }
    for r in &raices {
        for h in fs::read_dir(r).into_iter().flatten().flatten() {
            let n = norma(&h.file_name().to_string_lossy());
            let parecido = ap.iter().any(|a| n == *a || (a.len() >= 5 && n.starts_with(a.as_str())));
            if parecido && !NO_DATOS.contains(&n.as_str()) && textos.iter().any(|t| t.contains(&*h.path().to_string_lossy())) { v.insert(h.path()); }
        }
    }
    v.into_iter().collect()
}

pub fn inventario() -> Vec<App> {
    let c = casa();
    let paqs = paquetes();
    let necesita = necesitado_por(&paqs);
    // Dueño de cada programa y de cada acceso
    let mut dueno: HashMap<String, String> = HashMap::new();
    let mut archivos_de: HashMap<String, Vec<String>> = HashMap::new();
    for p in paqs.values() {
        let a = p.archivos();
        let con_app = a.iter().any(|f| f.starts_with("/usr/share/applications/") && f.ends_with(".desktop"));
        for f in &a { if f.starts_with("/usr/bin/") || f.starts_with("/usr/share/applications/") || (f.starts_with("/opt/") && !f.ends_with('/')) || (con_app && f.starts_with("/usr/lib/")) { dueno.insert(f.clone(), p.nombre.clone()); } }
        if con_app { archivos_de.insert(p.nombre.clone(), a); }
    }
    let leer = |d: &Path| -> Vec<Entrada> { fs::read_dir(d).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "desktop")).filter_map(|e| leer_desktop(&e.path())).collect() };
    let sistema = leer(Path::new("/usr/share/applications"));
    let locales = leer(&c.join(".local/share/applications"));
    let ocultas: HashSet<&str> = locales.iter().filter(|e| e.oculta).map(|e| e.clave.as_str()).collect();

    let mut por_paquete: BTreeMap<String, Vec<Entrada>> = BTreeMap::new();
    for e in &sistema {
        if e.oculta || ocultas.contains(e.clave.as_str()) { continue; }
        if let Some(p) = dueno.get(&*e.ruta.to_string_lossy()) { por_paquete.entry(p.clone()).or_default().push(e.clone()); }
    }
    let mut sueltas = vec![];
    for e in &locales {
        if e.oculta { continue; }
        let gemela = format!("/usr/share/applications/{}.desktop", e.clave);
        let prog = programa(&e.exec);
        let real = resolver(&prog);
        let nombre = base(&prog);
        let atajo = matches!(nombre.as_str(), "xdg-terminal-exec" | "steam" | "xdg-open") || nombre.starts_with("omarchy-") || e.exec.contains("--app=");
        // Variante local de un paquete: se cuenta en el paquete
        let p = dueno.get(&gemela).or_else(|| if atajo { None } else { dueno.get(&*real.to_string_lossy()).or_else(|| dueno.get(&*fs::canonicalize(&real).unwrap_or(real.clone()).to_string_lossy())) });
        if let Some(p) = p { por_paquete.entry(p.clone()).or_default().push(e.clone()); continue; }
        sueltas.push((e.clone(), real, atajo));
    }

    let mut candidatas: Vec<(App, Vec<String>)> = vec![];
    let nueva = |e: &Entrada| App { id: String::new(), nombre: e.nombre.clone(), descripcion: e.comentario.clone(), icono: e.icono.clone(), tipo: Tipo::Paquete, paquete: None, version: String::new(), instalada: None,
        archivos: vec![], datos: vec![], bytes_programa: 0, bytes_datos: 0, ultima_senal: None, abierta: false, veredicto: Veredicto::Conservar, motivo: String::new(), avisos: vec![], nota_claude: None,
        ejecutable: base(&programa(&e.exec)) };
    for (pk, es) in &por_paquete {
        let Some(p) = paqs.get(pk) else { continue };
        let np = norma(pk);
        let e = es.iter().min_by_key(|e| (!e.clave.contains("startcenter"), !np.starts_with(&norma(&e.clave)) && !norma(&e.clave).ends_with(&np), e.nombre.len())).unwrap();
        let mut a = nueva(e);
        a.id = pk.clone();
        a.paquete = Some(pk.clone());
        a.version = p.version.clone();
        if a.descripcion.is_empty() { a.descripcion = p.descripcion.clone(); }
        a.instalada = Some(p.instalado);
        a.bytes_programa = p.bytes;
        // Los accesos locales de un paquete se van con él
        a.archivos = es.iter().filter(|e| e.ruta.starts_with(&c)).map(|e| e.ruta.clone()).collect();
        let mut ap: Vec<String> = es.iter().flat_map(|e| apodos(e, Some(pk))).collect();
        ap.sort();
        ap.dedup();
        candidatas.push((a, ap));
    }
    let carpetas: Vec<PathBuf> = ["DEV", "DEV/PROYECTOS", "dev", "Dev", "Developer", "Projects", "projects", "Proyectos", "proyectos", "code", "Code", "src", "repos"].iter().map(|d| c.join(d)).filter(|d| d.is_dir()).collect();
    let proyectos: Vec<String> = carpetas.iter().flat_map(|d| fs::read_dir(d).into_iter().flatten().flatten()).map(|e| norma(&e.file_name().to_string_lossy())).collect();
    for (e, prog, atajo) in &sueltas {
        let mut a = nueva(e);
        let ap = apodos(e, None);
        a.id = e.clave.clone();
        a.instalada = fs::metadata(&e.ruta).ok().map(|m| m.mtime());
        let clave = norma(&e.clave);
        let mia = !*atajo && (proyectos.iter().any(|p| *p == clave || (clave.len() >= 5 && p.starts_with(&clave))) || e.clave.contains("codebynas") || carpetas.iter().any(|d| prog.starts_with(d)) || base(&prog.to_string_lossy()).starts_with("codebynas"));
        if *atajo { a.tipo = Tipo::Acceso; a.archivos = vec![e.ruta.clone()]; }
        else { a.tipo = Tipo::Manual; a.archivos = if mia { vec![e.ruta.clone()] } else { archivos_manuales(e, prog, &ap) }; }
        if mia { a.veredicto = Veredicto::Protegida; a.motivo = t("Es un proyecto o herramienta tuya", "One of your own projects or tools").into(); }
        candidatas.push((a, if *atajo || mia { vec![] } else { ap }));
    }

    // Carpetas de datos: cada una pertenece a una sola app
    let mut tomadas: HashSet<PathBuf> = candidatas.iter().flat_map(|x| x.0.archivos.clone()).collect();
    let raices = [c.join(".config"), c.join(".cache"), c.join(".local/share"), c.join(".local/state"), c.clone()];
    let hijos: Vec<(PathBuf, String, String)> = raices.iter().flat_map(|r| fs::read_dir(r).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>())
        .filter(|p| p.is_dir() && !p.is_symlink()).map(|p| { let n = p.file_name().unwrap().to_string_lossy().to_string(); (p, norma(&n), n) })
        .filter(|(p, n, crudo)| !NO_DATOS.contains(&n.as_str()) && (p.parent() != Some(&c) || crudo.starts_with('.'))).collect();
    for (a, ap) in &mut candidatas {
        if a.tipo == Tipo::Acceso { continue; }
        let alias: Vec<&str> = ALIAS.iter().filter(|x| x.0 == a.id).flat_map(|x| x.1.iter().copied()).collect();
        for (p, n, crudo) in &hijos {
            if (ap.contains(n) || alias.contains(&crudo.as_str())) && tomadas.insert(p.clone()) { a.datos.push(p.clone()); }
        }
    }

    let (conf, fish, procs, notas) = (configuracion(), historial_fish(), procesos(), notas());
    let predet: Vec<(String, String)> = fs::read_to_string(c.join(".config/mimeapps.list")).unwrap_or_default().split("[Default Applications]").nth(1).unwrap_or("").lines()
        .take_while(|l| !l.starts_with('[')).filter_map(|l| l.split_once('=')).map(|(t, a)| (t.into(), a.trim_end_matches(';').trim_end_matches(".desktop").into())).collect();
    let claves: HashMap<String, Vec<String>> = por_paquete.iter().map(|(p, es)| (p.clone(), es.iter().map(|e| e.clave.clone()).collect())).collect();

    // Medir en paralelo
    let hilos = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8);
    let sig = std::sync::atomic::AtomicUsize::new(0);
    let celdas: Vec<std::sync::Mutex<App>> = candidatas.into_iter().map(|x| std::sync::Mutex::new(x.0)).collect();
    std::thread::scope(|s| for _ in 0..hilos { s.spawn(|| loop {
        let i = sig.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Some(m) = celdas.get(i) else { break };
        let mut a = m.lock().unwrap();
        // Lo protegido no se puede quitar: no vale la pena medir sus datos
        let fija = a.veredicto == Veredicto::Protegida || a.paquete.as_ref().is_some_and(|p| esencial(p) || necesita.contains_key(p));
        if !fija { a.bytes_datos = a.datos.iter().map(|p| peso(p)).sum(); }
        if a.tipo == Tipo::Manual { a.bytes_programa = a.archivos.iter().map(|p| peso(p)).sum(); }
        let mut t = a.datos.iter().filter(|p| p.parent() != Some(&c) || a.datos.len() == 1).map(|p| reciente(p, 2)).max().unwrap_or(0);
        // Ajustes en un archivo suelto (kdenliverc) y carpeta del programa tocada después de instalar
        for x in [&a.id, &a.ejecutable] { t = t.max(reciente(&c.join(".config").join(format!("{x}rc")), 0)); }
        if a.id == "claude-desktop" { t = t.max(reciente(&c.join(".config/Claude"), 1)); }
        if a.tipo == Tipo::Manual { if let Some(i) = a.instalada { let m = a.archivos.iter().filter(|p| p.is_dir()).map(|p| reciente(p, 1)).max().unwrap_or(0); if m > i + DIA { t = t.max(m); } } }
        t = t.max(fish.get(&a.ejecutable).copied().unwrap_or(0));
        a.ultima_senal = (t > 0).then_some(t);
        a.abierta = match &a.paquete {
            Some(p) => archivos_de.get(p).is_some_and(|f| { let f: HashSet<&str> = f.iter().map(String::as_str).collect(); procs.iter().any(|x| f.contains(x.as_str())) }),
            None => a.tipo == Tipo::Manual && procs.iter().any(|x| a.archivos.iter().any(|f| Path::new(x).starts_with(f))),
        };
        juzgar(&mut a, &necesita, &conf, &predet, &claves);
        a.nota_claude = notas.get(&a.id).cloned();
    }); });
    let mut v: Vec<App> = celdas.into_iter().map(|m| m.into_inner().unwrap()).collect();
    v.sort_by(|a, b| b.total().cmp(&a.total()).then(a.nombre.cmp(&b.nombre)));
    v
}

fn juzgar(a: &mut App, necesita: &HashMap<String, Vec<String>>, conf: &[(String, String)], predet: &[(String, String)], claves: &HashMap<String, Vec<String>>) {
    if a.veredicto == Veredicto::Protegida { return; }
    let id = a.id.to_lowercase();
    if a.paquete.is_some() {
        if esencial(&id) { a.veredicto = Veredicto::Protegida; a.motivo = if id.starts_with("jdk") || id.starts_with("jre") { t("La usan otros programas", "Used by other programs") } else { t("Parte de tu sistema", "Part of your system") }.into(); return; }
        if let Some(v) = necesita.get(&a.id) { a.veredicto = Veredicto::Protegida; a.motivo = tf!("La necesita {}", "Required by {}", v.iter().take(3).cloned().collect::<Vec<_>>().join(", ")); return; }
    }
    // Dónde aparece en tu configuración
    let mut nombres = vec![a.ejecutable.clone()];
    if let Some(p) = &a.paquete { nombres.push(p.clone()); }
    let genericos = ["omarchy-launch-webapp", "xdg-terminal-exec", "steam", "chromium", "sh", "bash", ""];
    let mut donde: Vec<&str> = conf.iter().filter(|(f, t)| !nombres.contains(f) && nombres.iter().any(|n| !(a.tipo == Tipo::Acceso && genericos.contains(&n.as_str())) && n.len() > 2 && menciona(t, n))).map(|x| x.0.as_str()).collect();
    donde.sort();
    donde.dedup();
    if a.tipo != Tipo::Acceso && !donde.is_empty() { a.avisos.push(tf!("Aparece en tu configuración: {}", "Mentioned in your configuration: {}", donde.iter().take(4).copied().collect::<Vec<_>>().join(", "))); }
    let mias: Vec<String> = a.paquete.as_ref().and_then(|p| claves.get(p)).cloned().unwrap_or_else(|| vec![a.id.clone()]);
    let tipos: Vec<&str> = predet.iter().filter(|x| mias.contains(&x.1)).map(|x| x.0.as_str()).collect();
    if !tipos.is_empty() { a.avisos.push(tf!("Es tu app predeterminada para {}{}", "Your default app for {}{}", tipos[..tipos.len().min(2)].join(", "), if tipos.len() > 2 { tf!(" y {} más", " and {} more", tipos.len() - 2) } else { String::new() })); }

    if a.tipo == Tipo::Acceso { a.veredicto = Veredicto::Conservar; a.motivo = t("Acceso directo, casi no ocupa", "Shortcut, takes almost no space").into(); return; }
    if a.abierta { a.motivo = t("Abierta ahora", "Open right now").into(); return; }
    let nuevo = a.instalada.is_some_and(|t| ahora() - t < 14 * DIA);
    let dudosa = if a.avisos.is_empty() && a.total() > 20_000_000 { Veredicto::Sugerida } else { Veredicto::Revisar };
    match a.ultima_senal {
        Some(t) if ahora() - t < 21 * DIA => a.motivo = tf!("Actividad {}", "Active {}", hace(t)),
        _ if nuevo => a.motivo = t("Recién instalada", "Recently installed").into(),
        Some(t) => { a.veredicto = dudosa; a.motivo = tf!("Sin actividad desde {}", "Last active {}", hace(t)); }
        None => { a.veredicto = Veredicto::Revisar; a.motivo = t("No encontré rastros de uso, pero podría guardarlos con otro nombre", "No traces of use found, but they could be stored under another name").into(); }
    }
}

/// Uno por idioma, porque los motivos se guardan ya escritos.
fn guardado() -> PathBuf { estado().join(t("inventario-es.json", "inventario-en.json")) }
pub fn guardar(v: &[App]) {
    let _ = fs::create_dir_all(estado());
    let _ = fs::write(guardado(), serde_json::to_vec(v).unwrap_or_default());
}
/// Último inventario, para pintar la ventana al instante.
pub fn anterior() -> Vec<App> { fs::read(guardado()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
