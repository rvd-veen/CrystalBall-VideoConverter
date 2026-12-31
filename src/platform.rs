//! Thin wrappers around the operating system. The non-Windows variants exist so
//! the logic can be tested on any machine.

use std::io;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::AtomicBool;

#[derive(Clone, Debug)]
pub struct Drive {
    pub root: PathBuf,
    pub label: String,
}

/// Set when a running child could not be put in the job.
static UNGUARDED: AtomicBool = AtomicBool::new(false);

/// Whether that happened since the previous call.
pub fn take_unguarded() -> bool {
    UNGUARDED.swap(false, std::sync::atomic::Ordering::Relaxed)
}

/// What the taskbar button of the window shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Taskbar {
    Off,
    /// Busy without knowing how far.
    Waiting,
    Running(u64, u64),
    Paused(u64, u64),
}

#[cfg(windows)]
mod imp {
    use super::{Drive, UNGUARDED};
    use std::io;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command};
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::AsRawHandle;
    use std::os::windows::process::CommandExt;
    use std::sync::atomic::Ordering;
    use std::sync::OnceLock;
    use windows_sys::Win32::Foundation::WAIT_TIMEOUT;
    use windows_sys::Win32::System::Threading::WaitForSingleObject;
    use windows_sys::Win32::Storage::FileSystem::*;
    use windows_sys::Win32::System::JobObjects::*;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    fn wide(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
        s.as_ref().encode_wide().chain(Some(0)).collect()
    }

    fn from_wide(buf: &[u16]) -> String {
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..end])
    }

    /// Moves a file and fails if the destination exists. Works across volumes.
    pub fn move_no_replace(from: &Path, to: &Path) -> io::Result<()> {
        let (f, t) = (wide(from), wide(to));
        if unsafe { MoveFileExW(f.as_ptr(), t.as_ptr(), MOVEFILE_COPY_ALLOWED) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    pub fn drives() -> io::Result<Vec<Drive>> {
        let mask = unsafe { GetLogicalDrives() };
        if mask == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut result = Vec::new();
        for i in 0..26u8 {
            if mask & (1 << i) == 0 {
                continue;
            }
            let letter = (b'A' + i) as char;
            let root = format!("{letter}:\\");
            let w = wide(&root);
            // 2 = removable, 3 = fixed (Win32_LogicalDisk.DriveType uses the same values).
            let kind = unsafe { GetDriveTypeW(w.as_ptr()) };
            if kind != 2 && kind != 3 {
                continue;
            }
            let mut name = [0u16; 261];
            let mut fs = [0u16; 261];
            let ok = unsafe {
                GetVolumeInformationW(w.as_ptr(), name.as_mut_ptr(), 261, std::ptr::null_mut(),
                    std::ptr::null_mut(), std::ptr::null_mut(), fs.as_mut_ptr(), 261)
            };
            if ok == 0 {
                continue; // no medium
            }
            let label = format!("{letter}:  -  {}  ({})", from_wide(&name), from_wide(&fs));
            result.push(Drive { root: PathBuf::from(root), label });
        }
        Ok(result)
    }

    pub fn free_bytes(path: &Path) -> Option<u64> {
        let w = wide(path);
        let mut free = 0u64;
        let ok = unsafe {
            GetDiskFreeSpaceExW(w.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut())
        };
        (ok != 0).then_some(free)
    }

    /// Starts a file through the Windows shell, so that the installer can ask for elevation.
    pub fn shell_open(path: &Path) -> io::Result<()> {
        let (verb, file) = (wide("open"), wide(path));
        let dir = wide(path.parent().unwrap_or(Path::new(".")));
        let code = unsafe {
            ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), file.as_ptr(), std::ptr::null(),
                dir.as_ptr(), SW_SHOWNORMAL)
        } as isize;
        if code <= 32 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    // Not in the Windows SDK headers, but present in every Windows version.
    #[link(name = "ntdll")]
    extern "system" {
        fn NtSuspendProcess(process: *mut std::ffi::c_void) -> i32;
        fn NtResumeProcess(process: *mut std::ffi::c_void) -> i32;
    }

    pub fn set_paused(child: &Child, paused: bool) -> bool {
        let process = child.as_raw_handle() as *mut std::ffi::c_void;
        unsafe { (if paused { NtSuspendProcess(process) } else { NtResumeProcess(process) }) >= 0 }
    }

    /// False when the app is already open. The first one keeps the name taken until it ends.
    pub fn first_instance() -> bool {
        use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
        use windows_sys::Win32::System::Threading::CreateMutexW;
        let name = wide("Local\\MomentReel-A17C8E6B-6D71-4F91-9A2D-2A4B8F61B903");
        // The handle is never closed: Windows releases it when the process ends.
        let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
        handle.is_null() || unsafe { GetLastError() } != ERROR_ALREADY_EXISTS
    }

    /// Lets the app that is already open come to the front; only the newest process may allow that.
    pub fn allow_foreground() {
        unsafe { windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(u32::MAX) };
    }

    /// Progress on the taskbar button. Failing only means that nothing is shown there.
    pub fn taskbar(window: isize, state: super::Taskbar) {
        use super::Taskbar;
        use windows::Win32::Foundation::HWND;
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
        use windows::Win32::UI::Shell::{ITaskbarList3, TaskbarList, TBPF_INDETERMINATE, TBPF_NOPROGRESS, TBPF_NORMAL, TBPF_PAUSED};
        let window = HWND(window as *mut std::ffi::c_void);
        // Called on the window thread, where the window library has started COM.
        unsafe {
            let Ok(list) = CoCreateInstance::<_, ITaskbarList3>(&TaskbarList, None, CLSCTX_INPROC_SERVER) else { return };
            if list.HrInit().is_err() {
                return;
            }
            let (flag, value) = match state {
                Taskbar::Off => (TBPF_NOPROGRESS, None),
                Taskbar::Waiting => (TBPF_INDETERMINATE, None),
                Taskbar::Running(done, total) => (TBPF_NORMAL, Some((done, total))),
                Taskbar::Paused(done, total) => (TBPF_PAUSED, Some((done, total))),
            };
            if let Some((done, total)) = value {
                let _ = list.SetProgressValue(window, done, total);
            }
            let _ = list.SetProgressState(window, flag);
        }
    }

    pub fn hide_console(command: &mut Command) {
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    /// Puts a child in a job that Windows kills when this application ends for any reason.
    pub fn kill_with_parent(child: &Child) {
        static JOB: OnceLock<Option<usize>> = OnceLock::new();
        let job = *JOB.get_or_init(|| unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if job.is_null() {
                return None;
            }
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let set = SetInformationJobObject(job, JobObjectExtendedLimitInformation,
                &info as *const _ as *const _, std::mem::size_of_val(&info) as u32);
            (set != 0).then_some(job as usize)
        });
        let process = child.as_raw_handle() as _;
        let tied = job.is_some_and(|job| unsafe { AssignProcessToJobObject(job as _, process) } != 0);
        // A process that already ended cannot be assigned and needs no guard.
        if !tied && unsafe { WaitForSingleObject(process, 0) } == WAIT_TIMEOUT {
            UNGUARDED.store(true, Ordering::Relaxed);
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn taskbar(_window: isize, _state: super::Taskbar) {}

    pub fn first_instance() -> bool {
        true
    }

    pub fn allow_foreground() {}

    use super::*;

    pub fn move_no_replace(from: &Path, to: &Path) -> io::Result<()> {
        let mut target = std::fs::File::create_new(to)?;
        let copied = std::fs::File::open(from).and_then(|mut s| io::copy(&mut s, &mut target));
        if let Err(e) = copied {
            let _ = std::fs::remove_file(to);
            return Err(e);
        }
        std::fs::remove_file(from)
    }
    pub fn drives() -> io::Result<Vec<Drive>> {
        Ok(Vec::new())
    }
    pub fn free_bytes(_path: &Path) -> Option<u64> {
        None
    }
    pub fn shell_open(path: &Path) -> io::Result<()> {
        Command::new(path).spawn().map(|_| ())
    }
    pub fn hide_console(_command: &mut Command) {}
    pub fn set_paused(child: &Child, paused: bool) -> bool {
        let signal = if paused { "-STOP" } else { "-CONT" };
        Command::new("kill").args([signal, &child.id().to_string()]).status().is_ok_and(|s| s.success())
    }
    pub fn kill_with_parent(_child: &Child) {}
}

pub use imp::*;

/// Whether the system speaks Dutch; every other language gets English.
pub fn system_dutch() -> bool {
    #[cfg(windows)]
    {
        // The last ten bits are the language; 0x13 is Dutch.
        unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() & 0x3ff == 0x13 }
    }
    #[cfg(not(windows))]
    {
        ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|name| std::env::var(name).ok()).find(|v| !v.is_empty())
            .is_some_and(|v| v.to_lowercase().starts_with("nl"))
    }
}
