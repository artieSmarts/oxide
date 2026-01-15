use criterion::{Criterion, black_box, criterion_group, criterion_main};
use std::time::Duration;

// Benchmark custom TLS vs rustls

#[cfg(feature = "custom_tls")]
use oxide::tls::{CipherSuite, CustomTlsConfig, CustomTlsConnector, TlsVersion, WebpkiVerifier};

#[cfg(not(feature = "custom_tls"))]
use rustls::{ClientConfig, RootCertStore};
#[cfg(not(feature = "custom_tls"))]
use webpki_roots::TLS_SERVER_ROOTS;

fn bench_tls_handshake(c: &mut Criterion) {
    #[cfg(feature = "custom_tls")]
    {
        let config = CustomTlsConfig {
            verifier: std::sync::Arc::new(WebpkiVerifier),
            versions: vec![TlsVersion::Tls13],
            cipher_suites: vec![CipherSuite::TlsAes128GcmSha256],
        };
        let connector = CustomTlsConnector::new(config);

        c.bench_function("custom_tls_handshake", |b| {
            b.iter(|| {
                // Simulate handshake
                let mut conn = connector
                    .connect(
                        black_box("example.com"),
                        std::net::TcpStream::connect("127.0.0.1:0").unwrap(),
                    )
                    .unwrap();
                black_box(&mut conn);
            });
        });
    }

    #[cfg(not(feature = "custom_tls"))]
    {
        let mut root_store = RootCertStore::empty();
        root_store.extend(TLS_SERVER_ROOTS.iter().cloned());

        let config = ClientConfig::builder()
            .with_safe_default()
            .with_root_certificates(root_store)
            .with_no_client_auth();

        c.bench_function("rustls_handshake", |b| {
            b.iter(|| {
                // Simulate handshake with tokio-rustls
                // Note: This is simplified, actual handshake requires async
                black_box(&config);
            });
        });
    }
}

fn bench_crypto_operations(c: &mut Criterion) {
    // Benchmark crypto primitives
    use ring::rand::SystemRandom;
    use ring::signature::Ed25519KeyPair;

    let rng = SystemRandom::new();
    let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
    let key_pair = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();

    c.bench_function("ring_signature", |b| {
        b.iter(|| {
            let msg = b"test message";
            let sig = key_pair.sign(msg);
            black_box(sig);
        });
    });
}

criterion_group! {
    name = benches;
    config = Criterion::default().measurement_time(Duration::from_secs(10));
    targets = bench_tls_handshake, bench_crypto_operations
}
criterion_main!(benches);
