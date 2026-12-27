// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/net.md, section "src/net/link.rs"
// ============================================================================
//! Opening QUIC connections. The host listens with a throwaway certificate and
//! the guest does not check it, which suits a private Wi-Fi only.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Duration;

use mid_net_transport_quinn::QuinnTransport;
use tokio::runtime::{Builder, Handle, Runtime};
use tokio::task::JoinHandle;
use web_transport_quinn::proto::{ConnectRequest, ConnectResponse};
use web_transport_quinn::{quinn, Client, ServerBuilder};

/// The background threads QUIC runs on.
pub struct Link {
    runtime: Runtime,
}

/// A listening host. Dropping it stops listening.
pub struct Listener {
    pub incoming: Receiver<QuinnTransport>,
    task: JoinHandle<()>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Link {
    pub fn new() -> Result<Link, String> {
        let runtime = Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|error| format!("could not start networking: {error}"))?;
        Ok(Link { runtime })
    }

    pub fn handle(&self) -> Handle {
        self.runtime.handle().clone()
    }

    pub fn listen(&self, port: u16) -> Result<Listener, String> {
        let fail = |error: String| format!("could not host: {error}");
        let certified = rcgen::generate_simple_self_signed(vec!["localhost".to_owned()])
            .map_err(|error| fail(error.to_string()))?;
        let chain = vec![certified.cert.der().clone()];
        let key = rustls_pki_types::PrivateKeyDer::Pkcs8(
            rustls_pki_types::PrivatePkcs8KeyDer::from(certified.signing_key.serialize_der()),
        );
        let address = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), port);

        // quinn binds its socket to whichever runtime is current.
        let _guard = self.runtime.enter();
        let mut server = ServerBuilder::new()
            .with_addr(address)
            .with_certificate(chain, key)
            .map_err(|error| fail(error.to_string()))?;
        let handle = self.runtime.handle().clone();
        let (sender, incoming) = channel();
        let task = self.runtime.spawn(async move {
            while let Some(request) = server.accept().await {
                if let Ok(session) = request.respond(ConnectResponse::OK).await {
                    if sender.send(QuinnTransport::new(session, &handle)).is_err() {
                        break;
                    }
                }
            }
        });
        Ok(Listener { incoming, task })
    }

    /// Starts connecting. The result arrives on the returned channel.
    pub fn connect(
        &self,
        host: IpAddr,
        port: u16,
    ) -> Result<Receiver<Result<QuinnTransport, String>>, String> {
        let url: url::Url = format!("https://{}", SocketAddr::new(host, port))
            .parse()
            .map_err(|_| "that address is not valid".to_owned())?;
        let _guard = self.runtime.enter();
        let client = build_client(host.is_ipv6())?;
        let handle = self.runtime.handle().clone();
        let (sender, outcome) = channel();
        self.runtime.spawn(async move {
            let attempt = client.connect(ConnectRequest::new(url));
            let result = match attempt.await {
                Ok(session) => Ok(QuinnTransport::new(session, &handle)),
                Err(error) => Err(format!("could not connect: {error}")),
            };
            // Nobody listens any more if the player backed out.
            let _ = sender.send(result);
        });
        Ok(outcome)
    }
}

fn build_client(ipv6: bool) -> Result<Client, String> {
    let fail = |error: String| format!("could not start networking: {error}");
    let provider = web_transport_quinn::crypto::default_provider();
    let mut crypto = quinn::rustls::ClientConfig::builder_with_provider(provider.clone())
        .with_protocol_versions(&[&quinn::rustls::version::TLS13])
        .map_err(|error| fail(error.to_string()))?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(AcceptAnyCertificate(provider)))
        .with_no_client_auth();
    crypto.alpn_protocols = vec![web_transport_quinn::ALPN.as_bytes().to_vec()];
    let crypto = quinn::crypto::rustls::QuicClientConfig::try_from(crypto)
        .map_err(|error| fail(error.to_string()))?;
    let mut config = quinn::ClientConfig::new(Arc::new(crypto));
    let mut transport = quinn::TransportConfig::default();
    // A player can think for a long time: keep the quiet connection open.
    transport.keep_alive_interval(Some(Duration::from_secs(4)));
    config.transport_config(Arc::new(transport));
    let bind: SocketAddr = if ipv6 {
        "[::]:0".parse().map_err(|_| fail("bind".to_owned()))?
    } else {
        "0.0.0.0:0".parse().map_err(|_| fail("bind".to_owned()))?
    };
    let endpoint = quinn::Endpoint::client(bind).map_err(|error| fail(error.to_string()))?;
    Ok(Client::new(endpoint, config))
}

#[derive(Debug)]
struct AcceptAnyCertificate(Arc<quinn::rustls::crypto::CryptoProvider>);

impl quinn::rustls::client::danger::ServerCertVerifier for AcceptAnyCertificate {
    fn verify_server_cert(
        &self,
        _end_entity: &quinn::rustls::pki_types::CertificateDer<'_>,
        _intermediates: &[quinn::rustls::pki_types::CertificateDer<'_>],
        _server_name: &quinn::rustls::pki_types::ServerName<'_>,
        _ocsp: &[u8],
        _now: quinn::rustls::pki_types::UnixTime,
    ) -> Result<quinn::rustls::client::danger::ServerCertVerified, quinn::rustls::Error> {
        Ok(quinn::rustls::client::danger::ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &quinn::rustls::pki_types::CertificateDer<'_>,
        dss: &quinn::rustls::DigitallySignedStruct,
    ) -> Result<quinn::rustls::client::danger::HandshakeSignatureValid, quinn::rustls::Error> {
        let algorithms = &self.0.signature_verification_algorithms;
        quinn::rustls::crypto::verify_tls12_signature(message, cert, dss, algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &quinn::rustls::pki_types::CertificateDer<'_>,
        dss: &quinn::rustls::DigitallySignedStruct,
    ) -> Result<quinn::rustls::client::danger::HandshakeSignatureValid, quinn::rustls::Error> {
        let algorithms = &self.0.signature_verification_algorithms;
        quinn::rustls::crypto::verify_tls13_signature(message, cert, dss, algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<quinn::rustls::SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}
