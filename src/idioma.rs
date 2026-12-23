//! Español e inglés. Arranca con el idioma del sistema y recuerda el que elijas.
use std::sync::atomic::{AtomicBool, Ordering};

static INGLES: AtomicBool = AtomicBool::new(false);

pub fn en() -> bool { INGLES.load(Ordering::Relaxed) }
pub fn t(es: &'static str, en_: &'static str) -> &'static str { if en() { en_ } else { es } }

fn del_sistema(vars: [Option<String>; 3]) -> bool {
    !vars.into_iter().flatten().find(|v| !v.is_empty()).unwrap_or_default().starts_with("es")
}
pub fn iniciar() {
    let ingles = match std::fs::read_to_string(crate::motor::estado().join("idioma")).as_deref().map(str::trim) {
        Ok("en") => true,
        Ok("es") => false,
        _ => del_sistema(["LC_ALL", "LC_MESSAGES", "LANG"].map(|v| std::env::var(v).ok())),
    };
    INGLES.store(ingles, Ordering::Relaxed);
}
pub fn elegir(ingles: bool) {
    INGLES.store(ingles, Ordering::Relaxed);
    let _ = std::fs::create_dir_all(crate::motor::estado());
    let _ = std::fs::write(crate::motor::estado().join("idioma"), if ingles { "en" } else { "es" });
}

/// format! en los dos idiomas.
#[macro_export]
macro_rules! tf { ($es:literal, $en:literal $(, $a:expr)* $(,)?) => { if $crate::idioma::en() { format!($en $(, $a)*) } else { format!($es $(, $a)*) } } }

#[cfg(test)]
mod pruebas {
    use super::del_sistema;
    #[test]
    fn sistema() {
        let v = |a: &str, b: &str, c: &str| del_sistema([a, b, c].map(|x| (!x.is_empty()).then(|| x.to_string())));
        assert!(!v("", "", "es_MX.UTF-8"));
        assert!(v("", "", "en_US.UTF-8"));
        assert!(v("en_US.UTF-8", "", "es_MX.UTF-8"));
        assert!(!v("", "es_ES.UTF-8", "en_US.UTF-8"));
        assert!(v("", "", ""));
    }
}
