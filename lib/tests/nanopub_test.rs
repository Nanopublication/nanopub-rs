mod common;

use common::testsuite_root;
use nanopub::{
    constants::TEST_SERVER,
    extract::extract_np_info,
    get_np_server,
    nanopub::create_base_dataset,
    network::publish_np,
    profile::gen_keys,
    sign::{normalize_dataset, replace_ns_in_quads},
    utils::parse_rdf,
    Nanopub, ProfileBuilder,
};
use oxrdf::{Dataset, GraphNameRef, NamedNodeRef, NamedOrBlankNodeRef, QuadRef, TermRef};
use std::{error::Error, fs};

fn get_test_key() -> String {
    fs::read_to_string("./tests/resources/id_rsa").unwrap()
}

#[tokio::test]
async fn publish_nanopub_simple_rsa() -> Result<(), Box<dyn Error>> {
    let np_rdf = fs::read_to_string("./tests/resources/simple1-rsa.trig")?;
    let profile = ProfileBuilder::new(get_test_key()).build()?;
    let np = Nanopub::new(&np_rdf)?.publish(Some(&profile), None).await?;

    // NOTE: in case the test server suddenly starts to throw error, you can easily validate that the generated nanopubs
    // are valid, and that the problem is on the test server that is not working.
    // let np = Nanopub::new(&np_rdf)?.publish(Some(&profile), Some(get_np_server(true))).await?;
    // println!("{}", np.rdf()?);

    assert!(np.info.published.is_some());
    // Values compiled with the nanopub java lib using the exact same RDF cannot be used anymore
    // Because it was compiled using # after trusty, now we moved to /
    // assert_eq!(
    //     np.info.trusty_hash,
    //     "RAoNJUYtqPuzxfCgi0ZJughw221g1qIhRDGE5EbRTNJ4o"
    // );
    // assert_eq!(np.info.signature, "aG7rda/gmsu8hx1fTds9oqvogs4gv8xxkc/SJCtqJjUfgbtH6P3QMafIBdRApFI1WT7qrkYqg3Qs9ugTkOjwq2EJ+IoTJq1lgeo+66th3y2LnSdsI/Lsoa/mE6TIVbjpXvwYAqPGUI4BISISJhAslFFlP54obeBarh2nsiELdf4=");
    Ok(())
}

#[tokio::test]
async fn publish_proteinatlas() -> Result<(), Box<dyn Error>> {
    let np_rdf = fs::read_to_string(testsuite_root().join("valid/plain/proteinatlas-16-1.trig"))?;
    // let np_rdf = fs::read_to_string("./tests/resources/nanopub_test_blank.trig")?;
    let profile = ProfileBuilder::new(get_test_key()).build()?;

    let np = Nanopub::new(&np_rdf)?.sign(&profile)?;
    println!("{}", np.rdf()?);
    println!("{}", np.check()?);

    let np = Nanopub::new(&np_rdf)?
        .publish(Some(&profile), Some(""))
        // .publish(Some(&profile), Some(get_np_server(false))) // in case we need to test directly on prod servers
        .await?;
    println!("{}", np.info.trusty_hash);
    assert!(np.info.published.is_some());
    Ok(())
}

#[tokio::test]
async fn publish_already_signed_no_profile() -> Result<(), Box<dyn Error>> {
    let np_rdf = fs::read_to_string("./tests/resources/signed.simple1-rsa.trig")?;
    let np = Nanopub::new(&np_rdf)?.publish(None, None).await?;
    assert!(np.info.published.is_some());
    Ok(())
}

#[tokio::test]
async fn publish_already_signed_with_profile() -> Result<(), Box<dyn Error>> {
    let np_rdf = fs::read_to_string("./tests/resources/signed.simple1-rsa.trig")?;
    let profile = ProfileBuilder::new(get_test_key()).build()?;
    let np = Nanopub::new(&np_rdf)?.publish(Some(&profile), None).await?;
    // println!("{}", np.info);
    // println!("{}", np.rdf()?);
    assert!(np.info.published.is_some());
    Ok(())
}

#[tokio::test]
async fn publish_unsigned_no_profile_error() -> Result<(), Box<dyn Error>> {
    let np_rdf = fs::read_to_string("./tests/resources/simple1-rsa.trig")?;
    let np = Nanopub::new(&np_rdf)?.publish(None, None).await;
    assert!(np.is_err());
    Ok(())
}

#[test]
fn sign_nanopub_blank() -> Result<(), Box<dyn Error>> {
    let np_rdf = fs::read_to_string("./tests/resources/nanopub_test_blank.trig")?;

    let profile = ProfileBuilder::new(get_test_key())
        .with_orcid("https://orcid.org/0000-0000-0000-0000".to_string())
        .with_name("Test User".to_string())
        .with_intro_nanopub(
            "https://w3id.org/np/RAqz9iOB9hMkNmH9m6e2FvbZRrLgb9aMBfKSklMVh9LrM".to_string(),
        )
        .build()?;
    println!("{profile}"); // to cover fmt in code cov
    let _pubkey = profile.get_public_key(); // cov
    let np = Nanopub::new(&np_rdf)?.sign(&profile)?;
    assert!(np.info.published.is_none());
    Ok(())
}

#[test]
fn load_profile_yml() -> Result<(), Box<dyn Error>> {
    let np_rdf = fs::read_to_string("./tests/resources/nanopub_test_blank.trig")?;

    let profile = ProfileBuilder::from_file("tests/resources/profile.yml").unwrap();
    let np = Nanopub::new(&np_rdf)?.sign(&profile)?;
    assert!(!np.info.signature.is_empty());

    let profile = ProfileBuilder::from_file("tests/resources/profile_no_orcid.yml").unwrap();
    let np = Nanopub::new(&np_rdf)?.sign(&profile)?;
    assert!(!np.info.signature.is_empty());
    Ok(())
}

#[test]
fn check_valid_unsigned() -> Result<(), Box<dyn Error>> {
    let np_rdf = fs::read_to_string("./tests/resources/simple1-rsa.trig")?;
    let np = Nanopub::new(&np_rdf)?.check();
    assert!(np.is_ok());
    Ok(())
}

#[test]
fn wrong_rdf_file() -> Result<(), Box<dyn Error>> {
    let np_rdf = fs::read_to_string("./inexistent");
    assert!(np_rdf.is_err());
    let np_rdf = fs::read_to_string("./tests/resources/wrong-rdf.trig")?;
    let np = Nanopub::new(&np_rdf);
    assert!(np.is_err());
    let np = Nanopub::new("{wrong");
    assert!(np.is_err());
    Ok(())
}

#[tokio::test]
async fn publish_fail() -> Result<(), Box<dyn Error>> {
    let np_rdf = fs::read_to_string("./tests/resources/simple1-rsa.trig")?;
    let profile = ProfileBuilder::new(get_test_key()).build()?;
    let np = Nanopub::new(&np_rdf)?
        .publish(Some(&profile), Some("failing"))
        .await;
    assert!(np.is_err());
    Ok(())
}

#[test]
fn profile_fail() -> Result<(), Box<dyn Error>> {
    let profile = ProfileBuilder::new("failing".to_string()).build();
    assert!(profile.is_err());
    Ok(())
}

#[test]
fn check_nanopub_test_blank() -> Result<(), Box<dyn Error>> {
    let np_rdf = fs::read_to_string("./tests/resources/signed.nanopub_test_blank.trig")?;
    Nanopub::new(&np_rdf)?.check()?;
    Ok(())
}

#[test]
fn test_get_np_server() -> Result<(), Box<dyn Error>> {
    let _np_server = get_np_server(true);
    let np_server = get_np_server(false);
    assert_eq!(np_server, "https://registry.nanodash.net/");
    Ok(())
}

#[tokio::test]
async fn publish_jsonld() -> Result<(), Box<dyn Error>> {
    let np_rdf = fs::read_to_string("./tests/resources/nanopub.jsonld")?;
    let profile = ProfileBuilder::new(get_test_key()).build()?;
    let np = Nanopub::new(&np_rdf)?.publish(Some(&profile), None).await?;
    assert!(np.info.published.is_some());
    Ok(())
}

#[tokio::test]
async fn publish_np_intro() -> Result<(), Box<dyn Error>> {
    let profile = ProfileBuilder::new(get_test_key())
        .with_orcid("https://orcid.org/0000-0000-0000-0000".to_string())
        .with_name("Test User".to_string())
        .build()?;
    let np = Nanopub::new_intro(&profile)?
        .publish(Some(&profile), None)
        .await?;
    // println!("{}", np);
    assert!(np.info.published.is_some());
    // Test error when Profile not complete
    let profile = ProfileBuilder::new(get_test_key())
        .with_orcid("https://orcid.org/0000-0000-0000-0000".to_string())
        .build()?;
    assert!(Nanopub::new_intro(&profile).is_err());
    let profile = ProfileBuilder::new(get_test_key())
        .with_name("Test User".to_string())
        .build()?;
    assert!(Nanopub::new_intro(&profile).is_err());
    Ok(())
}

#[test]
fn test_np_info() -> Result<(), Box<dyn Error>> {
    let rdf_str = fs::read_to_string("./tests/resources/nanopub.jsonld")?;
    let (dataset, prefixes) = parse_rdf(&rdf_str)?;
    let np_info = extract_np_info(&dataset, prefixes)?;
    assert!(np_info.uri == "http://purl.org/nanopub/temp/mynanopub");
    assert!(np_info.orcid == "http://orcid.org/0000-0002-1267-0234");
    println!("{np_info}"); // Required for coverage of display
    Ok(())
}

#[test]
fn default_profile_file() -> Result<(), Box<dyn Error>> {
    let _profile = ProfileBuilder::from_file("");
    Ok(())
}

#[test]
fn test_normalize() -> Result<(), Box<dyn Error>> {
    let dataset = Dataset::new();
    let _norm = normalize_dataset(&dataset, "", "", "#");
    Ok(())
}

#[test]
fn replace_ns_in_quads_rewrites_temp_predicates() -> Result<(), Box<dyn Error>> {
    let rdf = r#"
@prefix this: <http://purl.org/nanopub/temp/np/> .

this:graph {
    this:subject this:canUseInterface this:object .
    this:subject2 <http://purl.org/nanopub/temp/np> this:object2 .
}
"#;
    let (dataset, _) = parse_rdf(rdf)?;
    let new_uri = "https://w3id.org/np/RAExample";
    let new_ns = "https://w3id.org/np/RAExample/";
    let rewritten = replace_ns_in_quads(
        &dataset,
        "http://purl.org/nanopub/temp/np/",
        "http://purl.org/nanopub/temp/np",
        new_ns,
        new_uri,
    )?;

    assert_eq!(rewritten.len(), 2);
    assert!(rewritten.iter().any(|quad| {
        quad.subject
            == NamedOrBlankNodeRef::NamedNode(NamedNodeRef::new_unchecked(&format!(
                "{new_ns}subject"
            )))
            && quad.predicate.as_str() == format!("{new_ns}canUseInterface")
            && quad.object
                == TermRef::NamedNode(NamedNodeRef::new_unchecked(&format!("{new_ns}object")))
            && quad.graph_name
                == GraphNameRef::NamedNode(NamedNodeRef::new_unchecked(&format!("{new_ns}graph")))
    }));
    assert!(rewritten.iter().any(|quad| {
        quad.subject
            == NamedOrBlankNodeRef::NamedNode(NamedNodeRef::new_unchecked(&format!(
                "{new_ns}subject2"
            )))
            && quad.predicate.as_str() == new_uri
            && quad.object
                == TermRef::NamedNode(NamedNodeRef::new_unchecked(&format!("{new_ns}object2")))
            && quad.graph_name
                == GraphNameRef::NamedNode(NamedNodeRef::new_unchecked(&format!("{new_ns}graph")))
    }));
    Ok(())
}

#[test]
fn sign_nanopub_rewrites_temp_predicates() -> Result<(), Box<dyn Error>> {
    let np_rdf = r#"
@prefix : <http://purl.org/nanopub/temp/mynanopub#> .
@prefix xsd: <http://www.w3.org/2001/XMLSchema#> .
@prefix dc: <http://purl.org/dc/terms/> .
@prefix pav: <http://purl.org/pav/> .
@prefix prov: <http://www.w3.org/ns/prov#> .
@prefix np: <http://www.nanopub.org/nschema#> .
@prefix npx: <http://purl.org/nanopub/x/> .

:Head {
    : np:hasAssertion :assertion ;
        np:hasProvenance :provenance ;
        np:hasPublicationInfo :pubinfo ;
        a np:Nanopublication .
}

:assertion {
    :M2 :canUseInterface :SATA .
}

:provenance {
    :assertion prov:hadPrimarySource <http://dx.doi.org/10.3233/ISU-2010-0613> .
}

:pubinfo {
    : dc:created "2014-07-24T18:05:11+01:00"^^xsd:dateTime ;
        pav:createdBy <http://orcid.org/0000-0000-0000-0000> ;
        a npx:ExampleNanopub .
}
"#;
    let profile = ProfileBuilder::new(get_test_key()).build()?;
    let np = Nanopub::new(np_rdf)?.sign(&profile)?;
    let predicate = format!("{}canUseInterface", np.info.ns.as_str());

    assert!(np
        .dataset
        .iter()
        .any(|quad| quad.predicate.as_str() == predicate));
    assert!(np
        .dataset
        .iter()
        .all(|quad| quad.predicate.as_str()
            != "http://purl.org/nanopub/temp/mynanopub#canUseInterface"));

    let signed_rdf = np.rdf()?;
    assert!(!signed_rdf.contains("http://purl.org/nanopub/temp/mynanopub#canUseInterface"));
    assert!(signed_rdf.contains("canUseInterface"));
    Nanopub::new(&signed_rdf)?.check()?;
    Ok(())
}

#[tokio::test]
async fn fetch_nanopub() -> Result<(), Box<dyn Error>> {
    let np_url = "https://w3id.org/np/RAltRkGOtHoj5LcBJZ62AMVOAVc0hnxt45LMaCXgxJ4fw";
    let np = Nanopub::fetch(np_url).await?;
    assert!(np.info.published.is_some());
    println!("{np}");
    Ok(())
}

#[test]
fn test_gen_keys() -> Result<(), Box<dyn Error>> {
    let (privkey, _pubkey) = gen_keys()?;
    println!("{privkey}");
    assert!(privkey.len() > 10);
    Ok(())
}

#[tokio::test]
async fn unit_publish_np_fail() -> Result<(), Box<dyn Error>> {
    let res = publish_np(TEST_SERVER, "wrong").await;
    assert!(res.is_err());
    Ok(())
}

#[tokio::test]
async fn publish_from_scratch() -> Result<(), Box<dyn Error>> {
    let mut np = Nanopub::new(create_base_dataset()?)?;
    println!("DEBUG: SCRATCH {}", np.rdf()?);
    let profile = ProfileBuilder::new(get_test_key()).build()?;
    np.dataset.insert(QuadRef::new(
        NamedNodeRef::new_unchecked("http://example.org/mosquitoes"),
        NamedNodeRef::new_unchecked("http://example.org/transmits"),
        NamedNodeRef::new_unchecked("http://example.org/malaria"),
        GraphNameRef::NamedNode(NamedNodeRef::new_unchecked(np.info.assertion.as_str())),
    ));
    np.dataset.insert(QuadRef::new(
        NamedNodeRef::new_unchecked(np.info.assertion.as_str()),
        NamedNodeRef::new_unchecked("http://www.w3.org/ns/prov#hadPrimarySource"),
        NamedNodeRef::new_unchecked("http://dx.doi.org/10.3233/ISU-2010-0613"),
        GraphNameRef::NamedNode(NamedNodeRef::new_unchecked(np.info.prov.as_str())),
    ));
    let np = np.publish(Some(&profile), None).await?;
    println!("DEBUG: SCRATCH 2 {}", np.rdf()?);
    // assert!(res.is_err());
    Ok(())
}

/// Load the simple test nanopub with one piece of its RDF replaced.
///
/// # Arguments
///
/// * `original` - The RDF snippet to replace, which must occur in the nanopub.
/// * `replacement` - The RDF snippet put in its place.
///
/// # Returns
///
/// The modified nanopub RDF.
///
/// # Errors
///
/// Returns an error if the test nanopub cannot be read.
fn simple_nanopub_replacing(original: &str, replacement: &str) -> Result<String, Box<dyn Error>> {
    let np_rdf = fs::read_to_string("./tests/resources/simple1-rsa.trig")?;
    assert!(np_rdf.contains(original), "Snippet not found: {original}");
    Ok(np_rdf.replace(original, replacement))
}

#[test]
fn check_rejects_nanopub_whose_graphs_share_a_uri() -> Result<(), Box<dyn Error>> {
    let np_rdf = fs::read_to_string(testsuite_root().join("invalid/plain/graphs_uris_equal.trig"))?;
    let error = Nanopub::new(np_rdf.as_str())?.check().unwrap_err();
    assert!(
        error
            .0
            .contains("the head and assertion graphs must have distinct URIs"),
        "Unexpected error: {error}"
    );
    Ok(())
}

#[test]
fn check_rejects_assertion_and_provenance_sharing_a_uri() -> Result<(), Box<dyn Error>> {
    let np_rdf = simple_nanopub_replacing(
        "np:hasProvenance :provenance",
        "np:hasProvenance :assertion",
    )?
    .replace(":provenance {", ":assertion {");
    let error = Nanopub::new(np_rdf.as_str())?.check().unwrap_err();
    assert!(
        error.0.contains("the assertion and provenance graphs must have distinct URIs, but both are <http://purl.org/nanopub/temp/mynanopub#assertion>"),
        "Unexpected error: {error}"
    );
    Ok(())
}

#[test]
fn check_rejects_ill_typed_literal() -> Result<(), Box<dyn Error>> {
    let np_rdf = simple_nanopub_replacing(
        "ex:mosquito ex:transmits ex:malaria .",
        "ex:mosquito ex:hasWingCount \"two\"^^xsd:integer .",
    )?;
    let error = Nanopub::new(np_rdf.as_str())?.check().unwrap_err();
    assert!(
        error
            .0
            .contains("\"two\"^^<http://www.w3.org/2001/XMLSchema#integer>"),
        "Unexpected error: {error}"
    );
    Ok(())
}

#[test]
fn sign_rejects_ill_typed_literal_in_pubinfo() -> Result<(), Box<dyn Error>> {
    let np_rdf = simple_nanopub_replacing(
        "\"2014-07-24T18:05:11+01:00\"^^xsd:dateTime",
        "\"2014-02-30T18:05:11+01:00\"^^xsd:dateTime",
    )?;
    let profile = ProfileBuilder::new(get_test_key()).build()?;
    let error = Nanopub::new(np_rdf.as_str())?.sign(&profile).unwrap_err();
    assert!(error.0.contains("2014-02-30"), "Unexpected error: {error}");
    Ok(())
}

#[test]
fn check_accepts_well_typed_literals() -> Result<(), Box<dyn Error>> {
    let np_rdf = simple_nanopub_replacing(
        "ex:mosquito ex:transmits ex:malaria .",
        "ex:mosquito ex:hasWingCount \"2\"^^xsd:integer ;
            ex:hasEggCount \"123456789012345678901234567890\"^^xsd:integer ;
            ex:isVector \"true\"^^xsd:boolean ;
            ex:hasBodyLength \"3.5e-3\"^^xsd:double ;
            ex:wasFirstDescribedOn \"1758-01-01\"^^xsd:date ;
            ex:hasNickname \"two\"^^ex:customDatatype .",
    )?;
    Nanopub::new(np_rdf.as_str())?.check()?;
    Ok(())
}

#[test]
fn check_accepts_trusty_nanopub_with_ill_typed_literal() -> Result<(), Box<dyn Error>> {
    let np_rdf = fs::read_to_string(testsuite_root().join("valid/trusty/fair-maturity-1.trig"))?;
    assert!(np_rdf.contains("\"2019-02-26\"^^xsd:dateTime"));
    Nanopub::new(np_rdf.as_str())?.check()?;
    Ok(())
}

#[tokio::test]
async fn publish_rejects_signed_nanopub_with_ill_typed_literal() -> Result<(), Box<dyn Error>> {
    let profile = ProfileBuilder::new(get_test_key()).build()?;
    let np_rdf = fs::read_to_string("./tests/resources/simple1-rsa.trig")?;
    let signed_rdf = Nanopub::new(np_rdf.as_str())?.sign(&profile)?.rdf()?;
    let created = "\"2014-07-24T18:05:11+01:00\"^^xsd:dateTime";
    assert!(signed_rdf.contains(created), "Snippet not found: {created}");
    let ill_typed_rdf = signed_rdf.replace(created, "\"2014-07-24\"^^xsd:dateTime");
    let error = Nanopub::new(ill_typed_rdf.as_str())?
        .publish(None, None)
        .await
        .unwrap_err();
    assert!(
        error.0.contains("\"2014-07-24\""),
        "Unexpected error: {error}"
    );
    Ok(())
}

/// Parse and check a nanopub of the test suite, expecting it to be rejected.
///
/// # Arguments
///
/// * `path` - The path of the nanopub in the test suite.
///
/// # Returns
///
/// The error message of the rejection.
///
/// # Errors
///
/// Returns an error if the file cannot be read or if the nanopub is accepted.
fn testsuite_rejection(path: &str) -> Result<String, Box<dyn Error>> {
    let np_rdf = fs::read_to_string(testsuite_root().join(path))?;
    match Nanopub::new(np_rdf.as_str()).and_then(|np| np.check()) {
        Ok(_) => Err(format!("{path} was accepted").into()),
        Err(error) => Ok(error.0),
    }
}

#[test]
fn check_rejects_graphs_outside_nanopub_namespace() -> Result<(), Box<dyn Error>> {
    for path in [
        "invalid/plain/assertion_graph_uri_not_matching.trig",
        "invalid/plain/provenance_graph_uri_not_matching.trig",
        "invalid/plain/pubinfo_graph_uri_not_matching.trig",
        "invalid/trusty/trusty2.trig",
    ] {
        let error = testsuite_rejection(path)?;
        assert!(
            error.contains("does not start with the nanopub"),
            "Unexpected error for {path}: {error}"
        );
    }
    Ok(())
}

#[test]
fn new_rejects_head_graph_shorter_than_nanopub_uri() {
    let np_rdf = r#"@prefix np: <http://www.nanopub.org/nschema#> .
<http://ex.org/H> {
    <http://example.org/a/long/nanopub/uri> a np:Nanopublication ;
        np:hasAssertion <http://example.org/a/long/nanopub/uri/assertion> ;
        np:hasProvenance <http://example.org/a/long/nanopub/uri/provenance> ;
        np:hasPublicationInfo <http://example.org/a/long/nanopub/uri/pubinfo> .
}
"#;
    let error = Nanopub::new(np_rdf).unwrap_err();
    assert!(
        error
            .0
            .contains("the head graph URI http://ex.org/H does not start with the nanopub URI"),
        "Unexpected error: {error}"
    );
}

#[test]
fn check_accepts_dsa_signed_nanopub() -> Result<(), Box<dyn Error>> {
    let np_rdf =
        fs::read_to_string(testsuite_root().join("valid/signed/simple1-signed-dsa.1024.trig"))?;
    let np = Nanopub::new(np_rdf.as_str())?;
    assert_eq!(np.info.algo, "DSA");
    np.check()?;
    Ok(())
}

#[test]
fn check_rejects_dsa_signature_not_matching_content() -> Result<(), Box<dyn Error>> {
    let np_rdf =
        fs::read_to_string(testsuite_root().join("invalid/signed/simple1-invalid-dsa.trig"))?;
    let error = Nanopub::new(np_rdf.as_str())?.check().unwrap_err();
    assert!(
        error.0.contains("DSA verification error"),
        "Unexpected error: {error}"
    );
    Ok(())
}

#[test]
fn check_rejects_unsupported_signature_algorithm() -> Result<(), Box<dyn Error>> {
    let profile = ProfileBuilder::new(get_test_key()).build()?;
    let np_rdf = fs::read_to_string("./tests/resources/simple1-rsa.trig")?;
    let signed_rdf = Nanopub::new(np_rdf.as_str())?.sign(&profile)?.rdf()?;
    let declared_algorithm = "npx:hasAlgorithm \"RSA\"";
    assert!(
        signed_rdf.contains(declared_algorithm),
        "Snippet not found: {declared_algorithm}"
    );
    let error = Nanopub::new(
        signed_rdf
            .replace(declared_algorithm, "npx:hasAlgorithm \"ECDSA\"")
            .as_str(),
    )?
    .check()
    .unwrap_err();
    assert!(
        error
            .0
            .contains("the signature algorithm ECDSA is not supported"),
        "Unexpected error: {error}"
    );
    Ok(())
}
