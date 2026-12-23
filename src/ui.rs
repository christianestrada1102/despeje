use crate::idioma::{self, en, t};
use crate::tf;
use crate::motor::{self, hace, tamano, App, Tipo, Veredicto};
use crate::quitar;
use adw::prelude::*;
use gtk::{gio, glib, pango};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

const CSS: &str = include_str!("../data/estilo.css");
const ICONOS: &[(&str, &str)] = &[("lock", include_str!("../data/icons/lock-closed.svg")), ("search", include_str!("../data/icons/magnifying-glass.svg"))];

#[derive(Clone, Copy, PartialEq)]
enum Vista { Sugeridas, Todas, Accesos, Protegidas }
#[derive(Clone, Copy, PartialEq)]
enum Orden { Nombre, Actividad, Tamano }

struct Ui {
    ventana: adw::ApplicationWindow,
    avisos: adw::ToastOverlay,
    lista: gio::ListStore,
    pila: gtk::Stack,
    detalle: gtk::Box,
    resumen: gtk::Label,
    pestanas: Vec<(Vista, gtk::ToggleButton, &'static str)>,
    barra: gtk::Revealer,
    cuenta: gtk::Label,
    vacio: gtk::Label,
    apps: RefCell<Vec<App>>,
    marcadas: RefCell<HashSet<String>>,
    vista: Cell<Vista>,
    orden: Cell<(Orden, bool)>,
    busca: RefCell<String>,
    leyendo: Cell<bool>,
    idiomas: Vec<gtk::ToggleButton>,
}

fn texto(t: &str, clase: &str) -> gtk::Label {
    let l = gtk::Label::builder().label(t).xalign(0.0).build();
    if !clase.is_empty() { l.add_css_class(clase); }
    l
}
fn parrafo(t: &str, clase: &str) -> gtk::Label {
    let l = texto(t, clase);
    l.set_wrap(true);
    l.set_wrap_mode(pango::WrapMode::WordChar);
    l
}
fn caja(v: bool, esp: i32) -> gtk::Box { gtk::Box::new(if v { gtk::Orientation::Vertical } else { gtk::Orientation::Horizontal }, esp) }

fn icono_app(im: &gtk::Image, a: &App) {
    let n = a.icono.as_str();
    if n.starts_with('/') && std::path::Path::new(n).exists() { im.set_from_file(Some(n)); return; }
    let tema = gtk::IconTheme::for_display(&im.display());
    im.set_icon_name(Some(if !n.is_empty() && tema.has_icon(n) { n } else { "application-x-executable" }));
}
fn svg(nombre: &str) -> gtk::Image {
    // Los iconos Radix se guardan como simbólicos para que tomen el color del texto
    let d = glib::user_cache_dir().join("despeje");
    let f = d.join(format!("{nombre}-symbolic.svg"));
    if !f.exists() {
        let _ = std::fs::create_dir_all(&d);
        if let Some(x) = ICONOS.iter().find(|x| x.0 == nombre) { let _ = std::fs::write(&f, x.1.replace("currentColor", "#000000")); }
    }
    let im = gtk::Image::from_gicon(&gio::FileIcon::new(&gio::File::for_path(f)));
    im.set_pixel_size(15);
    im
}
fn actividad(a: &App) -> String {
    if a.abierta { t("Abierta", "Open").into() } else { a.ultima_senal.map(hace).unwrap_or_else(|| "—".into()) }
}

pub fn abrir(captura: Option<String>) -> std::process::ExitCode {
    let app = adw::Application::builder().application_id("dev.codebynas.Despeje").build();
    app.connect_activate(move |app| {
        if let Some(v) = app.active_window() { v.present(); return; }
        let css = gtk::CssProvider::new();
        css.load_from_string(CSS);
        gtk::style_context_add_provider_for_display(&gtk::gdk::Display::default().expect("pantalla"), &css, gtk::STYLE_PROVIDER_PRIORITY_USER + 1);
        let ui = montar(app);
        if let Some(c) = captura.clone() { capturar(&ui, c); }
    });
    if app.run_with_args::<&str>(&[]) == glib::ExitCode::SUCCESS { std::process::ExitCode::SUCCESS } else { std::process::ExitCode::FAILURE }
}

fn montar(app: &adw::Application) -> Rc<Ui> {
    let ui = construir(app);
    ui.apps.replace(motor::anterior());
    ui.pintar();
    ui.ventana.present();
    leer(&ui);
    ui
}

fn construir(app: &adw::Application) -> Rc<Ui> {
    let ventana = adw::ApplicationWindow::builder().application(app).title("Despeje").default_width(980).default_height(680).width_request(720).height_request(420).build();
    let raiz = caja(true, 0);

    // Encabezado: vistas a la izquierda, búsqueda a la derecha
    let cab = adw::HeaderBar::builder().show_title(false).build();
    let tabs = caja(false, 4);
    let mut pestanas = vec![];
    for (v, n) in [(Vista::Sugeridas, t("Sugeridas", "Suggested")), (Vista::Todas, t("Todas", "All")), (Vista::Accesos, t("Accesos web", "Web shortcuts")), (Vista::Protegidas, t("Protegidas", "Protected"))] {
        let b = gtk::ToggleButton::builder().label(n).build();
        b.add_css_class("flat");
        b.add_css_class("pestana");
        if let Some((_, p, _)) = pestanas.first() { b.set_group(Some(p)); }
        tabs.append(&b);
        pestanas.push((v, b, n));
    }
    cab.pack_start(&tabs);
    let buscar = gtk::SearchEntry::builder().placeholder_text(t("Buscar", "Search")).width_request(200).build();
    cab.pack_end(&buscar);
    // Idioma: se guarda y la ventana se vuelve a armar
    let idiomas = caja(false, 0);
    let mut botones: Vec<gtk::ToggleButton> = vec![];
    for (ingles, n) in [(false, "ES"), (true, "EN")] {
        let b = gtk::ToggleButton::builder().label(n).active(en() == ingles).tooltip_text(if ingles { "English" } else { "Español" }).build();
        b.add_css_class("flat");
        b.add_css_class("idioma");
        if let Some(p) = botones.first() { b.set_group(Some(p)); }
        let (app, v) = (app.clone(), ventana.downgrade());
        b.connect_toggled(move |b| {
            if !b.is_active() || en() == ingles { return; }
            idioma::elegir(ingles);
            montar(&app);
            if let Some(v) = v.upgrade() { v.close(); }
        });
        idiomas.append(&b);
        botones.push(b);
    }
    cab.pack_end(&idiomas);
    raiz.append(&cab);

    // Lista
    let lista = gio::ListStore::new::<glib::BoxedAnyObject>();
    let sel = gtk::SingleSelection::builder().model(&lista).autoselect(false).can_unselect(true).build();
    let fab = gtk::SignalListItemFactory::new();
    let vista = gtk::ListView::new(Some(sel.clone()), Some(fab.clone()));
    vista.add_css_class("lista");
    let desliza = gtk::ScrolledWindow::builder().child(&vista).vexpand(true).hscrollbar_policy(gtk::PolicyType::Never).build();
    let columnas = caja(false, 12);
    columnas.add_css_class("columnas");
    let izq = caja(true, 0);
    izq.set_hexpand(true);
    let resumen = texto("", "resumen");
    izq.append(&resumen);
    izq.append(&columnas);
    izq.append(&desliza);
    let vacio = parrafo("", "vacio");
    vacio.set_justify(gtk::Justification::Center);
    vacio.set_xalign(0.5);
    vacio.set_vexpand(true);
    let pila = gtk::Stack::new();
    pila.add_named(&izq, Some("lista"));
    pila.add_named(&vacio, Some("vacio"));

    let detalle = caja(true, 0);
    detalle.add_css_class("detalle");
    let lado = gtk::ScrolledWindow::builder().child(&detalle).hscrollbar_policy(gtk::PolicyType::Never).width_request(286).build();
    lado.add_css_class("lado");
    let cuerpo = caja(false, 0);
    pila.set_hexpand(true);
    cuerpo.append(&pila);
    cuerpo.append(&lado);
    cuerpo.set_vexpand(true);
    raiz.append(&cuerpo);

    // Barra de acción: sólo aparece si marcaste algo
    let cuenta = texto("", "");
    cuenta.set_hexpand(true);
    let limpiar = gtk::Button::with_label(t("Desmarcar", "Clear"));
    limpiar.add_css_class("flat");
    let quitar_b = gtk::Button::with_label(t("Revisar y quitar", "Review and remove"));
    quitar_b.add_css_class("suggested-action");
    let acc = caja(false, 8);
    acc.add_css_class("accion");
    acc.append(&cuenta);
    acc.append(&limpiar);
    acc.append(&quitar_b);
    let barra = gtk::Revealer::builder().child(&acc).transition_type(gtk::RevealerTransitionType::SlideUp).transition_duration(120).build();
    raiz.append(&barra);

    let avisos = adw::ToastOverlay::new();
    avisos.set_child(Some(&raiz));
    ventana.set_content(Some(&avisos));

    let ui = Rc::new(Ui { ventana, avisos, lista, pila, detalle, resumen, pestanas, barra, cuenta, vacio, apps: Default::default(), marcadas: Default::default(),
        vista: Cell::new(Vista::Sugeridas), orden: Cell::new((Orden::Tamano, true)), busca: Default::default(), leyendo: Cell::new(false), idiomas: botones });

    for (n, o, ancho) in [(t("Nombre", "Name"), Orden::Nombre, -1), (t("Actividad", "Activity"), Orden::Actividad, 110), (t("Tamaño", "Size"), Orden::Tamano, 76)] {
        let b = gtk::Button::builder().label(n).build();
        b.add_css_class("flat");
        b.add_css_class("columna");
        if let Some(l) = b.child().and_downcast::<gtk::Label>() { l.set_xalign(if ancho < 0 { 0.0 } else { 1.0 }); }
        if ancho < 0 { b.set_hexpand(true); } else { b.set_width_request(ancho); }
        let u = ui.clone();
        b.connect_clicked(move |_| { let (a, d) = u.orden.get(); u.orden.set((o, if a == o { !d } else { o != Orden::Nombre })); u.pintar(); });
        columnas.append(&b);
    }

    let u = ui.clone();
    fab.connect_setup(move |_, li| {
        let li = li.downcast_ref::<gtk::ListItem>().unwrap();
        let f = caja(false, 12);
        f.add_css_class("fila");
        let marca = gtk::Stack::new();
        let ch = gtk::CheckButton::new();
        marca.add_named(&ch, Some("marca"));
        marca.add_named(&svg("lock"), Some("candado"));
        let im = gtk::Image::builder().pixel_size(28).build();
        let t = caja(true, 1);
        t.set_hexpand(true);
        t.set_valign(gtk::Align::Center);
        for c in ["nombre", "motivo"] { let l = texto("", c); l.set_ellipsize(pango::EllipsizeMode::End); t.append(&l); }
        let act = gtk::Label::builder().xalign(1.0).width_request(110).build();
        act.add_css_class("dato");
        let tam = gtk::Label::builder().xalign(1.0).width_request(76).build();
        tam.add_css_class("tamano");
        f.append(&marca);
        f.append(&im);
        f.append(&t);
        f.append(&act);
        f.append(&tam);
        li.set_child(Some(&f));
        let (u, l2) = (u.clone(), li.downgrade());
        ch.connect_toggled(move |c| {
            let Some(o) = l2.upgrade().and_then(|l| l.item()).and_downcast::<glib::BoxedAnyObject>() else { return };
            let id = o.borrow::<App>().id.clone();
            let cambio = if c.is_active() { u.marcadas.borrow_mut().insert(id) } else { u.marcadas.borrow_mut().remove(&id) };
            if cambio { u.contar(); }
        });
    });
    let u = ui.clone();
    fab.connect_bind(move |_, li| {
        let li = li.downcast_ref::<gtk::ListItem>().unwrap();
        let o = li.item().and_downcast::<glib::BoxedAnyObject>().unwrap();
        let a = o.borrow::<App>();
        let f = li.child().unwrap();
        let marca = f.first_child().and_downcast::<gtk::Stack>().unwrap();
        let im = marca.next_sibling().and_downcast::<gtk::Image>().unwrap();
        let t = im.next_sibling().unwrap();
        let act = t.next_sibling().and_downcast::<gtk::Label>().unwrap();
        let tam = act.next_sibling().and_downcast::<gtk::Label>().unwrap();
        let (n, m) = (t.first_child().and_downcast::<gtk::Label>().unwrap(), t.last_child().and_downcast::<gtk::Label>().unwrap());
        let ch = marca.child_by_name("marca").and_downcast::<gtk::CheckButton>().unwrap();
        let puesta = u.marcadas.borrow().contains(&a.id);
        ch.set_active(puesta);
        ch.update_property(&[gtk::accessible::Property::Label(&tf!("Marcar {}", "Select {}", a.nombre))]);
        marca.set_visible_child_name(if a.veredicto == Veredicto::Protegida { "candado" } else { "marca" });
        icono_app(&im, &a);
        n.set_label(&a.nombre);
        let nota = a.nota_claude.as_ref().map(|x| format!("Claude: {x}"));
        m.set_label(match (&nota, a.veredicto) {
            (Some(x), _) => x,
            (_, Veredicto::Protegida) => &a.motivo,
            _ => a.avisos.first().unwrap_or(if a.descripcion.is_empty() { &a.motivo } else { &a.descripcion }),
        });
        act.set_label(&actividad(&a));
        tam.set_label(&tamano(a.total()));
    });

    let u = ui.clone();
    sel.connect_selected_item_notify(move |s| {
        let o = s.selected_item().and_downcast::<glib::BoxedAnyObject>();
        match o { Some(o) => u.mostrar(Some(&o.borrow::<App>())), None => u.mostrar(None) }
    });
    for (v, b, _) in &ui.pestanas {
        let (u, v) = (ui.clone(), *v);
        b.connect_toggled(move |b| if b.is_active() { u.vista.set(v); u.pintar(); });
    }
    ui.pestanas[0].1.set_active(true);
    let u = ui.clone();
    buscar.connect_search_changed(move |b| { u.busca.replace(b.text().to_lowercase()); u.pintar(); });
    let u = ui.clone();
    limpiar.connect_clicked(move |_| { u.marcadas.borrow_mut().clear(); u.pintar(); });
    let u = ui.clone();
    quitar_b.connect_clicked(move |_| revisar(&u));

    let teclas = gtk::EventControllerKey::new();
    let (u, b) = (ui.clone(), buscar.clone());
    teclas.connect_key_pressed(move |_, k, _, m| {
        use gtk::gdk::{Key, ModifierType};
        if k == Key::f && m.contains(ModifierType::CONTROL_MASK) { b.grab_focus(); return glib::Propagation::Stop; }
        if k == Key::r && m.contains(ModifierType::CONTROL_MASK) { leer(&u); return glib::Propagation::Stop; }
        glib::Propagation::Proceed
    });
    ui.ventana.add_controller(teclas);
    ui.mostrar(None);
    ui
}

impl Ui {
    fn cabe(&self, a: &App, v: Vista) -> bool {
        match v {
            Vista::Sugeridas => a.veredicto == Veredicto::Sugerida || (a.nota_claude.is_some() && a.veredicto != Veredicto::Protegida),
            Vista::Todas => a.tipo != Tipo::Acceso && a.veredicto != Veredicto::Protegida,
            Vista::Accesos => a.tipo == Tipo::Acceso,
            Vista::Protegidas => a.veredicto == Veredicto::Protegida,
        }
    }
    fn pintar(&self) {
        let apps = self.apps.borrow();
        let (b, vista) = (self.busca.borrow(), self.vista.get());
        let mut v: Vec<&App> = apps.iter().filter(|a| self.cabe(a, vista) && (b.is_empty() || a.nombre.to_lowercase().contains(&*b) || a.id.to_lowercase().contains(&*b))).collect();
        let (o, inverso) = self.orden.get();
        v.sort_by(|x, y| {
            let r = match o {
                Orden::Nombre => x.nombre.to_lowercase().cmp(&y.nombre.to_lowercase()),
                Orden::Actividad => { let t = |a: &App| if a.abierta { i64::MAX } else { a.ultima_senal.unwrap_or(0) }; t(y).cmp(&t(x)) }
                Orden::Tamano => x.total().cmp(&y.total()),
            };
            if inverso { r.reverse() } else { r }
        });
        let n: Vec<glib::BoxedAnyObject> = v.iter().map(|a| glib::BoxedAnyObject::new((*a).clone())).collect();
        self.lista.splice(0, self.lista.n_items(), &n);
        for (p, b, nombre) in &self.pestanas {
            let k = apps.iter().filter(|a| self.cabe(a, *p)).count();
            b.set_label(&if k > 0 { format!("{nombre}  {k}") } else { nombre.to_string() });
        }
        let suma = tamano(v.iter().map(|a| a.total()).sum());
        self.resumen.set_label(&match vista {
            Vista::Sugeridas => tf!("Ocupan {} y no parece que las uses. Revisa antes de quitar.", "They take up {} and you may not be using them. Review before removing.", suma),
            Vista::Todas => tf!("Ocupan {} con sus datos.", "They take up {} including their data.", suma),
            Vista::Accesos => t("Abren una página o un comando. Quitarlas sólo borra el acceso.", "They open a page or a command. Removing them only deletes the shortcut.").into(),
            Vista::Protegidas => t("Tu sistema, otras apps o tus proyectos dependen de ellas.", "Your system, other apps or your projects depend on them.").into(),
        });
        self.vacio.set_label(if self.leyendo.get() && apps.is_empty() { t("Revisando tus apps…", "Checking your apps…") } else if !b.is_empty() { t("Ninguna app se llama así.", "No app matches that name.") } else { t("Nada que quitar. Todo lo que tienes parece estar en uso.", "Nothing to remove. Everything you have seems to be in use.") });
        self.pila.set_visible_child_name(if v.is_empty() { "vacio" } else { "lista" });
        drop((apps, b));
        self.contar();
    }
    fn contar(&self) {
        let (m, apps) = (self.marcadas.borrow(), self.apps.borrow());
        let v: Vec<&App> = apps.iter().filter(|a| m.contains(&a.id)).collect();
        self.cuenta.set_label(&format!("{} · {}", if v.len() == 1 { v[0].nombre.clone() } else { format!("{} apps", v.len()) }, tamano(v.iter().map(|a| a.total()).sum())));
        self.barra.set_reveal_child(!v.is_empty());
    }
    fn mostrar(&self, a: Option<&App>) {
        while let Some(h) = self.detalle.first_child() { self.detalle.remove(&h); }
        let Some(a) = a else { self.detalle.append(&parrafo(t("Elige una app para ver qué ocupa y por qué está en esta lista.", "Select an app to see what it takes up and why it is on this list."), "tenue")); return };
        let im = gtk::Image::builder().pixel_size(48).halign(gtk::Align::Start).build();
        icono_app(&im, a);
        self.detalle.append(&im);
        self.detalle.append(&parrafo(&a.nombre, "titulo"));
        if !a.descripcion.is_empty() { self.detalle.append(&parrafo(&a.descripcion, "tenue")); }
        if let Some(n) = &a.nota_claude {
            let c = caja(true, 2);
            c.add_css_class("nota");
            c.append(&texto("Claude", "nota-titulo"));
            c.append(&parrafo(n, ""));
            self.detalle.append(&c);
        }
        let seccion = |t: &str| self.detalle.append(&texto(t, "seccion"));
        let par = |k: &str, v: &str| {
            let f = caja(false, 12);
            f.add_css_class("par");
            let l = texto(k, "tenue");
            l.set_hexpand(true);
            f.append(&l);
            f.append(&gtk::Label::builder().label(v).css_classes(["valor"]).build());
            self.detalle.append(&f);
        };
        seccion(match a.veredicto { Veredicto::Sugerida => t("Puedes quitarla", "You can remove it"), Veredicto::Revisar => t("Revísala antes", "Check it first"), Veredicto::Conservar => t("Mejor déjala", "Better keep it"), Veredicto::Protegida => t("No se puede quitar", "Cannot be removed") });
        self.detalle.append(&parrafo(&a.motivo, ""));
        for x in &a.avisos { self.detalle.append(&parrafo(x, "")); }
        seccion(t("Espacio", "Space"));
        par(t("Programa", "Program"), &tamano(a.bytes_programa));
        if a.veredicto != Veredicto::Protegida { par(t("Datos y caché", "Data and cache"), &tamano(a.bytes_datos)); }
        seccion(t("Origen", "Source"));
        par(t("Instalada", "Installed"), &a.instalada.map(hace).unwrap_or_else(|| "—".into()));
        par(t("Tipo", "Type"), match a.tipo { Tipo::Paquete => t("paquete", "package"), Tipo::Manual => t("manual", "manual"), Tipo::Acceso => t("acceso directo", "shortcut") });
        if !a.version.is_empty() { par(t("Versión", "Version"), a.version.rsplit(':').next().and_then(|v| v.split('-').next()).unwrap_or("")); }
        if !a.datos.is_empty() {
            seccion(t("Carpetas de datos", "Data folders"));
            let c = motor::casa().to_string_lossy().into_owned();
            for d in &a.datos { let l = parrafo(&d.to_string_lossy().replace(&c, "~"), "ruta"); l.set_selectable(true); self.detalle.append(&l); }
        }
    }
    fn error(&self, titulo: &str, d: &str) {
        let x = adw::AlertDialog::new(Some(titulo), Some(d));
        x.add_response("ok", t("Entendido", "Got it"));
        x.present(Some(&self.ventana));
    }
}

fn leer(ui: &Rc<Ui>) {
    if ui.leyendo.replace(true) { return; }
    let u = ui.clone();
    glib::spawn_future_local(async move {
        let v = gio::spawn_blocking(|| { let v = motor::inventario(); motor::guardar(&v); v }).await;
        u.leyendo.set(false);
        if let Ok(v) = v {
            u.marcadas.borrow_mut().retain(|i| v.iter().any(|a| a.id == *i));
            u.apps.replace(v);
        }
        u.pintar();
    });
}

fn revisar(ui: &Rc<Ui>) {
    let el: Vec<App> = { let m = ui.marcadas.borrow(); ui.apps.borrow().iter().filter(|a| m.contains(&a.id)).cloned().collect() };
    ui.barra.set_sensitive(false);
    ui.cuenta.set_label(t("Revisando qué se iría…", "Checking what would be removed…"));
    let u = ui.clone();
    glib::spawn_future_local(async move {
        // Se vuelve a leer: pudiste abrir una de estas apps desde la última vez
        let r = gio::spawn_blocking(move || {
            let v = motor::inventario();
            let el: Vec<&App> = el.iter().filter_map(|a| v.iter().find(|x| x.id == a.id)).collect();
            quitar::planear(&el)
        }).await;
        u.barra.set_sensitive(true);
        u.contar();
        match r { Ok(Ok(p)) => confirmar(&u, p), Ok(Err(e)) => u.error(t("No se puede quitar", "Cannot remove"), &e), Err(_) => u.error(t("No se puede quitar", "Cannot remove"), t("Falló la revisión.", "The check failed.")) }
    });
}

fn confirmar(ui: &Rc<Ui>, p: quitar::Plan) {
    let d = adw::AlertDialog::new(Some(&if p.apps.len() == 1 { tf!("Quitar {}", "Remove {}", p.apps[0]) } else { tf!("Quitar {} apps", "Remove {} apps", p.apps.len()) }), None);
    let c = caja(true, 6);
    let l = caja(true, 4);
    let fila = |k: &str, v: &str| { let f = caja(false, 12); let a = parrafo(k, ""); a.set_hexpand(true); f.append(&a); f.append(&gtk::Label::builder().label(v).css_classes(["valor", "tenue"]).build()); l.append(&f); };
    let casa = motor::casa().to_string_lossy().into_owned();
    for (n, b) in &p.salen { fila(n, &tamano(*b)); }
    for r in &p.archivos { fila(&r.to_string_lossy().replace(&casa, "~"), t("papelera", "trash")); }
    let s = gtk::ScrolledWindow::builder().child(&l).max_content_height(240).propagate_natural_height(true).hscrollbar_policy(gtk::PolicyType::Never).build();
    s.add_css_class("plan");
    c.append(&s);
    let datos = gtk::CheckButton::with_label(&tf!("Quitar también sus datos y sesiones ({})", "Also remove their data and sessions ({})", tamano(p.bytes_datos)));
    if !p.datos.is_empty() {
        datos.set_tooltip_text(Some(&p.datos.iter().map(|r| r.to_string_lossy().replace(&casa, "~")).collect::<Vec<_>>().join("\n")));
        c.append(&datos);
    }
    let nota = parrafo("", "tenue");
    let poner = { let (n, p) = (nota.clone(), p.clone()); move |con: bool| {
        let mut frase = tf!("Libera {}.", "Frees {}.", tamano(p.bytes + if con { p.bytes_datos } else { 0 }));
        if !p.archivos.is_empty() || con { frase += t(" Las carpetas van a la papelera; el espacio se libera al vaciarla.", " Folders go to the trash; space is freed when you empty it."); }
        if !p.paquetes.is_empty() { frase += t(" Te pedirá tu contraseña.", " You will be asked for your password.");
            if std::path::Path::new("/usr/share/libalpm/hooks/zz-snap-pac-post.hook").exists() { frase += t(" El sistema guarda un punto de restauración, así que ese espacio tarda en liberarse.", " The system keeps a restore point, so that space takes a while to be freed."); } }
        n.set_label(&frase);
    } };
    poner(false);
    datos.connect_toggled(move |x| poner(x.is_active()));
    c.append(&nota);
    d.set_extra_child(Some(&c));
    d.add_response("no", t("Cancelar", "Cancel"));
    d.add_response("si", t("Quitar", "Remove"));
    d.set_response_appearance("si", adw::ResponseAppearance::Destructive);
    d.set_default_response(Some("no"));
    d.set_close_response("no");
    let u = ui.clone();
    d.connect_response(Some("si"), move |_, _| {
        let (u, p, con) = (u.clone(), p.clone(), datos.is_active());
        u.barra.set_sensitive(false);
        glib::spawn_future_local(async move {
            let p2 = p.clone();
            let r = gio::spawn_blocking(move || quitar::ejecutar(&p2, con)).await;
            u.barra.set_sensitive(true);
            match r {
                Ok(Ok(())) => { u.marcadas.borrow_mut().clear(); u.avisos.add_toast(adw::Toast::new(&if p.apps.len() == 1 { tf!("{} se quitó", "{} was removed", p.apps[0]) } else { tf!("{} apps se quitaron", "{} apps were removed", p.apps.len()) })); }
                Ok(Err(e)) => u.error(t("No se completó", "Not completed"), &e),
                Err(_) => u.error(t("No se completó", "Not completed"), t("Falló el proceso.", "The process failed.")),
            }
            leer(&u);
        });
    });
    d.present(Some(&ui.ventana));
}

/// Para revisar el diseño sin robar el foco.
fn capturar(ui: &Rc<Ui>, ruta: String) {
    let u = ui.clone();
    glib::timeout_add_local_once(std::time::Duration::from_millis(3500), move || {
        let modo = std::env::var("DESPEJE_MODO").unwrap_or_default();
        if modo.contains("todas") { u.pestanas[1].1.set_active(true); }
        if modo.contains("elige") {
            let ids: Vec<String> = u.apps.borrow().iter().filter(|a| u.cabe(a, u.vista.get()) && !a.abierta).take(2).map(|a| a.id.clone()).collect();
            u.marcadas.borrow_mut().extend(ids);
            u.pintar();
            if let Some(o) = u.lista.item(0).and_downcast::<glib::BoxedAnyObject>() { u.mostrar(Some(&o.borrow::<App>())); }
        }
        if modo.contains("dialogo") { revisar(&u); }
        let app = u.ventana.application();
        if modo.contains("cambia") { if let Some(b) = u.idiomas.iter().find(|b| !b.is_active()) { b.set_active(true); } }
        glib::timeout_add_local_once(std::time::Duration::from_millis(std::env::var("DESPEJE_ESPERA").ok().and_then(|v| v.parse().ok()).unwrap_or(3000)), move || {
            let Some(w) = app.and_then(|a| a.active_window()) else { return };
            let w = &w;
            let s = gtk::Snapshot::new();
            gtk::WidgetPaintable::new(Some(w)).snapshot(&s, w.width() as f64, w.height() as f64);
            if let (Some(n), Some(r)) = (s.to_node(), w.renderer()) { let _ = r.render_texture(n, None).save_to_png(&ruta); }
            w.close();
        });
    });
}
