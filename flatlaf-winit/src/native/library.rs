//! Loading of native libraries (port of `NativeLibrary` and `FlatNativeLibrary`).
//!
//! In the Java version, the functions of the other modules are in native libraries that belong to `flatlaf.jar`.
//! Here, they are compiled into the application. [`is_used`] tells whether the look and feel uses them.
//!
//! Applications can use [`NativeLibrary`] for their own libraries. [`NativeLibrary::for_platform`] searches for a
//! library in the same way as FlatLaf does in Java.

use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::mem::ManuallyDrop;
use std::path::{Path, PathBuf};
use std::sync::Once;
use std::time::{SystemTime, UNIX_EPOCH};

use flatlaf::laf::system_properties::{self, NATIVE_LIBRARY_PATH, USE_NATIVE_LIBRARY};
use flatlaf::util::{logging, string_utils, system_info};
use libloading::Library;

const DELETE_SUFFIX: &str = ".delete";

/// Whether the look and feel uses native functions, which can be disabled with the system property
/// `flatlaf.useNativeLibrary`.
pub fn is_used() -> bool {
    system_properties::get_boolean(USE_NATIVE_LIBRARY, true)
}

//---- NativeLibrary ----

/// Native library (.dll, .so or .dylib), which stays loaded until the application exits.
///
/// If loading fails, a message is logged and [`NativeLibrary::is_loaded`] returns `false`.
#[derive(Debug)]
pub struct NativeLibrary(Option<ManuallyDrop<Library>>);

impl NativeLibrary {
    /// Loads a library that is embedded in the application (e.g. with `include_bytes!`).
    /// It is copied to the temporary folder of the user.
    ///
    /// The name of the library is without prefix "lib" and without extension.
    ///
    /// # Safety
    /// Loading a library runs its initialization code. See [`Library::new`].
    pub unsafe fn from_bytes(library_name: &str, bytes: &[u8], supported: bool) -> NativeLibrary {
        if !supported {
            return NativeLibrary(None);
        }
        // SAFETY: same as for this function
        NativeLibrary(logged(unsafe { load_from_bytes(&map_library_name(library_name), bytes) }))
    }

    /// Loads a library from a file.
    ///
    /// # Safety
    /// Loading a library runs its initialization code. See [`Library::new`].
    pub unsafe fn from_file(file: &Path, supported: bool) -> NativeLibrary {
        if !supported {
            return NativeLibrary(None);
        }
        // SAFETY: same as for this function
        NativeLibrary(logged(unsafe { load(file) }))
    }

    /// Loads a library that the operating system searches in its standard folders
    /// (e.g. `PATH` on Windows or `LD_LIBRARY_PATH` on Linux). A missing library is not logged.
    ///
    /// The name of the library is without prefix "lib" and without extension.
    ///
    /// # Safety
    /// Loading a library runs its initialization code. See [`Library::new`].
    pub unsafe fn from_system(library_name: &str, supported: bool) -> NativeLibrary {
        if !supported {
            return NativeLibrary(None);
        }
        let name = map_library_name(library_name);
        // SAFETY: same as for this function
        match unsafe { Library::new(&name) } {
            Err(e) if is_not_found(&e, &name) => NativeLibrary(None),
            r => NativeLibrary(logged(r.map(ManuallyDrop::new).map_err(|e| e.to_string()))),
        }
    }

    /// Loads the library for the current operating system and CPU (port of `FlatNativeLibrary.createNativeLibrary()`).
    /// The name of the library is `<base_name>-<classifier>` (see [`classifier`]).
    ///
    /// The library is searched:
    /// - in the folder that is specified in the system property `flatlaf.nativeLibraryPath`,
    ///   or in the standard folders of the operating system if the property is `system`
    /// - beside the executable; the name starts with the name of the executable
    ///   (e.g. `myapp-<base_name>-windows-x86_64.dll`)
    /// - in the given bytes
    ///
    /// # Safety
    /// Loading a library runs its initialization code. See [`Library::new`].
    pub unsafe fn for_platform(base_name: &str, embedded: Option<&[u8]>) -> NativeLibrary {
        if !is_used() {
            return NativeLibrary(None);
        }
        let Some(classifier) = classifier() else { return NativeLibrary(None) };
        let library_name = format!("{base_name}-{classifier}");
        let executable = std::env::current_exe().ok();
        let beside_name = executable.as_deref().map(|e| library_name_beside(e, base_name, &classifier));

        if let Some(path) = system_properties::get(NATIVE_LIBRARY_PATH) {
            if path == "system" {
                // SAFETY: same as for this function
                let library = unsafe { Self::from_system(&library_name, true) };
                if library.is_loaded() {
                    return library;
                }
                logging::severe(&format!("FlatLaf: Native library '{}' not found in the library path of the system.", map_library_name(&library_name)));
            } else {
                let mut names = vec![map_library_name(&library_name)];
                names.extend(beside_name.clone());
                if let Some(file) = names.iter().map(|n| Path::new(&path).join(n)).find(|f| f.exists()) {
                    // SAFETY: same as for this function
                    return unsafe { Self::from_file(&file, true) };
                }
                logging::severe(&format!("FlatLaf: Native library '{}' not found in '{path}'.", names.join("' or '")));
            }
        }

        if let Some(file) = executable.zip(beside_name).and_then(|(e, n)| find_beside(&e, &n)) {
            // SAFETY: same as for this function
            return unsafe { Self::from_file(&file, true) };
        }

        // SAFETY: same as for this function
        embedded.map_or(NativeLibrary(None), |b| unsafe { Self::from_bytes(&library_name, b, true) })
    }

    /// Returns whether the library is loaded. This is not the case if it is not supported on the current platform
    /// or if loading failed.
    pub fn is_loaded(&self) -> bool {
        self.0.is_some()
    }

    /// Checks the API version, which the given function of the library returns. If it is wrong, a message is logged
    /// and the library is not used.
    ///
    /// # Safety
    /// The function must have the type `extern "C" fn() -> i32`.
    pub unsafe fn check_api_version(self, function: &str, expected: i32) -> NativeLibrary {
        if !self.is_loaded() {
            return self;
        }
        // SAFETY: the caller guarantees the type
        let Some(f) = (unsafe { self.get::<unsafe extern "C" fn() -> i32>(function) }) else {
            logging::severe("FlatLaf: Failed to get API version of native library. Ignoring native library.");
            return NativeLibrary(None);
        };
        // SAFETY: the caller guarantees the type
        let actual = unsafe { f() };
        if actual != expected {
            logging::severe(&format!("FlatLaf: Wrong API version in native library (expected {expected}, actual {actual}). Ignoring native library."));
            return NativeLibrary(None);
        }
        self
    }

    /// Returns a function (or a pointer to a variable) of the library.
    ///
    /// # Safety
    /// `T` must be the type of the function.
    pub unsafe fn get<T: Copy>(&self, name: &str) -> Option<T> {
        // SAFETY: the caller guarantees the type; the library is never unloaded
        unsafe { self.0.as_ref()?.get::<T>(name.as_bytes()) }.ok().map(|s| *s)
    }
}

fn logged<T>(r: Result<T, String>) -> Option<T> {
    r.map_err(|e| logging::severe(&e)).ok()
}

/// # Safety
/// See [`Library::new`].
unsafe fn load(file: &Path) -> Result<ManuallyDrop<Library>, String> {
    // without folder, the library would be searched by the operating system
    let file = std::path::absolute(file).map_err(|e| format!("{}: {e}", file.display()))?;
    // SAFETY: same as for this function
    unsafe { Library::new(&file) }.map(ManuallyDrop::new).map_err(|e| format!("{}: {e}", file.display()))
}

/// # Safety
/// See [`Library::new`].
unsafe fn load_from_bytes(file_name: &str, bytes: &[u8]) -> Result<ManuallyDrop<Library>, String> {
    let (temp_file, mut file) = create_temp_file(&temp_dir().map_err(|e| e.to_string())?, file_name).map_err(|e| e.to_string())?;
    let written = file.write_all(bytes).map_err(|e| e.to_string());
    // Windows does not load files that are open for writing
    drop(file);
    // SAFETY: same as for this function
    let result = written.and_then(|()| unsafe { load(&temp_file) });
    delete_or_mark_for_deletion(&temp_file);
    result
}

/// Whether the library itself (not another library that it needs) does not exist.
fn is_not_found(e: &libloading::Error, file_name: &str) -> bool {
    let message = e.to_string();
    if cfg!(windows) {
        // ERROR_MOD_NOT_FOUND
        let error = std::error::Error::source(e).and_then(|s| s.downcast_ref::<io::Error>()).and_then(io::Error::raw_os_error);
        error == Some(126)
    } else if cfg!(target_os = "macos") {
        message.contains("no such file")
    } else {
        message.starts_with(&format!("{file_name}: cannot open shared object file"))
    }
}

//---- names ----

/// Adds prefix and suffix to the name of a library:
/// - Windows: name + ".dll"
/// - macOS: "lib" + name + ".dylib"
/// - Linux: "lib" + name + ".so"
pub fn map_library_name(library_name: &str) -> String {
    libloading::library_filename(library_name).to_string_lossy().into_owned()
}

/// Name of the operating system and of the CPU in the names of libraries, e.g. `windows-x86_64`, `macos-arm64` or
/// `linux-x86_64`. Returns `None` if there are no libraries for the platform.
pub fn classifier() -> Option<String> {
    classifier_for(std::env::consts::OS, std::env::consts::ARCH)
}

fn classifier_for(os: &str, arch: &str) -> Option<String> {
    let arch = if arch == "aarch64" { "arm64" } else { arch };
    match (os, arch) {
        ("windows", "arm64" | "x86_64" | "x86") | ("macos", "arm64" | "x86_64") | ("linux", _) => Some(format!("{os}-{arch}")),
        _ => None,
    }
}

/// Name of a library that is stored beside the executable.
fn library_name_beside(executable: &Path, base_name: &str, classifier: &str) -> String {
    let name = executable.file_stem().unwrap_or_default().to_string_lossy();
    let infix = if name.contains(base_name) { String::new() } else { format!("-{base_name}") };
    format!("{name}{infix}-{classifier}{}", std::env::consts::DLL_SUFFIX)
}

/// Searches for a library in the folder of the executable, or in `../bin` if the folder is named `lib`.
fn find_beside(executable: &Path, library_name: &str) -> Option<PathBuf> {
    let dir = executable.parent()?;
    let mut files = vec![dir.join(library_name)];
    if dir.file_name().is_some_and(|n| n.eq_ignore_ascii_case("lib")) {
        files.push(dir.parent()?.join("bin").join(library_name));
    }
    files.into_iter().find(|f| f.is_file())
}

//---- temporary files ----

fn temp_dir() -> io::Result<PathBuf> {
    static DELETE_TEMPORARY: Once = Once::new();

    let mut dir = std::env::temp_dir();
    if system_info::is_windows() {
        // On Windows, loaded libraries cannot be deleted; they will be deleted on next application startup.
        // The default temporary folder may contain hundreds or thousands of files. To make searching for
        // "marked for deletion" files as fast as possible, use a folder that contains only native libraries.
        dir.push("flatlaf.temp");
        fs::create_dir_all(&dir)?;
        // delete no longer needed temporary files (from already exited applications)
        DELETE_TEMPORARY.call_once(|| delete_temporary_files(&dir));
    }
    Ok(dir)
}

/// Creates a new file; never uses an existing file (or link) of somebody else.
fn create_temp_file(dir: &Path, file_name: &str) -> io::Result<(PathBuf, File)> {
    let (prefix, suffix) = file_name.rsplit_once('.').map_or((file_name, String::new()), |(p, s)| (p, format!(".{s}")));
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    // append a counter to avoid collisions
    for i in 0u64.. {
        let path = dir.join(format!("{prefix}-{nanos}{i}{suffix}"));
        match options.open(&path) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
            r => return r.map(|f| (path, f)),
        }
    }
    unreachable!()
}

/// Deletes files for which a marker file exists.
fn delete_temporary_files(dir: &Path) {
    for marker in fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()) {
        let Some(name) = marker.file_name().and_then(OsStr::to_str).filter(|n| n.ends_with(DELETE_SUFFIX)) else { continue };
        let file = marker.with_file_name(string_utils::remove_trailing(name, DELETE_SUFFIX));
        if !file.exists() || fs::remove_file(&file).is_ok() {
            let _ = fs::remove_file(&marker);
        }
    }
}

fn delete_or_mark_for_deletion(file: &Path) {
    if fs::remove_file(file).is_ok() {
        return;
    }
    // not possible to delete on Windows because the file is locked
    // --> create "to delete" marker file (used at next startup)
    let mut marker = file.as_os_str().to_owned();
    marker.push(DELETE_SUFFIX);
    let _ = File::create(marker);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestDir(PathBuf);

    impl TestDir {
        fn new(name: &str) -> TestDir {
            let dir = std::env::temp_dir().join(format!("flatlaf-test-{name}-{}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            TestDir(dir)
        }
    }
    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn names() {
        let name = map_library_name("test");
        assert_eq!(name, format!("{}test{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX));

        let c = |os, arch| classifier_for(os, arch);
        assert_eq!(c("windows", "aarch64").as_deref(), Some("windows-arm64"));
        assert_eq!(c("windows", "x86").as_deref(), Some("windows-x86"));
        assert_eq!(c("macos", "aarch64").as_deref(), Some("macos-arm64"));
        assert_eq!(c("linux", "x86_64").as_deref(), Some("linux-x86_64"));
        assert_eq!(c("linux", "riscv64").as_deref(), Some("linux-riscv64"));
        assert_eq!(c("macos", "x86"), None);
        assert_eq!(c("freebsd", "x86_64"), None);

        let ext = std::env::consts::DLL_SUFFIX;
        assert_eq!(library_name_beside(Path::new("/x/myapp"), "flatlaf", "linux-x86_64"), format!("myapp-flatlaf-linux-x86_64{ext}"));
        assert_eq!(library_name_beside(Path::new("/x/flatlaf-demo.exe"), "flatlaf", "windows-x86"), format!("flatlaf-demo-windows-x86{ext}"));
    }

    #[test]
    fn library_beside_executable() {
        let dir = TestDir::new("beside");
        let (lib, bin) = (dir.0.join("lib"), dir.0.join("bin"));
        fs::create_dir_all(&lib).unwrap();
        fs::create_dir_all(&bin).unwrap();
        let find = || find_beside(&lib.join("app"), "a.so");
        assert_eq!(find(), None);
        fs::write(bin.join("a.so"), "").unwrap();
        assert_eq!(find(), Some(bin.join("a.so")));
        fs::write(lib.join("a.so"), "").unwrap();
        assert_eq!(find(), Some(lib.join("a.so")));
    }

    #[test]
    fn temporary_files() {
        let dir = TestDir::new("temp");
        let (a, _) = create_temp_file(&dir.0, "libx.so").unwrap();
        let (b, _) = create_temp_file(&dir.0, "libx.so").unwrap();
        assert_ne!(a, b);
        assert!(b.file_name().unwrap().to_str().is_some_and(|n| n.starts_with("libx-") && n.ends_with(".so")));

        // files that are marked for deletion
        let marker = |f: &Path| dir.0.join(format!("{}{DELETE_SUFFIX}", f.file_name().unwrap().to_str().unwrap()));
        fs::write(marker(&a), "").unwrap();
        fs::write(dir.0.join("gone.dll.delete"), "").unwrap();
        delete_temporary_files(&dir.0);
        let files: Vec<PathBuf> = fs::read_dir(&dir.0).unwrap().map(|e| e.unwrap().path()).collect();
        assert_eq!(files.iter().collect::<Vec<_>>(), [&b]);

        delete_or_mark_for_deletion(&b);
        assert!(!b.exists() && !marker(&b).exists());
        // a folder cannot be deleted like a file
        let folder = dir.0.join("folder");
        fs::create_dir(&folder).unwrap();
        delete_or_mark_for_deletion(&folder);
        assert!(marker(&folder).exists());
    }

    #[test]
    fn invalid_libraries() {
        // SAFETY: no library is loaded
        unsafe {
            assert!(!NativeLibrary::from_bytes("flatlaf-invalid", b"no library", true).is_loaded());
            assert!(!NativeLibrary::from_file(Path::new("does-not-exist.so"), true).is_loaded());
            assert!(!NativeLibrary::from_system("flatlaf-does-not-exist", true).is_loaded());
            assert!(!NativeLibrary::for_platform("flatlaf-does-not-exist", None).is_loaded());
        }
    }

    /// Uses a library of the system.
    #[cfg(any(windows, all(target_os = "linux", target_env = "gnu")))]
    #[test]
    fn load_libraries() {
        #[cfg(windows)]
        const SYSTEM_LIBRARY: (&str, &str) = ("version", "GetFileVersionInfoSizeW");
        #[cfg(not(windows))]
        const SYSTEM_LIBRARY: (&str, &str) = ("libm.so.6", "cos");

        #[cfg(windows)]
        let file = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32").join("version.dll");
        #[cfg(not(windows))]
        let file = {
            // find the file of the loaded library
            // SAFETY: standard library of the system
            let _m = unsafe { Library::new(SYSTEM_LIBRARY.0) }.unwrap();
            let maps = fs::read_to_string("/proc/self/maps").unwrap();
            PathBuf::from(maps.lines().filter_map(|l| l.split_whitespace().last()).find(|p| p.contains("/libm.so") || p.contains("/libm-")).unwrap())
        };
        let function = SYSTEM_LIBRARY.1;

        // SAFETY: harmless libraries of the system; functions are not invoked
        unsafe {
            let library = NativeLibrary::from_file(&file, true);
            assert!(library.is_loaded());
            assert!(library.get::<*const ()>(function).is_some());
            assert!(library.get::<*const ()>("noSuchFunction").is_none());
            assert!(!library.check_api_version("noSuchFunction", 1).is_loaded());

            assert!(!NativeLibrary::from_file(&file, false).is_loaded());
            #[cfg(windows)]
            assert!(NativeLibrary::from_system(SYSTEM_LIBRARY.0, true).is_loaded());

            let bytes = fs::read(&file).unwrap();
            assert!(NativeLibrary::from_bytes("flatlaf-embedded", &bytes, true).is_loaded());
            // the temporary file is deleted, or marked for deletion on Windows
            let left = fs::read_dir(temp_dir().unwrap()).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().contains("flatlaf-embedded")).count();
            assert_eq!(left, if cfg!(windows) { 2 } else { 0 });
        }
    }
}
