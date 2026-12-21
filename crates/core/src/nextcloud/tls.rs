use std::sync::{Arc, Mutex};

use rustls::{
    ClientConfig, DigitallySignedStruct, Error as TlsError, SignatureScheme,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, aws_lc_rs},
    pki_types::{CertificateDer, ServerName, UnixTime},
};
use rustls_platform_verifier::Verifier;
use sha2::{Digest, Sha256};

use crate::{Error, Result};

/// The fingerprint of the last certificate that was refused, so the user can be asked about it.
pub type RefusedCertificate = Arc<Mutex<Option<String>>>;

/// Applies the system's normal checks. The only exception is the one certificate the user approved.
#[derive(Debug)]
struct ApprovedCertificateVerifier {
    system: Arc<dyn ServerCertVerifier>,
    approved: Option<String>,
    refused: RefusedCertificate,
}

pub fn client_config(
    approved: Option<String>,
    refused: RefusedCertificate,
) -> Result<ClientConfig> {
    let provider = Arc::new(aws_lc_rs::default_provider());
    let system = Verifier::new(provider.clone()).map_err(tls_error)?;
    let verifier = ApprovedCertificateVerifier { system: Arc::new(system), approved, refused };
    config_with_verifier(provider, verifier).map_err(tls_error)
}

fn config_with_verifier(
    provider: Arc<CryptoProvider>,
    verifier: ApprovedCertificateVerifier,
) -> std::result::Result<ClientConfig, TlsError> {
    Ok(ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth())
}

fn tls_error(cause: TlsError) -> Error {
    Error::Internal(cause.into())
}

fn fingerprint(certificate: &CertificateDer<'_>) -> String {
    let pairs: Vec<String> =
        Sha256::digest(certificate).iter().map(|byte| format!("{byte:02X}")).collect();
    pairs.join(":")
}

impl ServerCertVerifier for ApprovedCertificateVerifier {
    fn verify_server_cert(
        &self,
        certificate: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> std::result::Result<ServerCertVerified, TlsError> {
        let refusal = match self.system.verify_server_cert(
            certificate,
            intermediates,
            server_name,
            ocsp_response,
            now,
        ) {
            Ok(verified) => return Ok(verified),
            Err(refusal) => refusal,
        };
        let fingerprint = fingerprint(certificate);
        if self.approved.as_ref() == Some(&fingerprint) {
            return Ok(ServerCertVerified::assertion());
        }
        *self.refused.lock().expect("certificate lock poisoned") = Some(fingerprint);
        Err(refusal)
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, TlsError> {
        self.system.verify_tls12_signature(message, certificate, signature)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, TlsError> {
        self.system.verify_tls13_signature(message, certificate, signature)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.system.supported_verify_schemes()
    }
}
