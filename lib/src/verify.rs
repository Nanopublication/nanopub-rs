use crate::error::NpError;
use dsa::signature::Verifier;
use rsa::pkcs8::DecodePublicKey;
use rsa::{sha2::Digest, sha2::Sha256, Pkcs1v15Sign, PublicKey};

/// A signature algorithm that nanopub signatures can be verified with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignatureAlgorithm {
    /// RSA with PKCS#1 v1.5 padding over a SHA-256 hash.
    Rsa,
    /// DSA as specified in FIPS 186-3 over a SHA-256 hash, with a DER-encoded signature.
    Dsa,
}

impl SignatureAlgorithm {
    /// Get the signature algorithm declared by a nanopub with `npx:hasAlgorithm`.
    ///
    /// The name is case-insensitive. Nanopubs that do not declare an algorithm are verified with RSA.
    ///
    /// # Arguments
    ///
    /// * `name` - The declared algorithm name, empty if none is declared.
    ///
    /// # Returns
    ///
    /// The matching signature algorithm.
    ///
    /// # Errors
    ///
    /// Returns an error if the algorithm is neither RSA nor DSA.
    pub fn from_declared(name: &str) -> Result<Self, NpError> {
        match name.to_ascii_uppercase().as_str() {
            "" | "RSA" => Ok(Self::Rsa),
            "DSA" => Ok(Self::Dsa),
            _ => Err(NpError(format!(
                "Invalid Nanopub: the signature algorithm {name} is not supported, only RSA and DSA are."
            ))),
        }
    }

    /// Verify a signature of a message with a public key.
    ///
    /// # Arguments
    ///
    /// * `public_key` - The DER-encoded X.509 public key.
    /// * `message` - The signed message, the normalized nanopub content.
    /// * `signature` - The raw signature bytes.
    ///
    /// # Errors
    ///
    /// Returns an error if the public key or the signature cannot be decoded, or if the signature does not match.
    pub fn verify(
        self,
        public_key: &[u8],
        message: &[u8],
        signature: &[u8],
    ) -> Result<(), NpError> {
        match self {
            Self::Rsa => verify_rsa(public_key, message, signature),
            Self::Dsa => verify_dsa(public_key, message, signature),
        }
    }
}

/// Verify an RSA PKCS#1 v1.5 signature over the SHA-256 hash of a message.
///
/// # Arguments
///
/// * `public_key` - The DER-encoded X.509 RSA public key.
/// * `message` - The signed message.
/// * `signature` - The raw signature bytes.
///
/// # Errors
///
/// Returns an error if the public key cannot be decoded or if the signature does not match.
fn verify_rsa(public_key: &[u8], message: &[u8], signature: &[u8]) -> Result<(), NpError> {
    PublicKey::from_public_key_der(public_key)?.verify(
        Pkcs1v15Sign::new::<Sha256>(),
        &Sha256::digest(message),
        signature,
    )?;
    Ok(())
}

/// Verify a DER-encoded DSA signature over the SHA-256 hash of a message.
///
/// When the hash is longer than the DSA subgroup order, only its leftmost bits are used, as FIPS 186-3 specifies.
///
/// # Arguments
///
/// * `public_key` - The DER-encoded X.509 DSA public key.
/// * `message` - The signed message.
/// * `signature` - The DER-encoded signature.
///
/// # Errors
///
/// Returns an error if the public key or the signature cannot be decoded, or if the signature does not match.
fn verify_dsa(public_key: &[u8], message: &[u8], signature: &[u8]) -> Result<(), NpError> {
    let verifying_key =
        <dsa::VerifyingKey as dsa::pkcs8::DecodePublicKey>::from_public_key_der(public_key)
            .map_err(|e| NpError(format!("Invalid DSA public key error: {e}")))?;
    let signature = dsa::Signature::try_from(signature).map_err(|_| {
        NpError("Invalid DSA signature: it is not a DER-encoded DSA signature.".to_string())
    })?;
    verifying_key.verify(message, &signature).map_err(|_| {
        NpError(
            "DSA verification error: the signature does not match the nanopub content.".to_string(),
        )
    })
}
