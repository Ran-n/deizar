/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:45.183431
+ Revised: 	2026/12/22 20:33:45.183431
*/

//! The app's errors (`AppError`) as sentences, never raw: what failed, where, and the system's reason.

use deizar_config::Language;
use deizar_error::AppError;

pub fn error_message(language: Language, error: &AppError) -> String {
    match error {
        AppError::Io { path, source } => io(language, &path.display().to_string(), &source.to_string()),
        AppError::ConfigParse { path, .. } => unreadable_settings(language, &path.display().to_string()),
        AppError::ConfigSerialize(reason) => unwritable_settings(language, &reason.to_string()),
        AppError::NoConfigDir => no_settings_folder(language).to_owned(),
        AppError::NotFound(path) => missing(language, &path.display().to_string()),
        AppError::AlreadyExists(path) => taken(language, &path.display().to_string()),
        AppError::NewerSettings { path, .. } => newer_settings(language, &path.display().to_string()),
    }
}

fn io(language: Language, path: &str, reason: &str) -> String {
    match language {
        Language::English => format!("Couldn't use {path}: {reason}"),
        Language::Spanish => format!("No se pudo usar {path}: {reason}"),
        Language::Galician => format!("Non se puido usar {path}: {reason}"),
    }
}

fn unreadable_settings(language: Language, path: &str) -> String {
    match language {
        Language::English => format!(
            "The settings file {path} couldn't be read, so Deizar started with its defaults. A copy of it is kept as settings.toml.bad when the settings are next saved."
        ),
        Language::Spanish => format!(
            "No se pudo leer el archivo de ajustes {path}, así que Deizar empezó con los valores por defecto. Se guarda una copia como settings.toml.bad la próxima vez que se guarden los ajustes."
        ),
        Language::Galician => format!(
            "Non se puido ler o ficheiro de axustes {path}, así que Deizar comezou cos valores por defecto. Gárdase unha copia como settings.toml.bad a próxima vez que se garden os axustes."
        ),
    }
}

fn unwritable_settings(language: Language, reason: &str) -> String {
    match language {
        Language::English => format!("The settings couldn't be saved: {reason}"),
        Language::Spanish => format!("No se pudieron guardar los ajustes: {reason}"),
        Language::Galician => format!("Non se puideron gardar os axustes: {reason}"),
    }
}

fn no_settings_folder(language: Language) -> &'static str {
    match language {
        Language::English => {
            "Windows didn't say where this user's settings go, so nothing Deizar changes is remembered."
        }
        Language::Spanish => {
            "Windows no indicó dónde van los ajustes de este usuario, así que Deizar no recordará los cambios."
        }
        Language::Galician => {
            "Windows non indicou onde van os axustes deste usuario, así que Deizar non lembrará os cambios."
        }
    }
}

fn missing(language: Language, path: &str) -> String {
    match language {
        Language::English => format!("{path} isn't there."),
        Language::Spanish => format!("{path} no existe."),
        Language::Galician => format!("{path} non existe."),
    }
}

fn taken(language: Language, path: &str) -> String {
    match language {
        Language::English => format!("{path} already exists."),
        Language::Spanish => format!("{path} ya existe."),
        Language::Galician => format!("{path} xa existe."),
    }
}

fn newer_settings(language: Language, path: &str) -> String {
    match language {
        Language::English => format!(
            "The settings file {path} is from a newer Deizar, so this one started with its defaults and checks for an update."
        ),
        Language::Spanish => format!(
            "El archivo de ajustes {path} es de un Deizar más reciente, así que este empezó con los valores por defecto y busca una actualización."
        ),
        Language::Galician => format!(
            "O ficheiro de axustes {path} é dun Deizar máis recente, así que este comezou cos valores por defecto e busca unha actualización."
        ),
    }
}
