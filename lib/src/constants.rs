/// List of available Nanopub servers
/// Checkout the live list at https://monitor.nanodash.net/
pub const LIST_SERVERS: [&str; 3] = [
    "https://registry.nanodash.net/",
    "https://registry.knowledgepixels.com/",
    "https://registry.petapico.org/",
];

/// Nanopub test server URL
pub const TEST_SERVER: &str = "https://test.registry.knowledgepixels.com/";
// pub const TEST_SERVER_GRLC: &str = "https://grlc.test.nps.knowledgepixels.com/api/local/local/";

pub const NP_PREF_NS: &str = "https://w3id.org/np/";
pub const NP_TEMP_URI: &str = "http://purl.org/nanopub/temp/";

/// The local name of a nanopublication's head graph, below its own URI.
pub const HEAD_SUFFIX: &str = "Head";

/// The local name of a nanopublication's assertion graph, below its own URI.
pub const ASSERTION_SUFFIX: &str = "assertion";

/// The local name of a nanopublication's provenance graph, below its own URI.
pub const PROVENANCE_SUFFIX: &str = "provenance";

/// The local name of a nanopublication's publication info graph, below its own URI.
pub const PUBINFO_SUFFIX: &str = "pubinfo";
// pub const NP_TEMP_URI: &str = "http://purl.org/nanopub/temp/mynanopub#";

pub const DEFAULT_NP_PROFILE: &str = "~/.nanopub/profile.yml";

pub const BOLD: &str = "\x1b[1;96m";
pub const END: &str = "\x1b[0m";
