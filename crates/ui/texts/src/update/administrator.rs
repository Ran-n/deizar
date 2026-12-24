/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:14:41.890338
+ Revised: 	2026/12/24 23:33:51.828756
*/

//! The administrator's copy's reasons, as one sentence each for the banner.

use deizar_config::Language;
use deizar_update::HelperReason;

use super::words::pick;

/// Why the administrator's copy refused or failed.
pub(super) fn helper_reason(language: Language, reason: HelperReason) -> &'static str {
    let [english, spanish, galician] = sentences(reason);
    pick(language, english, spanish, galician)
}

/// The sentence for a reason in English, Spanish and Galician, in that order.
#[expect(clippy::too_many_lines, reason = "a flat table: one entry per reason")]
fn sentences(reason: HelperReason) -> [&'static str; 3] {
    match reason {
        HelperReason::Refused => [
            "the download isn't an ordinary file in Deizar's update folder",
            "la descarga no es un archivo normal de la carpeta de actualizaciones de Deizar",
            "a descarga non é un ficheiro normal do cartafol de actualizacións de Deizar",
        ],
        HelperReason::Unsigned => [
            "the download isn't signed with Deizar's release key",
            "la descarga no está firmada con la clave de publicación de Deizar",
            "a descarga non está asinada coa chave de publicación de Deizar",
        ],
        HelperReason::WrongStatement => [
            "the signature is for another version or file",
            "la firma es de otra versión o archivo",
            "a sinatura é doutra versión ou ficheiro",
        ],
        HelperReason::NotNewer => [
            "it isn't newer than the running version",
            "no es más reciente que la versión en uso",
            "non é máis recente que a versión en uso",
        ],
        HelperReason::Checksum => [
            "the copy beside the program doesn't match the download",
            "la copia junto al programa no coincide con la descarga",
            "a copia xunto ao programa non coincide coa descarga",
        ],
        HelperReason::ReplaceFailed => [
            "the old program couldn't be replaced",
            "no se pudo sustituir el programa anterior",
            "non se puido substituír o programa anterior",
        ],
        HelperReason::Record => [
            "the installed-app record couldn't be updated",
            "no se pudo actualizar el registro de la aplicación instalada",
            "non se puido actualizar o rexistro da aplicación instalada",
        ],
        HelperReason::Setup => [
            "the installer couldn't be started",
            "no se pudo iniciar el instalador",
            "non se puido iniciar o instalador",
        ],
    }
}
