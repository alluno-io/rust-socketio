use rust_socketio::ClientBuilder;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::CertificateDer;
use std::sync::Arc;

fn main() {
    // In case a trusted CA is needed that isn't in the trust chain.
    let cert_path = "ca.crt";
    let cert = CertificateDer::from_pem_file(cert_path).expect("Failed to read cert");
    let mut roots = rustls::RootCertStore::empty();
    roots.add(cert).expect("Failed to add cert");

    let tls_config = rustls::ClientConfig::builder()
        .with_root_certificates(roots)
        .with_no_client_auth();

    let socket = ClientBuilder::new("https://localhost:4200")
        .tls_config(Arc::new(tls_config))
        // Not strictly required for HTTPS
        .opening_header("HOST", "localhost")
        .on("error", |err, _| eprintln!("Error: {:#?}", err))
        .connect()
        .expect("Connection failed");

    // use the socket

    socket.disconnect().expect("Disconnect failed")
}
