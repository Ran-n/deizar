/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:35:19.008592
+ Revised: 	2026/12/22 19:40:56.105665
*/

//! The banner's sentences: a download, its install, the offer and the update made.

use deizar_config::Language;
use deizar_update::Progress;

use super::reasons::mebibytes;
use super::words::{fill, pick};

/// While the program downloads: a percentage, a size, or nothing when neither is known.
pub fn downloading(language: Language, version: &str, progress: Option<Progress>) -> String {
    let template = pick(
        language,
        "Downloading Deizar {version}…",
        "Descargando Deizar {version}…",
        "Descargando Deizar {version}…",
    );
    let line = fill(template, &[("version", version)]);
    match progress {
        None => line,
        Some(Progress::Percent(percent)) => format!("{line} {percent} %"),
        Some(Progress::Bytes(bytes)) => format!("{line} {} MiB", mebibytes(language, bytes)),
    }
}

/// While the verified program is put in place.
pub fn installing(language: Language, version: &str) -> String {
    let template =
        pick(language, "Installing Deizar {version}…", "Instalando Deizar {version}…", "Instalando Deizar {version}…");
    fill(template, &[("version", version)])
}

/// Once the update is installed and waits for the restart.
pub fn installed(language: Language, version: &str) -> String {
    let template = pick(
        language,
        "Deizar {version} is installed. It starts when you close Deizar.",
        "Deizar {version} está instalado. Se iniciará cuando cierres Deizar.",
        "Deizar {version} está instalado. Iniciarase cando peches Deizar.",
    );
    fill(template, &[("version", version)])
}

/// Shown once after an update, until its ×.
pub fn updated(language: Language, version: &str) -> String {
    let template = pick(
        language,
        "Updated to Deizar {version}.",
        "Actualizado a Deizar {version}.",
        "Actualizado a Deizar {version}.",
    );
    fill(template, &[("version", version)])
}

/// Offering a newer version.
pub fn offer(language: Language, version: &str) -> String {
    let template = pick(
        language,
        "Deizar {version} is available.",
        "Ya está disponible Deizar {version}.",
        "Xa está dispoñible Deizar {version}.",
    );
    fill(template, &[("version", version)])
}

/// While an old all-users copy of Deizar is still installed beside this one: its icons open it.
pub fn old_copy(language: Language, location: &str) -> String {
    let template = pick(
        language,
        "An old Deizar for all users is still in {location}; its icons open the old version.",
        "Sigue instalada una versión antigua de Deizar para todos los usuarios en {location}; sus iconos abren la versión antigua.",
        "Aínda hai unha versión antiga de Deizar para todos os usuarios en {location}; as súas iconas abren a versión antiga.",
    );
    fill(template, &[("location", location)])
}
