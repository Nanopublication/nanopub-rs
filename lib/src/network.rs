use crate::error::NpError;

/// User agent sent with every HTTP request, since some nanopub servers reject requests without one.
const USER_AGENT: &str = concat!(env!("CARGO_PKG_NAME"), "-rs/", env!("CARGO_PKG_VERSION"));

/// Build the HTTP client used to communicate with nanopub servers.
///
/// # Errors
///
/// Returns an error if the underlying HTTP client cannot be initialized.
fn http_client() -> Result<reqwest::Client, NpError> {
    Ok(reqwest::Client::builder().user_agent(USER_AGENT).build()?)
}

/// Publish nanopub RDF string to a given nanopub server URL
pub async fn publish_np(server: &str, np: &str) -> Result<bool, NpError> {
    let client = http_client()?;
    let res = client
        .post(server)
        .body(np.to_string())
        .header(reqwest::header::CONTENT_TYPE, "application/trig")
        // .header(reqwest::header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .send()
        .await?;
    // Get the error message from the response body
    let status = res.status();
    // println!("Response: {:?} {}", status, error_msg);
    match status {
        reqwest::StatusCode::CREATED => Ok(true),
        reqwest::StatusCode::OK => Ok(true),
        _ => {
            let error_msg = res.text().await?;
            if error_msg.is_empty() {
                Err(NpError(format!("{status}")))
            } else {
                Err(NpError(format!("{status}: {error_msg}")))
            }
        }
    }
}

/// Fetch nanopub from its URI
///
/// # Errors
///
/// Returns an error if the request fails or the server responds with a non-success status.
pub async fn fetch_np(uri: &str) -> Result<String, NpError> {
    let client = http_client()?;
    let res = client
        .get(uri)
        .header(reqwest::header::ACCEPT, "application/trig")
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    Ok(res)
}
