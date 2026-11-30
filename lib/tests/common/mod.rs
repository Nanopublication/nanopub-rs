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

/// URL template of the Nanopublication test suite source archive, where `{commit}` is replaced by the commit SHA.
const TESTSUITE_ARCHIVE_URL: &str =
    "https://github.com/Nanopublication/nanopub-testsuite/archive/{commit}.tar.gz";

/// Commit of the Nanopublication test suite the tests run against, shared with the Python and JavaScript tests.
const TESTSUITE_COMMIT: &str = include_str!("../resources/testsuite.commit");

/// Root directory of the extracted test suite, initialized once per test binary.
static TESTSUITE_ROOT: OnceLock<PathBuf> = OnceLock::new();

/// Return the root directory of the Nanopublication test suite at the pinned commit.
///
/// The suite is downloaded and extracted into the Cargo target directory on first use,
/// and reused by later test runs until the pinned commit changes.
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
        let commit = TESTSUITE_COMMIT.trim();
        let root =
            Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("nanopub-testsuite-{commit}"));
        if !root.is_dir() {
            download_testsuite(commit, &root).unwrap_or_else(|e| {
                panic!("Failed to download the nanopub test suite at {commit}: {e}")
            });
        }
        root
    })
}

/// Download the test suite archive at the given commit and extract it into the given directory.
///
/// # Arguments
///
/// * `commit` - The commit SHA of the test suite to download.
/// * `root` - The directory the test suite is extracted into.
///
/// # Errors
///
/// Returns an error if the archive cannot be downloaded or extracted.
fn download_testsuite(commit: &str, root: &Path) -> SetupResult<()> {
    let archive = fetch_archive(TESTSUITE_ARCHIVE_URL.replace("{commit}", commit))?;
    let staging = root.with_extension(format!("partial-{}", process::id()));
    extract_without_top_directory(&archive, &staging)?;
    publish_staged_directory(&staging, root)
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

/// Move a fully extracted staging directory to its final location, tolerating a concurrent run that did it first.
///
/// # Arguments
///
/// * `staging` - The directory holding the extracted test suite.
/// * `root` - The final location of the test suite.
///
/// # Errors
///
/// Returns an error if the staging directory cannot be moved and the final location does not exist.
fn publish_staged_directory(staging: &Path, root: &Path) -> SetupResult<()> {
    match fs::rename(staging, root) {
        Ok(()) => Ok(()),
        Err(_) if root.is_dir() => {
            fs::remove_dir_all(staging)?;
            Ok(())
        }
        Err(e) => Err(Box::new(io::Error::new(
            e.kind(),
            format!("{e}: {}", root.display()),
        ))),
    }
}
