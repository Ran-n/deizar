/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:35:19.176634
+ Revised: 	2026/12/22 19:14:42.184183
*/

//! Why something failed, in a short sentence that never shows the system's own words or an address.

use deizar_config::Language;
use deizar_network::HttpError;
use deizar_update::{DownloadError, InstallError, ReleaseError};

use super::administrator::helper_reason;
use super::words::{fill, pick};

/// A byte count in MiB with one decimal, with the language's decimal mark.
pub fn mebibytes(language: Language, bytes: u64) -> String {
    let text = format!("{:.1}", bytes as f64 / (1024.0 * 1024.0));
    match language {
        Language::English => text,
        Language::Spanish | Language::Galician => text.replace('.', ","),
    }
}

/// Why a source gave no release.
pub fn release_reason(language: Language, error: &ReleaseError) -> String {
    match error {
        ReleaseError::Http(error) => http_reason(language, error),
        ReleaseError::Unparsable | ReleaseError::MissingField(_) | ReleaseError::BadTag(_) => {
            pick(language, "the answer wasn't understood", "no se entendió la respuesta", "non se entendeu a resposta")
                .to_owned()
        }
        ReleaseError::Crashed => pick(
            language,
            "the check stopped unexpectedly",
            "la comprobación se detuvo de forma inesperada",
            "a comprobación detívose de forma inesperada",
        )
        .to_owned(),
    }
}

/// Why a request failed, in short words: no address, no header.
pub fn http_reason(language: Language, error: &HttpError) -> String {
    let text = match error {
        HttpError::Timeout => {
            pick(language, "the request timed out", "se agotó el tiempo de espera", "esgotouse o tempo de espera")
        }
        HttpError::HostNotFound => {
            pick(language, "the server couldn't be found", "no se encontró el servidor", "non se atopou o servidor")
        }
        HttpError::ConnectionFailed => {
            pick(language, "the connection failed", "falló la conexión", "fallou a conexión")
        }
        HttpError::TooLarge => pick(
            language,
            "the answer was too large",
            "la respuesta era demasiado grande",
            "a resposta era demasiado grande",
        ),
        HttpError::NotHttps => {
            pick(language, "the server didn't use HTTPS", "el servidor no usó HTTPS", "o servidor non usou HTTPS")
        }
        HttpError::Tls => {
            pick(language, "the secure connection failed", "falló la conexión segura", "fallou a conexión segura")
        }
        HttpError::Status(status) => {
            let code = status.to_string();
            let template = pick(
                language,
                "the server answered {code}",
                "el servidor respondió {code}",
                "o servidor respondeu {code}",
            );
            return fill(template, &[("code", &code)]);
        }
    };
    text.to_owned()
}

/// Why a download failed (the refusals by checksum and signature have their own sentences).
pub fn download_reason(language: Language, error: &DownloadError) -> String {
    match error {
        DownloadError::Http(error) => http_reason(language, error),
        DownloadError::Disk(_) => pick(
            language,
            "it couldn't be saved on this computer",
            "no se pudo guardar en este ordenador",
            "non se puido gardar neste ordenador",
        )
        .to_owned(),
        other => transfer_reason(language, other).to_owned(),
    }
}

/// Why a transfer failed, for the kinds that are not a request's or the disk's.
fn transfer_reason(language: Language, error: &DownloadError) -> &'static str {
    match error {
        DownloadError::TooLarge | DownloadError::Stalled | DownloadError::TookTooLong | DownloadError::Truncated => {
            size_or_time_reason(language, error)
        }
        other => stop_reason(language, other),
    }
}

/// Why a download was too big, too slow, cut short, or its checksum file was unreadable.
fn size_or_time_reason(language: Language, error: &DownloadError) -> &'static str {
    match error {
        DownloadError::TooLarge => pick(
            language,
            "the download is larger than allowed",
            "la descarga es más grande de lo permitido",
            "a descarga é máis grande do permitido",
        ),
        DownloadError::Stalled => {
            pick(language, "the download stalled", "la descarga se atascó", "a descarga atascouse")
        }
        DownloadError::TookTooLong => {
            pick(language, "the download took too long", "la descarga tardó demasiado", "a descarga tardou demasiado")
        }
        DownloadError::Truncated => pick(
            language,
            "the download didn't arrive whole",
            "la descarga no llegó completa",
            "a descarga non chegou completa",
        ),
        _ => pick(
            language,
            "the checksum file couldn't be read",
            "no se pudo leer el archivo de suma de verificación",
            "non se puido ler o ficheiro de suma de verificación",
        ),
    }
}

/// Why a download was stopped, interrupted or refused by its proof.
fn stop_reason(language: Language, error: &DownloadError) -> &'static str {
    match error {
        DownloadError::Cancelled => {
            pick(language, "the download was cancelled", "se canceló la descarga", "cancelouse a descarga")
        }
        DownloadError::Interrupted => pick(
            language,
            "the download stopped unexpectedly",
            "la descarga se detuvo de forma inesperada",
            "a descarga detívose de forma inesperada",
        ),
        DownloadError::ChecksumMismatch => pick(
            language,
            "the download didn't match its checksum",
            "la descarga no coincidió con su suma de verificación",
            "a descarga non coincidiu coa súa suma de verificación",
        ),
        DownloadError::Signature(_) => pick(
            language,
            "it isn't signed with the release key",
            "no está firmada con la clave de publicación",
            "non está asinada coa chave de publicación",
        ),
        DownloadError::BadChecksumFile => size_or_time_reason(language, error),
        DownloadError::Http(_)
        | DownloadError::Disk(_)
        | DownloadError::TooLarge
        | DownloadError::Stalled
        | DownloadError::TookTooLong
        | DownloadError::Truncated => pick(language, "the download failed", "la descarga falló", "a descarga fallou"),
    }
}

/// Why the program couldn't be replaced. A failed installer has its own sentence, so it gives none here.
pub fn replace_reason(language: Language, error: &InstallError) -> String {
    let text = match error {
        InstallError::Cancelled => {
            pick(language, "the update was cancelled", "se canceló la actualización", "cancelouse a actualización")
        }
        InstallError::Replace(_) | InstallError::Setup { .. } => pick(
            language,
            "the file is in use or can't be changed",
            "el archivo está en uso o no se puede cambiar",
            "o ficheiro está en uso ou non se pode cambiar",
        ),
        InstallError::NoPermission => pick(
            language,
            "administrator permission wasn't given",
            "no se dio permiso de administrador",
            "non se deu permiso de administrador",
        ),
        InstallError::Administrator { reason: Some(reason), .. } => return helper_reason(language, *reason).to_owned(),
        InstallError::Administrator { reason: None, .. } => pick(
            language,
            "the administrator step couldn't replace the program",
            "el paso de administrador no pudo sustituir el programa",
            "o paso de administrador non puido substituír o programa",
        ),
    };
    text.to_owned()
}
