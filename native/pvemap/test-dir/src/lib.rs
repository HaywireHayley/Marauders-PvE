//! A test's own folder under the system temp dir, removed when the test ends, passed or failed. Without this the
//! runs pile up until `/tmp` is full.

use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

#[derive(Debug)]
pub struct TestDir(PathBuf);

impl TestDir {
    /// A fresh empty folder. `name` says whose it is.
    pub fn new(name: &str) -> TestDir {
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("{name}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a test folder");
        TestDir(dir)
    }

    /// `value`, which lives in this folder: the folder goes when the value does.
    pub fn holding<T>(self, value: T) -> InDir<T> {
        InDir { value, _dir: self }
    }
}

impl Deref for TestDir {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for TestDir {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<std::ffi::OsStr> for TestDir {
    fn as_ref(&self) -> &std::ffi::OsStr {
        self.0.as_os_str()
    }
}

impl PartialEq<TestDir> for PathBuf {
    fn eq(&self, other: &TestDir) -> bool {
        *self == other.0
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

static AT_EXIT: Mutex<Vec<TestDir>> = Mutex::new(Vec::new());

/// A folder for something a test never gets to drop, such as a server whose threads run until the test program ends.
/// Removed when the program exits.
pub fn for_the_run(name: &str) -> PathBuf {
    extern "C" {
        fn atexit(run: extern "C" fn()) -> i32;
    }
    extern "C" fn remove() {
        AT_EXIT.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
    let dir = TestDir::new(name);
    let path = dir.to_path_buf();
    let mut kept = AT_EXIT.lock().unwrap_or_else(|e| e.into_inner());
    if kept.is_empty() {
        // SAFETY: `atexit` is the C runtime's, which every test program links; `remove` takes nothing.
        unsafe { atexit(remove) };
    }
    kept.push(dir);
    path
}

/// A value with the folder it lives in; used as the value itself.
pub struct InDir<T> {
    // dropped first, so anything it writes on the way out is removed with the folder
    value: T,
    _dir: TestDir,
}

impl<T> Deref for InDir<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> DerefMut for InDir<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

impl<T: AsRef<Path>> AsRef<Path> for InDir<T> {
    fn as_ref(&self) -> &Path {
        self.value.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_goes_with_the_test_even_one_that_fails() {
        let mut at = PathBuf::new();
        let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let dir = TestDir::new("test-dir-self");
            at = dir.to_path_buf();
            std::fs::write(dir.join("a"), "a").unwrap();
            panic!("the test fails");
        }));
        assert!(failed.is_err() && !at.as_os_str().is_empty() && !at.exists());
    }
}
