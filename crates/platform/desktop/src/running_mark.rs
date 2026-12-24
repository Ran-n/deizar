/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:48:25.432297
+ Revised: 	2026/12/24 23:33:51.437843
*/

//! Named mutexes that mark the app as running, for the installer: Uninstall checks for the one
//! named after its install folder (`CheckForMutexes` in `packaging/windows/deizar.iss`) and
//! asks the user to quit first; Setup closes a running copy itself (`CloseApplications=force`).
//! Named per folder, a copy elsewhere (a portable one, or the installer test's beside a real
//! install) never holds up another folder's uninstall. The plain name is held too, for a check
//! that doesn't know the folder. Those names are seen only in the session of the person who opened the copy, so
//! the folder's is also held for the whole computer (`Global\`): a copy for all users may be open in somebody
//! else's session. It isn't a single-instance lock: it only says "running".

use std::path::Path;

/// The plain mutex's name, held by every running copy wherever it is.
pub const RUNNING_MUTEX: &str = "deizar-running";

/// The mutex a copy in `folder` holds; `packaging/windows/deizar.iss` builds the same name
/// from `{app}`: the folder's path, ASCII-lowercased (Inno Setup's `Lowercase` changes only A-Z),
/// with `/` for `\` (a mutex name can't hold a backslash) and `;` for `,` (the installer's
/// mutex check takes a comma-separated list), after `deizar-running:`.
pub fn folder_mutex_name(folder: &Path) -> String {
    let path = folder.to_string_lossy().to_ascii_lowercase().replace('\\', "/").replace(',', ";");
    format!("{RUNNING_MUTEX}:{}", path.trim_end_matches('/'))
}

/// Held until the process ends: the system closes the handles then, which is what the installer
/// relies on (Inno Setup's docs advise against closing them earlier).
pub struct RunningMark {
    #[cfg(windows)]
    _handles: Vec<isize>,
}

impl RunningMark {
    /// Creates (or opens) the plain mutex and those named after this program's folder. Each stands alone: one that
    /// can't be held is logged, and the app runs on.
    pub fn hold() -> RunningMark {
        let mut names = vec![RUNNING_MUTEX.to_owned()];
        match std::env::current_exe() {
            Ok(program) => {
                let folder = program.parent().map(folder_mutex_name);
                names.extend(folder.into_iter().flat_map(|name| [format!(r"Global\{name}"), name]));
            }
            Err(error) => {
                tracing::warn!(target: "deizar::desktop", %error, "the program's folder is unknown; only the plain running mark is held")
            }
        }
        #[cfg(windows)]
        {
            RunningMark { _handles: names.iter().filter_map(|name| mark(name)).collect() }
        }
        #[cfg(not(windows))]
        {
            drop(names);
            RunningMark {}
        }
    }
}

/// One mark. It can fail for a name past the system's length limit, or one another account holds and closed to
/// everybody: the installer may then not see this copy, which is logged.
#[cfg(windows)]
fn mark(name: &str) -> Option<isize> {
    create_shared_mutex(name)
        .inspect_err(|error| tracing::warn!(target: "deizar::desktop", %error, "a running mark couldn't be held"))
        .ok()
}

/// Who may do what with a mark, in Windows' own notation: everybody may see it
/// (`SYNCHRONIZE`, all the installer asks for), administrators and the system anything.
#[cfg(windows)]
const EVERYBODY_SEES: &str = "D:(A;;0x100000;;;WD)(A;;GA;;;BA)(A;;GA;;;SY)";

/// Creates a mark, or opens the one another copy already holds: only the right to see it is asked for, since that
/// is all the mark of another account's copy, or of one with administrator rights, gives.
#[cfg(windows)]
fn create_shared_mutex(name: &str) -> std::io::Result<isize> {
    create_mutex_for(name, EVERYBODY_SEES)
}

#[cfg(windows)]
#[expect(unsafe_code, reason = "three reviewed Win32 calls; see the SAFETY comments")]
fn create_mutex_for(name: &str, rights: &str) -> std::io::Result<isize> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
    use windows_sys::Win32::System::Threading::CreateMutexExW;
    const SYNCHRONIZE: u32 = 0x0010_0000;
    let [name, rights] = [name, rights].map(|text| text.encode_utf16().chain(Some(0)).collect::<Vec<u16>>());
    let mut descriptor = std::ptr::null_mut();
    // SAFETY: a null-terminated text, and an output pointer of ours that receives a block freed below.
    let read = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            rights.as_ptr(),
            SDDL_REVISION_1,
            &mut descriptor,
            std::ptr::null_mut(),
        )
    };
    if read == 0 {
        return Err(std::io::Error::last_os_error());
    }
    let attributes = SECURITY_ATTRIBUTES {
        nLength: u32::try_from(size_of::<SECURITY_ATTRIBUTES>()).unwrap_or(0),
        lpSecurityDescriptor: descriptor,
        bInheritHandle: 0,
    };
    // SAFETY: the attributes, their descriptor and the null-terminated name outlive the call.
    let handle = unsafe { CreateMutexExW(&attributes, name.as_ptr(), 0, SYNCHRONIZE) };
    let error = std::io::Error::last_os_error();
    // SAFETY: the block came from the first call and isn't used after this.
    unsafe { LocalFree(descriptor) };
    if handle.is_null() { Err(error) } else { Ok(handle as isize) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn a_mark_of_the_whole_computer_can_be_held_twice() {
        let name = format!(r"Global\deizar-test-twice-{}", std::process::id());
        create_shared_mutex(&name).expect("the first copy");
        create_shared_mutex(&name).expect("a second one");
    }

    /// Another account can hold the name and let nobody near it: the app starts all the same.
    #[cfg(windows)]
    #[test]
    fn a_mark_nobody_may_open_is_done_without() {
        let name = format!(r"Global\deizar-test-closed-{}", std::process::id());
        create_mutex_for(&name, "D:").expect("the mark closed to everybody");
        let denied = create_shared_mutex(&name).expect_err("closed to this copy too");
        assert_eq!(denied.kind(), std::io::ErrorKind::PermissionDenied);
        assert_eq!(mark(&name), None);
    }

    #[test]
    fn a_folder_names_its_mutex_as_the_installer_does() {
        assert_eq!(
            folder_mutex_name(Path::new(r"C:\Users\Ada\AppData\Local\Programs\deizar")),
            "deizar-running:c:/users/ada/appdata/local/programs/deizar"
        );
        assert_eq!(folder_mutex_name(Path::new(r"D:\Ünïcode\")), "deizar-running:d:/Ünïcode");
        assert_eq!(folder_mutex_name(Path::new(r"E:\Smith, Ada\cm")), "deizar-running:e:/smith; ada/cm");
    }
}
