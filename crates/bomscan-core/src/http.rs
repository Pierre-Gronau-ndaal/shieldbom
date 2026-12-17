//! HTTP clients for every outbound request bomscan makes.
//!
//! All clients use rustls with the *ring* crypto provider and trust only the
//! Mozilla root certificates bundled into the binary (`webpki-root-certs`).
//! The operating system's trust store is never consulted, so a static binary
//! behaves the same on every host, including ones without a CA bundle.

use std::sync::Once;

use anyhow::{Context, Result};

/// Install *ring* as the process-wide rustls crypto provider, once.
///
/// If another provider was installed first, that one stays; bomscan itself
/// installs none.
///
/// rustls 0.23.48 deprecated `ring::default_provider` because *ring* offers no
/// post-quantum key exchange (X25519MLKEM768 needs aws-lc-rs). bomscan keeps
/// *ring*, as reqwest 0.12's `rustls-tls` did, to avoid the aws-lc C build in
/// the static musl release; key exchange stays X25519/ECDHE as before.
#[allow(deprecated)]
fn install_ring_provider() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        // Err means a provider is already installed; keep it.
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
}

/// The bundled Mozilla root certificates, as reqwest certificates.
fn bundled_roots() -> Result<Vec<reqwest::Certificate>> {
    webpki_root_certs::TLS_SERVER_ROOT_CERTS
        .iter()
        .map(|der| reqwest::Certificate::from_der(der).context("bundled root certificate"))
        .collect()
}

/// A `reqwest::ClientBuilder` with bomscan's TLS policy applied: *ring*
/// provider, bundled Mozilla roots only. Add timeouts, headers and the user
/// agent, then call `build()`.
pub fn client_builder() -> Result<reqwest::ClientBuilder> {
    install_ring_provider();
    Ok(reqwest::Client::builder().tls_certs_only(bundled_roots()?))
}

/// The blocking sibling of [`client_builder`], with the same TLS policy. The
/// `bomscan` self-updater hands the built client to `self_update`, so the
/// update download uses this policy and no TLS stack of its own.
///
/// A blocking client must not be built or used on a tokio worker thread.
pub fn blocking_client_builder() -> Result<reqwest::blocking::ClientBuilder> {
    install_ring_provider();
    Ok(reqwest::blocking::Client::builder().tls_certs_only(bundled_roots()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bundled_root_is_used() {
        let roots = bundled_roots().unwrap();
        assert_eq!(roots.len(), webpki_root_certs::TLS_SERVER_ROOT_CERTS.len());
        assert!(roots.len() > 100, "only {} roots", roots.len());
    }

    #[test]
    fn client_builds_without_the_platform_store() {
        client_builder().unwrap().build().unwrap();
    }

    #[test]
    fn blocking_client_builds_with_the_same_policy() {
        blocking_client_builder().unwrap().build().unwrap();
        assert!(rustls::crypto::CryptoProvider::get_default().is_some());
    }

    #[test]
    fn ring_is_the_process_crypto_provider() {
        let _builder = client_builder().unwrap();
        let installed = rustls::crypto::CryptoProvider::get_default().expect("a provider");
        #[allow(deprecated)]
        let ring = rustls::crypto::ring::default_provider();
        let names = |p: &rustls::crypto::CryptoProvider| {
            p.cipher_suites
                .iter()
                .map(|s| format!("{:?}", s.suite()))
                .collect::<Vec<_>>()
        };
        assert_eq!(names(installed), names(&ring));
        assert_eq!(
            format!("{:?}", installed.kx_groups),
            format!("{:?}", ring.kx_groups)
        );
    }
}
