mod common;

use common::testsuite_root;
use nanopub::{Nanopub, NpProfile, ProfileBuilder};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    path::PathBuf,
};

/// Invalid nanopubs of the test suite that the library currently fails to reject, as `<subfolder>/<file>`.
const INVALID_NANOPUBS_ACCEPTED_BY_CHECK: [&str; 6] = [
    "plain/assertion_graph_uri_not_matching.trig",
    "plain/graphs_uris_equal.trig",
    "plain/illtyped_datatypes_in_assertion.trig",
    "plain/provenance_graph_uri_not_matching.trig",
    "plain/pubinfo_graph_uri_not_matching.trig",
    "trusty/trusty2.trig",
];

/// Valid nanopubs of the test suite signed with an algorithm the library does not support.
const UNSUPPORTED_SIGNATURE_ALGORITHMS: [&str; 1] = ["signed/simple1-signed-dsa.1024.trig"];

/// Invalid plain nanopubs that become valid once signed, since signing adds the missing publication info.
const MADE_VALID_BY_SIGNING: [&str; 2] = ["plain/emptyinfo.trig", "plain/noinfolink.trig"];

/// A TriG file of the test suite.
struct TestSuiteFile {
    /// Identifier of the file, as `<subfolder>/<file>`.
    id: String,
    /// Absolute path of the file.
    path: PathBuf,
}

/// Load the test profile used to sign and publish nanopubs.
///
/// # Returns
///
/// A profile without ORCID, signing with the test RSA key.
///
/// # Panics
///
/// Panics if the profile file cannot be loaded.
fn get_profile() -> NpProfile {
    ProfileBuilder::from_file("tests/resources/profile_no_orcid.yml").unwrap()
}

/// List the TriG files of a test suite category and subfolder, sorted by name.
///
/// # Arguments
///
/// * `category` - Either `valid` or `invalid`.
/// * `subfolder` - One of `plain`, `signed` or `trusty`.
///
/// # Returns
///
/// The TriG files of the subfolder.
///
/// # Errors
///
/// Returns an error if the subfolder cannot be read.
fn trig_files(category: &str, subfolder: &str) -> Result<Vec<TestSuiteFile>, Box<dyn Error>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(testsuite_root().join(category).join(subfolder))? {
        let path = entry?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "trig")
        {
            let file_name = path.file_name().unwrap_or_default().to_string_lossy();
            let id = format!("{subfolder}/{file_name}");
            files.push(TestSuiteFile { id, path });
        }
    }
    files.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(files)
}

/// Check whether a nanopub file is parsed and passes the library check.
///
/// # Arguments
///
/// * `file` - The test suite file to check.
///
/// # Returns
///
/// `true` if the nanopub is accepted, `false` if parsing or checking fails.
///
/// # Errors
///
/// Returns an error if the file cannot be read.
fn is_accepted_by_check(file: &TestSuiteFile) -> Result<bool, Box<dyn Error>> {
    let np_rdf = fs::read_to_string(&file.path)?;
    Ok(Nanopub::new(&np_rdf).and_then(|np| np.check()).is_ok())
}

/// Assert that every valid nanopub of a subfolder passes the check, except those using unsupported algorithms.
///
/// # Arguments
///
/// * `subfolder` - One of `plain`, `signed` or `trusty`.
///
/// # Errors
///
/// Returns an error if the test suite files cannot be read.
fn assert_valid_nanopubs_pass_check(subfolder: &str) -> Result<(), Box<dyn Error>> {
    let mut rejected = BTreeSet::new();
    for file in trig_files("valid", subfolder)? {
        if !UNSUPPORTED_SIGNATURE_ALGORITHMS.contains(&file.id.as_str())
            && !is_accepted_by_check(&file)?
        {
            rejected.insert(file.id);
        }
    }
    assert!(
        rejected.is_empty(),
        "Valid nanopubs rejected by check: {rejected:#?}"
    );
    Ok(())
}

/// Assert that the invalid nanopubs of a subfolder accepted by the check are exactly the known ones.
///
/// # Arguments
///
/// * `subfolder` - One of `plain`, `signed` or `trusty`.
///
/// # Errors
///
/// Returns an error if the test suite files cannot be read.
fn assert_invalid_nanopubs_fail_check(subfolder: &str) -> Result<(), Box<dyn Error>> {
    let mut accepted = BTreeSet::new();
    for file in trig_files("invalid", subfolder)? {
        if is_accepted_by_check(&file)? {
            accepted.insert(file.id);
        }
    }
    let known_accepted: BTreeSet<String> = INVALID_NANOPUBS_ACCEPTED_BY_CHECK
        .iter()
        .filter(|id| id.starts_with(&format!("{subfolder}/")))
        .map(|id| id.to_string())
        .collect();
    assert_eq!(
        accepted, known_accepted,
        "Invalid nanopubs accepted by check differ from the known ones: update INVALID_NANOPUBS_ACCEPTED_BY_CHECK"
    );
    Ok(())
}

/// Sign and publish a transform input of the test suite to the test server.
///
/// # Arguments
///
/// * `file_name` - The name of the input file in `transform/plain`.
///
/// # Returns
///
/// The published nanopub.
///
/// # Errors
///
/// Returns an error if the file cannot be read, or the nanopub cannot be signed or published.
async fn publish_transform_input(file_name: &str) -> Result<Nanopub, Box<dyn Error>> {
    let np_rdf = fs::read_to_string(testsuite_root().join("transform/plain").join(file_name))?;
    Ok(Nanopub::new(&np_rdf)?
        .publish(Some(&get_profile()), None)
        .await?)
}

#[test]
fn testsuite_sign_and_check_valid_plain() -> Result<(), Box<dyn Error>> {
    let profile = get_profile();
    let mut failures = BTreeMap::new();
    for file in trig_files("valid", "plain")? {
        let np_rdf = fs::read_to_string(&file.path)?;
        let signed_and_checked = Nanopub::new(&np_rdf)
            .and_then(|np| np.sign(&profile))
            .and_then(|np| np.check());
        if let Err(e) = signed_and_checked {
            failures.insert(file.id, e.to_string());
        }
    }
    assert!(
        failures.is_empty(),
        "Valid plain nanopubs failing to sign and check: {failures:#?}"
    );
    Ok(())
}

#[test]
fn testsuite_check_valid_plain() -> Result<(), Box<dyn Error>> {
    assert_valid_nanopubs_pass_check("plain")
}

#[test]
fn testsuite_check_valid_signed() -> Result<(), Box<dyn Error>> {
    assert_valid_nanopubs_pass_check("signed")
}

#[test]
fn testsuite_check_valid_trusty() -> Result<(), Box<dyn Error>> {
    assert_valid_nanopubs_pass_check("trusty")
}

#[test]
fn testsuite_check_invalid_plain() -> Result<(), Box<dyn Error>> {
    assert_invalid_nanopubs_fail_check("plain")
}

#[test]
fn testsuite_check_invalid_signed() -> Result<(), Box<dyn Error>> {
    assert_invalid_nanopubs_fail_check("signed")
}

#[test]
fn testsuite_check_invalid_trusty() -> Result<(), Box<dyn Error>> {
    assert_invalid_nanopubs_fail_check("trusty")
}

#[test]
fn testsuite_sign_invalid_plain() -> Result<(), Box<dyn Error>> {
    let profile = get_profile();
    let mut signed = BTreeSet::new();
    for file in trig_files("invalid", "plain")? {
        let id = file.id.as_str();
        if MADE_VALID_BY_SIGNING.contains(&id) || INVALID_NANOPUBS_ACCEPTED_BY_CHECK.contains(&id) {
            continue;
        }
        let np_rdf = fs::read_to_string(&file.path)?;
        if Nanopub::new(&np_rdf)
            .and_then(|np| np.sign(&profile))
            .is_ok()
        {
            signed.insert(file.id);
        }
    }
    assert!(
        signed.is_empty(),
        "Invalid plain nanopubs signed without error: {signed:#?}"
    );
    Ok(())
}

#[tokio::test]
async fn testsuite_publish_transform_simple1() -> Result<(), Box<dyn Error>> {
    let np = publish_transform_input("simple1.in.trig").await?;
    assert!(np.info.published.is_some());
    Ok(())
}

#[tokio::test]
async fn testsuite_publish_transform_aida1() -> Result<(), Box<dyn Error>> {
    let np = publish_transform_input("aida1.in.trig").await?;
    assert!(np.info.published.is_some());
    Ok(())
}
