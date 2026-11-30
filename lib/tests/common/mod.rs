use flate2::read::GzDecoder;
use std::{
    error::Error,
    fs, io,
    path::{Component, Path, PathBuf},
    process,
    sync::OnceLock,
    thread,
};
use tar::Archive;

/// Result type for test suite setup operations, which may run on a separate thread.
type SetupResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

/// URL of the source archive of the latest Nanopublication test suite, on its `main` branch.
const TESTSUITE_ARCHIVE_URL: &str =
    "https://github.com/Nanopublication/nanopub-testsuite/archive/refs/heads/main.tar.gz";

/// Root directory of the extracted test suite, initialized once per test binary.
static TESTSUITE_ROOT: OnceLock<PathBuf> = OnceLock::new();

/// Return the root directory of the latest Nanopublication test suite.
///
/// The suite is downloaded once per test binary and extracted into the Cargo target directory,
/// replacing the copy left by a previous run.
///
/// # Returns
///
/// The path of the directory containing the `valid`, `invalid` and `transform` folders.
///
/// # Panics
///
/// Panics if the test suite cannot be downloaded or extracted.
pub fn testsuite_root() -> &'static Path {
    TESTSUITE_ROOT.get_or_init(|| {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("nanopub-testsuite");
        download_testsuite(&root)
            .unwrap_or_else(|e| panic!("Failed to download the latest nanopub test suite: {e}"));
        root
    })
}

/// Download the latest test suite archive and extract it into the given directory.
///
/// # Arguments
///
/// * `root` - The directory the test suite is extracted into.
///
/// # Errors
///
/// Returns an error if the archive cannot be downloaded or extracted.
fn download_testsuite(root: &Path) -> SetupResult<()> {
    let archive = fetch_archive(TESTSUITE_ARCHIVE_URL.to_string())?;
    let staging = root.with_extension(format!("partial-{}", process::id()));
    extract_without_top_directory(&archive, &staging)?;
    replace_directory(&staging, root)
}

/// Fetch the archive at the given URL on a dedicated thread, so it can be called from both sync and async tests.
///
/// # Arguments
///
/// * `url` - The URL of the archive to download.
///
/// # Returns
///
/// The raw bytes of the archive.
///
/// # Errors
///
/// Returns an error if the request fails or the server responds with a non-success status.
fn fetch_archive(url: String) -> SetupResult<Vec<u8>> {
    thread::spawn(move || -> SetupResult<Vec<u8>> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        runtime.block_on(async {
            let response = reqwest::get(&url).await?.error_for_status()?;
            Ok(response.bytes().await?.to_vec())
        })
    })
    .join()
    .map_err(|_| "The archive download thread panicked")?
}

/// Extract a gzipped tarball into the given directory, dropping the top-level directory GitHub adds to archives.
///
/// # Arguments
///
/// * `archive` - The bytes of the gzipped tarball.
/// * `destination` - The directory the archive content is extracted into.
///
/// # Errors
///
/// Returns an error if the archive is malformed or a file cannot be written.
fn extract_without_top_directory(archive: &[u8], destination: &Path) -> SetupResult<()> {
    let mut tarball = Archive::new(GzDecoder::new(archive));
    for entry in tarball.entries()? {
        let mut entry = entry?;
        let entry_type = entry.header().entry_type();
        if !entry_type.is_file() && !entry_type.is_dir() {
            continue;
        }
        let Some(relative_path) = strip_top_directory(&entry.path()?) else {
            continue;
        };
        let target = destination.join(relative_path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        entry.unpack(&target)?;
    }
    Ok(())
}

/// Remove the first component of an archive entry path, rejecting paths that could escape the destination.
///
/// # Arguments
///
/// * `path` - The path of the entry inside the archive.
///
/// # Returns
///
/// The path relative to the archive top-level directory, or `None` for the top-level directory itself
/// and for unsafe paths.
fn strip_top_directory(path: &Path) -> Option<PathBuf> {
    let relative: PathBuf = path.components().skip(1).collect();
    let is_safe = relative
        .components()
        .all(|component| matches!(component, Component::Normal(_)));
    (is_safe && !relative.as_os_str().is_empty()).then_some(relative)
}

/// Replace the given directory with a fully extracted staging directory.
///
/// # Arguments
///
/// * `staging` - The directory holding the extracted test suite.
/// * `root` - The final location of the test suite, removed first if it exists.
///
/// # Errors
///
/// Returns an error if the previous directory cannot be removed or the staging directory cannot be moved.
fn replace_directory(staging: &Path, root: &Path) -> SetupResult<()> {
    if root.exists() {
        fs::remove_dir_all(root)?;
    }
    fs::rename(staging, root)
        .map_err(|e| io::Error::new(e.kind(), format!("{e}: {}", root.display())))?;
    Ok(())
}
