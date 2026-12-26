//! Connecting to a paired device: pinned TLS, pairing and a two-way sync.

use std::sync::Arc;
use std::time::Duration;

use reqwest::StatusCode;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, verify_tls12_signature, verify_tls13_signature};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{CertificateError, DigitallySignedStruct, SignatureScheme};
use serde::Serialize;
use serde::de::DeserializeOwned;

use std::collections::BTreeSet;
use std::net::Ipv4Addr;

use super::identity::fingerprint;
use super::pairing::PairingCode;
use super::{
    Hello, KnownServer, PairRequest, PairResponse, PinAnswer, PinFinish, PinStart, PullRequest,
    PullResponse, PushRequest, SyncReport, device_name, find_server, notices_for, only_shared,
    only_shared_operations, reconcile, record_server_sync, register_in_shared, save_server,
    share_library, shared_libraries,
};
use crate::cover_exchange::{self, Swap};
use crate::covers::{Covers, MAX_COVER_BYTES};
use crate::db::Database;
use crate::error::{Error, Result};
use crate::libraries;
use crate::ops;
use crate::sync;

/// Accepts exactly one certificate: the one whose fingerprint came in the pairing code.
/// No certificate authority is involved, and no other server can impersonate the peer.
#[derive(Debug)]
struct PinnedCertificate {
    fingerprint: String,
    provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for PinnedCertificate {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> std::result::Result<ServerCertVerified, rustls::Error> {
        if fingerprint(end_entity.as_ref()) == self.fingerprint {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::InvalidCertificate(
                CertificateError::ApplicationVerificationFailure,
            ))
        }
    }

    // The handshake signatures are still checked, so the peer must hold the private key.
    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(
            message,
            cert,
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(
            message,
            cert,
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

/// Accepts any certificate and notes its fingerprint: only to pair by number (D88), where the exchange confirms the
/// fingerprint before anything is sent, and the next connection pins it.
#[derive(Debug)]
struct NotedCertificate {
    seen: Arc<std::sync::Mutex<Option<String>>>,
    provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for NotedCertificate {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> std::result::Result<ServerCertVerified, rustls::Error> {
        if let Ok(mut seen) = self.seen.lock() {
            *seen = Some(fingerprint(end_entity.as_ref()));
        }
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(
            message,
            cert,
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(
            message,
            cert,
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

/// A client for one exchange with an unknown device, and where it notes the certificate it saw.
fn noting_client() -> Result<(reqwest::Client, Arc<std::sync::Mutex<Option<String>>>)> {
    noting_client_with(Duration::from_secs(4), Duration::from_secs(20))
}

fn noting_client_with(
    connect: Duration,
    total: Duration,
) -> Result<(reqwest::Client, Arc<std::sync::Mutex<Option<String>>>)> {
    let provider = super::crypto_provider();
    let seen = Arc::new(std::sync::Mutex::new(None));
    let tls = rustls::ClientConfig::builder_with_provider(provider.clone())
        .with_safe_default_protocol_versions()
        .map_err(|_| Error::Tls("protocol versions"))?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(NotedCertificate {
            seen: seen.clone(),
            provider,
        }))
        .with_no_client_auth();
    let client = reqwest::Client::builder()
        .use_preconfigured_tls(tls)
        .no_proxy()
        .connect_timeout(connect)
        .timeout(total)
        .build()?;
    Ok((client, seen))
}

fn pinned_client(fingerprint: &str) -> Result<reqwest::Client> {
    pinned_client_with(fingerprint, Duration::from_secs(4), Duration::from_secs(60))
}

fn pinned_client_with(
    fingerprint: &str,
    connect: Duration,
    total: Duration,
) -> Result<reqwest::Client> {
    let provider = super::crypto_provider();
    let tls = rustls::ClientConfig::builder_with_provider(provider.clone())
        .with_safe_default_protocol_versions()
        .map_err(|_| Error::Tls("protocol versions"))?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(PinnedCertificate {
            fingerprint: fingerprint.to_owned(),
            provider,
        }))
        .with_no_client_auth();
    Ok(reqwest::Client::builder()
        .use_preconfigured_tls(tls)
        .no_proxy()
        .connect_timeout(connect)
        .timeout(total)
        .build()?)
}

/// Sends `body` to each address until one answers; returns the answer and the address.
async fn post<B: Serialize, R: DeserializeOwned>(
    client: &reqwest::Client,
    addresses: &[String],
    path: &str,
    auth: Option<(&str, &str)>,
    body: &B,
) -> Result<(R, String)> {
    let mut last_error = Error::Lan("unreachable");
    for address in addresses {
        let mut request = client.post(format!("https://{address}{path}")).json(body);
        if let Some((device_id, secret)) = auth {
            request = request.header("x-device-id", device_id).bearer_auth(secret);
        }
        match request.send().await {
            Ok(response) => {
                return match response.status() {
                    status if status.is_success() => Ok((response.json().await?, address.clone())),
                    StatusCode::UNAUTHORIZED => Err(Error::Lan("rejected")),
                    StatusCode::FORBIDDEN => Err(Error::Lan("already_paired")),
                    StatusCode::CONFLICT => Err(Error::Lan("other_version")),
                    _ => Err(Error::Lan("peer_error")),
                };
            }
            // A certificate that does not match the pin is not "unreachable": it is an impostor.
            Err(error) if is_certificate_error(&error) => {
                last_error = Error::Lan("wrong_certificate")
            }
            Err(_) => {}
        }
    }
    Err(last_error)
}

fn is_certificate_error(error: &reqwest::Error) -> bool {
    let mut source = std::error::Error::source(error);
    while let Some(cause) = source {
        if cause.to_string().to_lowercase().contains("certificate") {
            return true;
        }
        source = cause.source();
    }
    false
}

/// Pairs with the device that showed `code_text`, remembers it and shares `libraries`
/// with it.
pub async fn pair(
    database: &Database,
    code_text: &str,
    libraries: &[String],
) -> Result<KnownServer> {
    let code = PairingCode::decode(code_text).ok_or(Error::Lan("bad_code"))?;
    let request = {
        let conn = database.lock()?;
        if code.device_id == ops::device_id(&conn)? {
            return Err(Error::Lan("same_device"));
        }
        crate::people::ensure_may_share(&conn, libraries)?;
        PairRequest {
            token: code.token.clone(),
            device_id: ops::device_id(&conn)?,
            device_name: device_name(&conn)?,
        }
    };
    let client = pinned_client(&code.fingerprint)?;
    let (response, address): (PairResponse, String) =
        post(&client, &code.addresses, "/v1/pair", None, &request).await?;

    let mut addresses = code.addresses.clone();
    addresses.retain(|a| *a != address);
    addresses.insert(0, address);
    remember(database, response, addresses, code.fingerprint, libraries)
}

/// Pairs by hand with the device at `address`, which shows `pin` (D88): the number never travels, the exchange
/// confirms the certificate the device serves with, and that certificate is pinned from then on, as with the code.
pub async fn pair_with_pin(
    database: &Database,
    address: &str,
    pin: &str,
    libraries: &[String],
) -> Result<KnownServer> {
    let (device_id, name) = {
        let conn = database.lock()?;
        crate::people::ensure_may_share(&conn, libraries)?;
        (ops::device_id(&conn)?, device_name(&conn)?)
    };
    let (state, message) = super::pin::join(pin);
    let (client, seen) = noting_client()?;
    let (answer, _): (PinAnswer, String) = post(
        &client,
        &[address.to_owned()],
        "/v1/pair/pin/start",
        None,
        &PinStart {
            message: encode(&message),
        },
    )
    .await?;
    let fingerprint = seen
        .lock()
        .map_err(|_| Error::LockPoisoned)?
        .clone()
        .ok_or(Error::Lan("unreachable"))?;
    let key = state
        .finish(&decode(&answer.message)?)
        .map_err(|_| Error::Lan("wrong_pin"))?;
    // The device must have reached the same key, and be the one this connection's certificate belongs to: one in the
    // middle passing on another device's answer would confirm another certificate. A wrong number looks the same,
    // and either way nothing more is sent.
    let expected = super::pin::showing_confirmation(&key, &fingerprint);
    if !super::pin::confirms(&expected, &decode(&answer.confirmation)?) {
        return Err(Error::Lan("wrong_pin"));
    }

    // The second request pins the certificate the exchange was about.
    let (response, _): (PairResponse, String) = post(
        &pinned_client(&fingerprint)?,
        &[address.to_owned()],
        "/v1/pair/pin/finish",
        None,
        &PinFinish {
            session: answer.session,
            confirmation: encode(&super::pin::joining_confirmation(
                &key,
                &fingerprint,
                &device_id,
            )),
            device_id,
            device_name: name,
        },
    )
    .await
    .map_err(|error| match error {
        Error::Lan("rejected") => Error::Lan("wrong_pin"),
        other => other,
    })?;
    remember(
        database,
        response,
        vec![address.to_owned()],
        fingerprint,
        libraries,
    )
}

/// The paired device, remembered with what this one shares with it.
fn remember(
    database: &Database,
    response: PairResponse,
    addresses: Vec<String>,
    fingerprint: String,
    libraries: &[String],
) -> Result<KnownServer> {
    let server = KnownServer {
        device_id: response.device_id,
        name: response.device_name,
        addresses,
        fingerprint,
        secret: response.secret,
    };
    let conn = database.lock()?;
    save_server(&conn, &server)?;
    for library in libraries {
        share_library(&conn, library, &server.device_id)?;
    }
    Ok(server)
}

fn encode(bytes: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

fn decode(text: &str) -> Result<Vec<u8>> {
    use base64::Engine;
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(text)
        .map_err(|_| Error::Lan("peer_error"))
}

/// Pulls what the peer has, then pushes what it lacks. A library the peer has just
/// started sharing arrives in a second round, once this device has taken it up.
pub async fn sync(database: &Database, device_id: &str) -> Result<SyncReport> {
    let mut report = sync_once(database, device_id).await?;
    if report.taken_up {
        let again = sync_once(database, device_id).await?;
        report.received.add(&again.received);
        report.sent += again.sent;
        report.removed.extend(again.removed);
        report.foreign_clouds.extend(again.foreign_clouds);
    }
    Ok(report)
}

async fn sync_once(database: &Database, device_id: &str) -> Result<SyncReport> {
    let (server, local_device, pull) = {
        let conn = database.lock()?;
        let server = find_server(&conn, device_id)?.ok_or(Error::Lan("unknown_device"))?;
        let shared = shared_libraries(&conn, device_id)?;
        let pull = PullRequest {
            schema_version: ops::schema_version(&conn)?,
            vectors: sync::version_vectors(&conn, &shared)?,
            notices: notices_for(&conn, device_id)?,
        };
        (server, ops::device_id(&conn)?, pull)
    };
    let client = pinned_client(&server.fingerprint)?;
    let auth = Some((local_device.as_str(), server.secret.as_str()));

    let (pulled, address): (PullResponse, String) =
        match post(&client, &server.addresses, "/v1/sync/pull", auth, &pull).await {
            // The peer may have a new address: look for it on this network (D37).
            Err(Error::Lan("unreachable")) => {
                let found = rediscover(&server).await.ok_or(Error::Lan("unreachable"))?;
                post(&client, &[found], "/v1/sync/pull", auth, &pull).await?
            }
            other => other?,
        };
    let (received, to_send, taken_up, removed, foreign_clouds) = {
        let mut conn = database.lock()?;
        let before = shared_libraries(&conn, device_id)?;
        let offered: Vec<String> = pulled.vectors.keys().cloned().collect();
        let shared = reconcile(&mut conn, device_id, &offered, &pulled.notices)?;
        let taken_up = shared.iter().any(|library| !before.contains(library));
        let mut removed = Vec::new();
        for library in &pulled.notices.revoked {
            if before.contains(library) && !libraries::library_exists(&conn, library)? {
                removed.push(library.clone());
            }
        }
        let had: Vec<String> = shared
            .iter()
            .filter(|library| libraries::library_exists(&conn, library).unwrap_or(false))
            .cloned()
            .collect();
        let received = sync::merge(
            &mut conn,
            only_shared_operations(pulled.operations, &shared),
        )?;
        // Only the libraries that arrived now: the ones already here were told about when they came.
        let new: Vec<String> = shared
            .iter()
            .filter(|library| !had.contains(library))
            .cloned()
            .collect();
        let foreign_clouds = libraries::foreign_clouds(&conn, &new)?;
        register_in_shared(&mut conn, device_id)?;
        // With what the peer had already merged, and before working out what to send it (D96).
        crate::permissions::vouch_if_missing(&mut conn, &shared)?;
        crate::permissions::complete_withdrawals(&mut conn, &shared)?;
        let theirs = only_shared(pulled.vectors, &shared);
        (
            received,
            sync::operations_since(&conn, &theirs)?,
            taken_up,
            removed,
            foreign_clouds,
        )
    };

    let sent = to_send.len();
    if sent > 0 {
        let push = PushRequest {
            operations: to_send,
        };
        let _: (sync::MergeReport, String) = post(
            &client,
            std::slice::from_ref(&address),
            "/v1/sync/push",
            auth,
            &push,
        )
        .await?;
    }
    record_server_sync(&*database.lock()?, device_id, &address)?;
    Ok(SyncReport {
        received,
        sent,
        taken_up,
        removed,
        foreign_clouds,
    })
}

/// What a cover swap did, for the UI to reload covers when some arrived.
#[derive(Debug, Default, PartialEq)]
pub struct CoverReport {
    pub received: usize,
    pub sent: usize,
}

/// Swaps the cover files of the libraries shared with a paired device, after the operations (D82): this device
/// says what it has, the other says what it will send and what it wants, and each cover is checked when it
/// arrives. Nothing is trusted from the other side: only covers of editions of the shared libraries are fetched or
/// sent. A cover that fails is left for the next sync.
pub async fn exchange_covers(
    database: &Database,
    covers: &Covers,
    device_id: &str,
) -> Result<CoverReport> {
    let (server, local_device, referenced) = {
        let conn = database.lock()?;
        let server = find_server(&conn, device_id)?.ok_or(Error::Lan("unknown_device"))?;
        let shared = shared_libraries(&conn, device_id)?;
        (
            server,
            ops::device_id(&conn)?,
            cover_exchange::referenced(&conn, &shared)?,
        )
    };
    if referenced.is_empty() {
        return Ok(CoverReport::default());
    }
    let client = pinned_client(&server.fingerprint)?;
    let auth = Some((local_device.as_str(), server.secret.as_str()));
    let inventory = cover_exchange::inventory(covers, &referenced);
    let (swap, address): (Swap, String) = post(
        &client,
        &server.addresses,
        "/v1/covers/inventory",
        auth,
        &inventory,
    )
    .await?;

    let mut report = CoverReport::default();
    let fetch: Vec<String> = swap
        .send
        .into_iter()
        .filter(|name| referenced.contains(name) && !covers.has(name))
        .collect();
    for batch in fetch.chunks(cover_exchange::AT_ONCE) {
        let mut downloads = tokio::task::JoinSet::new();
        for name in batch {
            let request = authorized(client.get(cover_url(&address, name)), auth);
            let name = name.clone();
            downloads.spawn(async move { (name, fetch_bytes(request).await) });
        }
        while let Some(Ok((name, bytes))) = downloads.join_next().await {
            if let Some(bytes) = bytes
                && covers.store_arrived(&name, &bytes).is_ok()
            {
                report.received += 1;
            }
        }
    }
    let give: Vec<String> = swap
        .want
        .into_iter()
        .filter(|name| referenced.contains(name))
        .collect();
    for batch in give.chunks(cover_exchange::AT_ONCE) {
        let mut uploads = tokio::task::JoinSet::new();
        for name in batch {
            let Some(bytes) = covers.read(name) else {
                continue;
            };
            let request = authorized(client.put(cover_url(&address, name)).body(bytes), auth);
            uploads
                .spawn(async move { request.send().await.is_ok_and(|r| r.status().is_success()) });
        }
        while let Some(Ok(sent)) = uploads.join_next().await {
            report.sent += usize::from(sent);
        }
    }
    Ok(report)
}

fn cover_url(address: &str, name: &str) -> String {
    format!("https://{address}/v1/covers/{name}")
}

fn authorized(
    request: reqwest::RequestBuilder,
    auth: Option<(&str, &str)>,
) -> reqwest::RequestBuilder {
    match auth {
        Some((device_id, secret)) => request.header("x-device-id", device_id).bearer_auth(secret),
        None => request,
    }
}

/// The body of a successful answer, read up to the size a cover can have.
async fn fetch_bytes(request: reqwest::RequestBuilder) -> Option<Vec<u8>> {
    let mut response = request.send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        bytes.extend_from_slice(&chunk);
        if bytes.len() > MAX_COVER_BYTES {
            return None;
        }
    }
    Some(bytes)
}

/// Looks for a paired device that moved to another address on this device's own
/// subnets, at the ports it used before (D37). Only a peer presenting the pinned
/// certificate and the same device id counts as found.
pub async fn rediscover(server: &KnownServer) -> Option<String> {
    let ports: BTreeSet<u16> = server
        .addresses
        .iter()
        .filter_map(|address| address.rsplit_once(':')?.1.parse().ok())
        .collect();
    let candidates: Vec<String> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter(|interface| !interface.is_loopback())
        .filter_map(|interface| match interface.addr {
            if_addrs::IfAddr::V4(v4) => Some(hosts_in(v4.ip, v4.prefixlen)),
            if_addrs::IfAddr::V6(_) => None,
        })
        .flatten()
        .flat_map(|ip| ports.iter().map(move |port| format!("{ip}:{port}")))
        .filter(|candidate| !server.addresses.contains(candidate))
        .collect();
    find_among(&server.fingerprint, &server.device_id, candidates).await
}

/// A device nearby with a pairing window open (D88): all it says before the number is its name.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NearbyDevice {
    pub device_id: String,
    pub name: String,
    pub address: String,
}

/// The devices on this device's own networks with a pairing window open, found at the pairing port (D88).
pub async fn find_pairing(own_id: &str) -> Vec<NearbyDevice> {
    let candidates: Vec<String> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter(|interface| !interface.is_loopback())
        .filter_map(|interface| match interface.addr {
            if_addrs::IfAddr::V4(v4) => Some(hosts_in(v4.ip, v4.prefixlen)),
            if_addrs::IfAddr::V6(_) => None,
        })
        .flatten()
        .map(|ip| format!("{ip}:{}", super::PAIRING_PORT))
        .collect();
    pairing_among(own_id, candidates).await
}

/// Which of `candidates` answer with a pairing window open. No certificate is pinned yet: nothing is sent, and only
/// the name is read, which the number then confirms or not.
async fn pairing_among(own_id: &str, candidates: Vec<String>) -> Vec<NearbyDevice> {
    let Ok((client, _)) = noting_client_with(Duration::from_millis(700), Duration::from_secs(2))
    else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for batch in candidates.chunks(PROBES_AT_ONCE) {
        let mut probes = tokio::task::JoinSet::new();
        for candidate in batch {
            let (client, candidate) = (client.clone(), candidate.clone());
            probes.spawn(async move {
                let hello: Hello = client
                    .get(format!("https://{candidate}/v1/hello"))
                    .send()
                    .await
                    .ok()?
                    .json()
                    .await
                    .ok()?;
                (hello.app == super::server::APP_ID && hello.pairing_open).then_some(NearbyDevice {
                    device_id: hello.device_id,
                    name: hello.device_name,
                    address: candidate,
                })
            });
        }
        while let Some(probe) = probes.join_next().await {
            if let Ok(Some(device)) = probe
                && device.device_id != own_id
            {
                found.push(device);
            }
        }
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

/// Other hosts of the subnet of `ip`. Wide networks are narrowed to the /22 around
/// `ip` (at most 1022 hosts), which covers any home network.
fn hosts_in(ip: Ipv4Addr, prefix: u8) -> Vec<Ipv4Addr> {
    let prefix = prefix.clamp(22, 30);
    let mask = u32::MAX << (32 - prefix);
    let network = u32::from(ip) & mask;
    let broadcast = network | !mask;
    ((network + 1)..broadcast)
        .map(Ipv4Addr::from)
        .filter(|host| *host != ip)
        .collect()
}

const PROBES_AT_ONCE: usize = 64;

async fn find_among(fingerprint: &str, device_id: &str, candidates: Vec<String>) -> Option<String> {
    let client = pinned_client_with(
        fingerprint,
        Duration::from_millis(700),
        Duration::from_secs(2),
    )
    .ok()?;
    for batch in candidates.chunks(PROBES_AT_ONCE) {
        let mut probes = tokio::task::JoinSet::new();
        for candidate in batch {
            let (client, candidate) = (client.clone(), candidate.clone());
            probes.spawn(async move {
                let hello: Hello = client
                    .get(format!("https://{candidate}/v1/hello"))
                    .send()
                    .await
                    .ok()?
                    .json()
                    .await
                    .ok()?;
                Some((hello.device_id, candidate))
            });
        }
        while let Some(probe) = probes.join_next().await {
            if let Ok(Some((found_id, candidate))) = probe
                && found_id == device_id
            {
                return Some(candidate);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use kosmotheka_domain::{Change, CopyInput, EditionInput, Entity, Format, ValidBook};
    use tokio::net::TcpListener;

    use super::*;
    use crate::catalog::{self, BookFilter};
    use crate::lan::identity::Identity;
    use crate::lan::pairing::PairingWindow;
    use crate::lan::server::{self, RunningServer, ServerState};
    use crate::lan::{SharingNotices, list_devices, random_secret};
    use crate::libraries;

    /// The library a device was born with: the first one its database ever held.
    fn home(database: &Database) -> String {
        database
            .lock()
            .unwrap()
            .query_row("SELECT id FROM libraries ORDER BY rowid LIMIT 1", [], |r| {
                r.get(0)
            })
            .unwrap()
    }

    /// A library both devices have, without having synced it: what a hostile peer that knows the id, or a
    /// copy, would be (D84, D85). The desk founds it; the phone gets the log as of now and an administrator's
    /// place (D97), and from here they diverge. It is not how libraries normally meet.
    fn library_on_both(desk: &Database, phone: &Database) -> String {
        let mut conn = desk.lock().unwrap();
        let tx = conn.transaction().unwrap();
        let id = libraries::found(&tx, "").unwrap();
        tx.commit().unwrap();
        crate::sync::share_as_administrator(&conn, &id, &mut phone.lock().unwrap());
        id
    }

    /// The desk says the phone, which has the library, is the device of a new administrator (D97): a device that
    /// received a library is nobody's until someone says whose it is.
    fn give_place(desk: &Serving, phone: &Database, library: &str) {
        crate::sync::assign_as(
            &desk.database.lock().unwrap(),
            library,
            &mut phone.lock().unwrap(),
            "Another",
            "admin",
        );
    }

    fn add(database: &Database, title: &str) {
        let book = ValidBook {
            edition: EditionInput {
                title: title.into(),
                ..EditionInput::default()
            }
            .validate()
            .unwrap(),
            copy: CopyInput {
                owner: None,
                format: Format::Paperback,
                quantity: 1,
                location: None,
                acquired_on: None,
                platform: None,
                seasons: None,
            }
            .validate()
            .unwrap(),
        };
        let library = home(database);
        catalog::create_book(&mut database.lock().unwrap(), &library, &book, None).unwrap();
    }

    fn titles(database: &Database) -> Vec<String> {
        titles_in(database, &home(database))
    }

    struct Serving {
        database: Database,
        identity: Identity,
        state: ServerState,
        server: RunningServer,
    }

    async fn serve() -> Serving {
        let database = Database::in_memory();
        let identity = Identity::generate().unwrap();
        let state = ServerState {
            database: database.clone(),
            pairing: Arc::new(Mutex::new(None)),
            arrival: Arc::new(std::sync::OnceLock::new()),
            covers: Arc::new(std::sync::OnceLock::new()),
            fingerprint: identity.fingerprint().to_owned(),
        };
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let server =
            server::start(listener, identity.server_config().unwrap(), state.clone()).unwrap();
        Serving {
            database,
            identity,
            state,
            server,
        }
    }

    impl Serving {
        fn open_pairing(&self) -> String {
            let token = random_secret();
            *self.state.pairing.lock().unwrap() = Some(PairingWindow::open(
                token.clone(),
                vec![home(&self.database)],
            ));
            let conn = self.database.lock().unwrap();
            PairingCode {
                device_id: ops::device_id(&conn).unwrap(),
                name: "Desk".into(),
                addresses: vec![self.server.address.to_string()],
                fingerprint: self.identity.fingerprint().to_owned(),
                token,
            }
            .encode()
        }
    }

    impl Serving {
        /// Opens a window and returns where the desk is and the number it shows (D88).
        fn open_pin(&self) -> (String, String) {
            self.open_pairing();
            let pin = self
                .state
                .pairing
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .pin
                .clone();
            (self.server.address.to_string(), pin)
        }

        fn window(&self) -> Option<PairingWindow> {
            self.state.pairing.lock().unwrap().clone()
        }
    }

    fn other_pin(pin: &str) -> String {
        format!("{:06}", (pin.parse::<u32>().unwrap() + 1) % 1_000_000)
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn pair_with_the_number_then_sync() {
        let desk = serve().await;
        add(&desk.database, "On the desk");
        let phone = Database::in_memory();
        let (address, pin) = desk.open_pin();

        let server = pair_with_pin(&phone, &address, &pin, &[]).await.unwrap();

        assert_eq!(server.fingerprint, desk.identity.fingerprint());
        sync(&phone, &server.device_id).await.unwrap();
        assert!(titles_in(&phone, &home(&desk.database)).contains(&"On the desk".to_owned()));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_wrong_number_pairs_nothing() {
        let desk = serve().await;
        let phone = Database::in_memory();
        let (address, pin) = desk.open_pin();

        let wrong = pair_with_pin(&phone, &address, &other_pin(&pin), &[]).await;

        assert!(matches!(wrong, Err(Error::Lan("wrong_pin"))));
        assert!(
            list_devices(&desk.database.lock().unwrap(), "known_clients")
                .unwrap()
                .is_empty()
        );
        assert!(
            list_devices(&phone.lock().unwrap(), "known_servers")
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn three_wrong_numbers_close_the_window() {
        let desk = serve().await;
        let phone = Database::in_memory();
        let (address, pin) = desk.open_pin();
        for _ in 0..crate::lan::pin::PIN_ATTEMPTS {
            assert!(
                pair_with_pin(&phone, &address, &other_pin(&pin), &[])
                    .await
                    .is_err()
            );
        }

        // Even the right number comes too late: the window is closed.
        assert!(pair_with_pin(&phone, &address, &pin, &[]).await.is_err());
        assert!(desk.window().is_none());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_device_in_the_middle_gets_nothing_from_the_joining_one() {
        let desk = serve().await;
        let (_, pin) = desk.open_pin();
        // Someone in the middle passes on the desk's answer, number and all, but serves with a certificate of its
        // own: its confirmation speaks of the desk's certificate, not of the one the phone sees.
        let middle = serve().await;
        let middle = Serving {
            state: ServerState {
                fingerprint: desk.identity.fingerprint().to_owned(),
                ..middle.state.clone()
            },
            ..middle
        };
        let relay_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let relay = server::start(
            relay_listener,
            middle.identity.server_config().unwrap(),
            middle.state.clone(),
        )
        .unwrap();
        *middle.state.pairing.lock().unwrap() = Some(PairingWindow {
            pin: pin.clone(),
            ..PairingWindow::open(random_secret(), Vec::new())
        });
        let phone = Database::in_memory();

        let joined = pair_with_pin(&phone, &relay.address.to_string(), &pin, &[]).await;

        assert!(joined.is_err());
        // The phone never sent its confirmation: the exchange in the middle is still waiting for it.
        assert!(middle.window().unwrap().pin_session.is_some());
        assert!(
            list_devices(&phone.lock().unwrap(), "known_servers")
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn only_a_device_with_its_window_open_is_found_and_only_by_name() {
        let desk = serve().await;
        let closed = serve().await;
        desk.open_pairing();
        let candidates = vec![
            desk.server.address.to_string(),
            closed.server.address.to_string(),
        ];

        let found = pairing_among("phone", candidates).await;

        let desk_id = ops::device_id(&desk.database.lock().unwrap()).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].device_id, desk_id);
        // Itself is never on its own list.
        assert!(
            pairing_among(&desk_id, vec![desk.server.address.to_string()])
                .await
                .is_empty()
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_number_pairs_one_device_only() {
        let desk = serve().await;
        let (address, pin) = desk.open_pin();
        pair_with_pin(&Database::in_memory(), &address, &pin, &[])
            .await
            .unwrap();

        let second = pair_with_pin(&Database::in_memory(), &address, &pin, &[]).await;

        assert!(second.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn the_number_does_not_take_the_place_of_a_paired_device() {
        let desk = serve().await;
        let phone = Database::in_memory();
        let (address, pin) = desk.open_pin();
        pair_with_pin(&phone, &address, &pin, &[]).await.unwrap();

        let (address, pin) = desk.open_pin();
        let again = pair_with_pin(&phone, &address, &pin, &[]).await;

        assert!(matches!(again, Err(Error::Lan("already_paired"))));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn pair_then_sync_both_ways_over_tls() {
        let desk = serve().await;
        add(&desk.database, "On the desk");
        let phone = Database::in_memory();
        let library = home(&desk.database);

        // The desk's library reaches the phone, which then adds to it.
        let server = pair(&phone, &desk.open_pairing(), &[]).await.unwrap();
        let first = sync(&phone, &server.device_id).await.unwrap();
        give_place(&desk, &phone, &library);
        add_to(&phone, &library, "On the phone");
        let report = sync(&phone, &server.device_id).await.unwrap();

        // The phone gets the desk's founding (library, person and the desk's key) and its book (2), and
        // answers with its own key registration (1); then the desk gets the phone's book (1).
        assert_eq!((first.received.received, first.sent), (2, 1));
        assert_eq!((report.received.received, report.sent), (0, 1));
        assert_eq!(
            titles_in(&phone, &library),
            vec!["On the desk", "On the phone"]
        );
        assert_eq!(titles(&desk.database), vec!["On the desk", "On the phone"]);
        let clients = list_devices(&desk.database.lock().unwrap(), "known_clients").unwrap();
        assert_eq!(clients.len(), 1);
        assert!(clients[0].last_sync_at.is_some());

        // A third sync has nothing to do.
        let again = sync(&phone, &server.device_id).await.unwrap();
        assert_eq!((again.received.received, again.sent), (0, 0));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn the_server_hears_of_a_push_that_brought_something_new() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let desk = serve().await;
        let heard = Arc::new(AtomicUsize::new(0));
        let counter = heard.clone();
        let hook: super::super::server::ArrivalHook = Arc::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
        });
        assert!(desk.state.arrival.set(hook).is_ok());
        let phone = Database::in_memory();
        let library = home(&desk.database);
        let server = pair(&phone, &desk.open_pairing(), &[]).await.unwrap();

        // The phone's first sync brings its key registration.
        sync(&phone, &server.device_id).await.unwrap();
        assert_eq!(heard.load(Ordering::SeqCst), 1);
        // Nothing new: nothing to tell.
        sync(&phone, &server.device_id).await.unwrap();
        assert_eq!(heard.load(Ordering::SeqCst), 1);
        give_place(&desk, &phone, &library);
        add_to(&phone, &library, "On the phone");
        sync(&phone, &server.device_id).await.unwrap();
        assert_eq!(heard.load(Ordering::SeqCst), 2);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_paired_device_cannot_pair_again_until_forgotten() {
        let desk = serve().await;
        let phone = Database::in_memory();
        let server = pair(&phone, &desk.open_pairing(), &[]).await.unwrap();

        // Someone who saw the next code and claims the phone's id is turned away,
        // and the phone keeps syncing with its own secret.
        let again = pair(&phone, &desk.open_pairing(), &[]).await;
        assert!(matches!(again, Err(Error::Lan("already_paired"))));
        sync(&phone, &server.device_id).await.unwrap();

        // Once the desk forgets it, it pairs as new.
        let phone_id = ops::device_id(&phone.lock().unwrap()).unwrap();
        crate::lan::forget_device(&desk.database.lock().unwrap(), &phone_id).unwrap();
        pair(&phone, &desk.open_pairing(), &[]).await.unwrap();
    }

    fn add_to(database: &Database, library: &str, title: &str) {
        let book = ValidBook {
            edition: EditionInput {
                title: title.into(),
                ..EditionInput::default()
            }
            .validate()
            .unwrap(),
            copy: CopyInput {
                owner: None,
                format: Format::Paperback,
                quantity: 1,
                location: None,
                acquired_on: None,
                platform: None,
                seasons: None,
            }
            .validate()
            .unwrap(),
        };
        catalog::create_book(&mut database.lock().unwrap(), library, &book, None).unwrap();
    }

    fn titles_in(database: &Database, library: &str) -> Vec<String> {
        catalog::list_books(&database.lock().unwrap(), library, &BookFilter::default())
            .unwrap()
            .into_iter()
            .map(|b| b.title)
            .collect()
    }

    fn has_library(database: &Database, library: &str) -> bool {
        libraries::library_exists(&database.lock().unwrap(), library).unwrap()
    }

    fn id_of(database: &Database) -> String {
        ops::device_id(&database.lock().unwrap()).unwrap()
    }

    /// A desk with its default library and a "Club" one, each with a book.
    async fn desk_with_club() -> (Serving, String) {
        let desk = serve().await;
        add(&desk.database, "Desk's own");
        let club = libraries::create_library(&mut desk.database.lock().unwrap(), "Club").unwrap();
        add_to(&desk.database, &club, "Club book");
        (desk, club)
    }

    fn open_pairing_for(desk: &Serving, libraries: Vec<String>) -> String {
        let code = desk.open_pairing();
        desk.state
            .pairing
            .lock()
            .unwrap()
            .as_mut()
            .unwrap()
            .libraries = libraries;
        code
    }

    /// A library that arrives linked to the cloud of a server that is not the official one is marked in the
    /// report, to tell the person; one in the official cloud, or with no cloud, is not.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_library_in_the_cloud_of_another_server_is_marked_in_the_report_when_it_arrives() {
        let desk = serve().await;
        add(&desk.database, "Desk's own");
        let home_id = home(&desk.database);
        let foreign =
            libraries::create_library(&mut desk.database.lock().unwrap(), "Club").unwrap();
        let plain = libraries::create_library(&mut desk.database.lock().unwrap(), "Plain").unwrap();
        for (library, server) in [
            (&home_id, crate::account::OFFICIAL_SERVER),
            (&foreign, "https://biblio.casa-ruiz.es"),
        ] {
            let mut conn = desk.database.lock().unwrap();
            let tx = conn.transaction().unwrap();
            ops::record(
                &tx,
                library,
                "library.link",
                vec![Change::update(
                    Entity::Library,
                    library,
                    serde_json::json!({ "cloud_library_id": ops::new_id(), "cloud_server": server }),
                )],
            )
            .unwrap();
            tx.commit().unwrap();
        }
        let phone = Database::in_memory();

        let code = open_pairing_for(&desk, vec![home_id, foreign.clone(), plain]);
        let server = pair(&phone, &code, &[]).await.unwrap();
        let report = sync(&phone, &server.device_id).await.unwrap();

        assert_eq!(
            report.foreign_clouds.len(),
            1,
            "{:?}",
            report.foreign_clouds
        );
        assert_eq!(report.foreign_clouds[0].library, foreign);
        assert_eq!(report.foreign_clouds[0].name, "Club");
        assert_eq!(
            report.foreign_clouds[0].cloud_server,
            "https://biblio.casa-ruiz.es"
        );
        // The next session has no news: the library is not new any more.
        let again = sync(&phone, &server.device_id).await.unwrap();
        assert!(again.foreign_clouds.is_empty());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn only_the_chosen_libraries_travel() {
        let (desk, club) = desk_with_club().await;
        let phone = Database::in_memory();
        add(&phone, "Phone's own");

        let code = open_pairing_for(&desk, vec![club.clone()]);
        let server = pair(&phone, &code, &[]).await.unwrap();
        sync(&phone, &server.device_id).await.unwrap();

        assert_eq!(titles_in(&phone, &club), vec!["Club book"]);
        assert_eq!(titles(&phone), vec!["Phone's own"]);
        assert_eq!(titles(&desk.database), vec!["Desk's own"]);

        // Changes to the shared library go both ways from then on.
        give_place(&desk, &phone, &club);
        add_to(&phone, &club, "Added on the phone");
        sync(&phone, &server.device_id).await.unwrap();
        assert_eq!(
            titles_in(&desk.database, &club),
            vec!["Added on the phone", "Club book"]
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_library_both_have_travels_only_if_both_share_it() {
        // The same id on both devices, made on purpose (see `library_on_both`).
        let desk = serve().await;
        let phone = Database::in_memory();
        let repeated = library_on_both(&desk.database, &phone);
        add_to(&desk.database, &repeated, "On the desk");
        add_to(&phone, &repeated, "On the phone");

        // The desk offers it; the phone has one with the same id but did not choose
        // to share it, so nothing moves either way.
        let code = open_pairing_for(&desk, vec![repeated.clone()]);
        let server = pair(&phone, &code, &[]).await.unwrap();
        sync(&phone, &server.device_id).await.unwrap();

        assert_eq!(titles_in(&phone, &repeated), vec!["On the phone"]);
        assert_eq!(titles_in(&desk.database, &repeated), vec!["On the desk"]);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn revoking_access_removes_the_library_there_until_given_back() {
        let (desk, club) = desk_with_club().await;
        let phone = Database::in_memory();
        let code = open_pairing_for(&desk, vec![club.clone()]);
        let server = pair(&phone, &code, &[]).await.unwrap();
        sync(&phone, &server.device_id).await.unwrap();
        libraries::set_active_library(&phone.lock().unwrap(), &club).unwrap();
        let phone_id = id_of(&phone);

        libraries::revoke_access(&mut desk.database.lock().unwrap(), &club, &phone_id).unwrap();
        let report = sync(&phone, &server.device_id).await.unwrap();

        assert_eq!(report.removed, vec![club.clone()]);
        assert!(!has_library(&phone, &club));
        assert_ne!(ops::active_library(&phone.lock().unwrap()).unwrap(), club);
        assert!(has_library(&desk.database, &club), "the desk keeps it");
        // Nothing comes back on later syncs.
        sync(&phone, &server.device_id).await.unwrap();
        assert!(!has_library(&phone, &club));

        libraries::grant_access(&mut desk.database.lock().unwrap(), &club, &phone_id).unwrap();
        sync(&phone, &server.device_id).await.unwrap();
        assert_eq!(titles_in(&phone, &club), vec!["Club book"]);
    }

    /// D98: echar a una persona reaches their device by the road of D71: it removes the library when it syncs.
    #[tokio::test(flavor = "multi_thread")]
    async fn withdrawing_a_person_removes_the_library_from_their_device_when_it_syncs() {
        let (desk, club) = desk_with_club().await;
        let phone = Database::in_memory();
        let code = open_pairing_for(&desk, vec![club.clone()]);
        let server = pair(&phone, &code, &[]).await.unwrap();
        sync(&phone, &server.device_id).await.unwrap();
        // The phone registers itself in the club by writing in it, and the desk hears of it.
        give_place(&desk, &phone, &club);
        add_to(&phone, &club, "Phone's book");
        sync(&phone, &server.device_id).await.unwrap();
        let phone_id = id_of(&phone);
        let hugo = ops::new_id();
        {
            let mut conn = desk.database.lock().unwrap();
            let tx = conn.transaction().unwrap();
            ops::record(
                &tx,
                &club,
                "member.add",
                vec![kosmotheka_domain::Change::create(
                    kosmotheka_domain::Entity::Member,
                    &hugo,
                    serde_json::json!({ "name": "Hugo", "role": "editor" }),
                )],
            )
            .unwrap();
            tx.commit().unwrap();
            crate::people::assign_device(&mut conn, &club, &phone_id, Some(&hugo)).unwrap();
        }
        sync(&phone, &server.device_id).await.unwrap();
        assert!(has_library(&phone, &club));

        crate::people::withdraw_person(&mut desk.database.lock().unwrap(), &club, &hugo).unwrap();
        let report = sync(&phone, &server.device_id).await.unwrap();

        assert_eq!(report.removed, vec![club.clone()]);
        assert!(!has_library(&phone, &club));
        assert!(
            has_library(&desk.database, &club),
            "the desk keeps it, and Hugo stays in it"
        );
    }

    /// SEG-035: a phone paired and given to a person but not registered yet has no `devices` row,
    /// only `pending_owners` and `library_peers`; withdrawing that person has to reach it too.
    #[tokio::test(flavor = "multi_thread")]
    async fn withdrawing_a_person_reaches_a_phone_that_has_not_registered_yet() {
        let (desk, club) = desk_with_club().await;
        let phone = Database::in_memory();
        let code = open_pairing_for(&desk, vec![club.clone()]);
        let server = pair(&phone, &code, &[]).await.unwrap();
        let phone_id = id_of(&phone);
        let hugo = ops::new_id();
        {
            let mut conn = desk.database.lock().unwrap();
            // Paired but never synced: the desk has no row for the phone.
            crate::people::give_access(
                &mut conn,
                &phone_id,
                &crate::people::PersonPick {
                    id: Some(hugo.clone()),
                    name: "Hugo".into(),
                },
                &std::collections::BTreeMap::from([(club.clone(), "editor".to_owned())]),
                false,
                std::slice::from_ref(&club),
            )
            .unwrap();
            assert!(!crate::people::is_registered(&conn, &club, &phone_id).unwrap());
            crate::people::withdraw_person(&mut conn, &club, &hugo).unwrap();
        }

        sync(&phone, &server.device_id).await.unwrap();
        sync(&phone, &server.device_id).await.unwrap();

        assert!(
            !has_library(&phone, &club),
            "the phone must not get the club"
        );
        let conn = desk.database.lock().unwrap();
        let pending: i64 = conn
            .query_row("SELECT count(*) FROM pending_owners", [], |r| r.get(0))
            .unwrap();
        assert_eq!(pending, 0, "nothing waits to assign the phone to Hugo");
        let owner: Option<String> = conn
            .query_row(
                "SELECT member_id FROM devices WHERE library_id = ?1 AND id = ?2",
                [&club, &phone_id],
                |r| r.get(0),
            )
            .ok()
            .flatten();
        assert_eq!(owner, None, "the phone is nobody's when it registers");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_revoked_device_is_refused_its_old_offer() {
        let (desk, club) = desk_with_club().await;
        let phone = Database::in_memory();
        let code = open_pairing_for(&desk, vec![club.clone()]);
        let server = pair(&phone, &code, &[]).await.unwrap();
        sync(&phone, &server.device_id).await.unwrap();
        give_place(&desk, &phone, &club);

        libraries::revoke_access(&mut desk.database.lock().unwrap(), &club, &id_of(&phone))
            .unwrap();
        // The phone changes the library before it hears of the revocation.
        add_to(&phone, &club, "Too late");
        sync(&phone, &server.device_id).await.unwrap();

        assert_eq!(titles_in(&desk.database, &club), vec!["Club book"]);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_left_library_is_not_offered_again() {
        let (desk, club) = desk_with_club().await;
        let phone = Database::in_memory();
        let code = open_pairing_for(&desk, vec![club.clone()]);
        let server = pair(&phone, &code, &[]).await.unwrap();
        sync(&phone, &server.device_id).await.unwrap();

        libraries::leave_library(&mut phone.lock().unwrap(), &club).unwrap();
        sync(&phone, &server.device_id).await.unwrap();
        sync(&phone, &server.device_id).await.unwrap();

        assert!(!has_library(&phone, &club));
        let desk_conn = desk.database.lock().unwrap();
        assert!(
            shared_libraries(&desk_conn, &id_of(&phone))
                .unwrap()
                .is_empty()
        );
        let notices: i64 = phone
            .lock()
            .unwrap()
            .query_row("SELECT count(*) FROM leave_notices", [], |row| row.get(0))
            .unwrap();
        assert_eq!(notices, 0, "the notice goes once the desk stops offering");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_revocation_reaches_the_device_through_another_one() {
        // The desk and the tablet both serve; the phone syncs with both, and the
        // desk also syncs with the tablet.
        let (desk, club) = desk_with_club().await;
        let tablet = serve().await;
        let phone = Database::in_memory();
        let to_tablet = pair(
            &desk.database,
            &tablet.open_pairing(),
            std::slice::from_ref(&club),
        )
        .await
        .unwrap();
        sync(&desk.database, &to_tablet.device_id).await.unwrap();
        // Every operation of the desk before the revocation is already known to the phone, so that it chains.
        give_place(&desk, &tablet.database, &club);
        let code = open_pairing_for(&desk, vec![club.clone()]);
        let phone_to_desk = pair(&phone, &code, &[]).await.unwrap();
        sync(&phone, &phone_to_desk.device_id).await.unwrap();
        give_place(&desk, &phone, &club);
        let code = open_pairing_for(&tablet, vec![club.clone()]);
        let phone_to_tablet = pair(&phone, &code, std::slice::from_ref(&club))
            .await
            .unwrap();
        sync(&phone, &phone_to_tablet.device_id).await.unwrap();
        assert_eq!(titles_in(&tablet.database, &club), vec!["Club book"]);

        libraries::revoke_access(&mut desk.database.lock().unwrap(), &club, &id_of(&phone))
            .unwrap();
        sync(&desk.database, &to_tablet.device_id).await.unwrap();
        // The tablet heard of it from the desk: it stops sharing and tells the phone.
        add_to(&tablet.database, &club, "After the revocation");
        let report = sync(&phone, &phone_to_tablet.device_id).await.unwrap();

        assert_eq!(report.removed, vec![club.clone()]);
        assert!(!has_library(&phone, &club));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_deleted_library_is_not_taken_up_when_offered() {
        // SEG-010: the desk deleted a library long ago; its log keeps the delete. The
        // phone shares a library with the same id (made on purpose, standing for a
        // copied or hostile id), and the desk shares nothing. Nothing may move, and
        // above all the desk's delete must never reach the phone.
        let (desk, club) = desk_with_club().await;
        let phone = Database::in_memory();
        let repeated = library_on_both(&desk.database, &phone);
        libraries::set_active_library(&desk.database.lock().unwrap(), &club).unwrap();
        libraries::delete_library(&mut desk.database.lock().unwrap(), &repeated).unwrap();
        add_to(&phone, &repeated, "Phone's own");

        let code = open_pairing_for(&desk, vec![]);
        let server = pair(&phone, &code, std::slice::from_ref(&repeated))
            .await
            .unwrap();
        sync(&phone, &server.device_id).await.unwrap();

        assert_eq!(titles_in(&phone, &repeated), vec!["Phone's own"]);
        assert!(!has_library(&desk.database, &repeated));
        assert!(
            shared_libraries(&desk.database.lock().unwrap(), &id_of(&phone))
                .unwrap()
                .is_empty(),
            "the desk did not choose to share it"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_forged_revocation_notice_removes_nothing() {
        // SEG-011: a paired phone that only reads sends, with a modified app, a
        // notice saying the desk lost access to the club. No signed revocation
        // backs it, so the desk keeps the library and its log.
        let (desk, club) = desk_with_club().await;
        let phone = Database::in_memory();
        let code = open_pairing_for(&desk, vec![club.clone()]);
        let server = pair(&phone, &code, &[]).await.unwrap();
        sync(&phone, &server.device_id).await.unwrap();
        sync(&phone, &server.device_id).await.unwrap();

        // First a bare notice, then one with a revocation the phone signed itself,
        // which a reader may not make.
        let desk_id = id_of(&desk.database);
        let phone_id = id_of(&phone);
        let phone_previous = ops::latest_of(&phone.lock().unwrap(), &club, &phone_id).unwrap();
        let mut own_proof = kosmotheka_domain::Operation {
            id: ops::new_id(),
            library: club.clone(),
            hlc: ops::last_hlc(&phone.lock().unwrap()).unwrap().unwrap(),
            intent: "library.revoke".into(),
            changes: vec![kosmotheka_domain::Change::create(
                kosmotheka_domain::Entity::Revocation,
                ops::new_id(),
                serde_json::json!({ "device_id": desk_id, "device_name": "Desk" }),
            )],
            previous: phone_previous,
            signature: None,
        };
        own_proof.hlc.millis += 1;
        own_proof.signature = Some(
            ops::signing_key(&phone.lock().unwrap())
                .unwrap()
                .sign(&own_proof),
        );
        let client = pinned_client(&server.fingerprint).unwrap();
        for proofs in [vec![], vec![own_proof]] {
            let forged = {
                let conn = phone.lock().unwrap();
                PullRequest {
                    schema_version: ops::schema_version(&conn).unwrap(),
                    vectors: sync::version_vectors(&conn, std::slice::from_ref(&club)).unwrap(),
                    notices: SharingNotices {
                        revoked: vec![club.clone()],
                        left: vec![],
                        proofs: proofs
                            .into_iter()
                            .map(|operation| sync::SyncOperation {
                                schema_version: ops::schema_version(&conn).unwrap(),
                                operation,
                            })
                            .collect(),
                    },
                }
            };
            let _: (PullResponse, String) = post(
                &client,
                &server.addresses,
                "/v1/sync/pull",
                Some((phone_id.as_str(), server.secret.as_str())),
                &forged,
            )
            .await
            .unwrap();
        }

        assert!(has_library(&desk.database, &club));
        assert_eq!(titles_in(&desk.database, &club), vec!["Club book"]);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_pairing_code_works_only_once() {
        let desk = serve().await;
        let code = desk.open_pairing();

        pair(&Database::in_memory(), &code, &[]).await.unwrap();
        let second = pair(&Database::in_memory(), &code, &[]).await;

        assert!(matches!(second, Err(Error::Lan("rejected"))));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_different_certificate_is_refused() {
        let desk = serve().await;
        let mut code = PairingCode::decode(&desk.open_pairing()).unwrap();
        code.fingerprint = Identity::generate().unwrap().fingerprint().to_owned();

        let result = pair(&Database::in_memory(), &code.encode(), &[]).await;

        assert!(
            matches!(result, Err(Error::Lan("wrong_certificate"))),
            "{result:?}"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_forgotten_device_can_no_longer_sync() {
        let desk = serve().await;
        let phone = Database::in_memory();
        let server = pair(&phone, &desk.open_pairing(), &[]).await.unwrap();
        let phone_id = ops::device_id(&phone.lock().unwrap()).unwrap();
        crate::lan::forget_device(&desk.database.lock().unwrap(), &phone_id).unwrap();

        let result = sync(&phone, &server.device_id).await;

        assert!(matches!(result, Err(Error::Lan("rejected"))));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn nobody_listening_is_unreachable() {
        let desk = serve().await;
        let code = desk.open_pairing();
        drop(desk);

        let result = pair(&Database::in_memory(), &code, &[]).await;

        assert!(matches!(result, Err(Error::Lan("unreachable"))));
    }

    #[test]
    fn subnet_hosts_skip_network_broadcast_and_self() {
        let hosts = hosts_in(Ipv4Addr::new(192, 168, 1, 149), 24);
        assert_eq!(hosts.len(), 253);
        assert_eq!(hosts.first(), Some(&Ipv4Addr::new(192, 168, 1, 1)));
        assert_eq!(hosts.last(), Some(&Ipv4Addr::new(192, 168, 1, 254)));
        assert!(!hosts.contains(&Ipv4Addr::new(192, 168, 1, 149)));
        assert_eq!(
            hosts_in(Ipv4Addr::new(10, 0, 3, 7), 8).len(),
            1021,
            "wide networks are capped"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_moved_device_is_found_only_with_its_certificate_and_id() {
        let desk = serve().await;
        let desk_id = ops::device_id(&desk.database.lock().unwrap()).unwrap();
        let right = desk.server.address.to_string();
        let candidates = vec!["127.0.0.1:1".to_owned(), right.clone()];

        let found = find_among(desk.identity.fingerprint(), &desk_id, candidates.clone()).await;
        assert_eq!(found, Some(right));

        assert_eq!(
            find_among(
                desk.identity.fingerprint(),
                "someone-else",
                candidates.clone()
            )
            .await,
            None
        );
        let impostor = Identity::generate().unwrap();
        assert_eq!(
            find_among(impostor.fingerprint(), &desk_id, candidates).await,
            None
        );
    }

    // --- Covers (D82) -------------------------------------------------------------------------------------------

    fn covers_in(name: &str) -> Covers {
        let dir = std::env::temp_dir().join(format!(
            "kosmotheka-lan-covers-{name}-{}-{}",
            std::process::id(),
            ops::new_id()
        ));
        Covers::new(dir).unwrap()
    }

    /// A small cover, different for each seed.
    fn cover(covers: &Covers, seed: u8) -> String {
        let picture = image::RgbImage::from_fn(60, 90, |x, y| {
            image::Rgb([
                seed.wrapping_mul(47),
                u8::try_from((x * 4) % 256).unwrap(),
                u8::try_from((y * 2) % 256).unwrap() ^ seed.wrapping_mul(91),
            ])
        });
        let mut png = std::io::Cursor::new(Vec::new());
        picture.write_to(&mut png, image::ImageFormat::Png).unwrap();
        covers.store_cover(png.get_ref()).unwrap()
    }

    fn add_with_cover(database: &Database, library: &str, title: &str, cover: &str) {
        let book = ValidBook {
            edition: EditionInput {
                title: title.into(),
                ..EditionInput::default()
            }
            .validate()
            .unwrap(),
            copy: CopyInput {
                owner: None,
                format: Format::Paperback,
                quantity: 1,
                location: None,
                acquired_on: None,
                platform: None,
                seasons: None,
            }
            .validate()
            .unwrap(),
        };
        catalog::create_book(&mut database.lock().unwrap(), library, &book, Some(cover)).unwrap();
    }

    /// What a modified app could ask the desk for directly, with the phone's own credentials.
    async fn ask_for_cover(phone: &Database, desk: &Serving, name: &str) -> StatusCode {
        let server = find_server(&phone.lock().unwrap(), &id_of(&desk.database))
            .unwrap()
            .unwrap();
        let phone_id = id_of(phone);
        let client = pinned_client(&server.fingerprint).unwrap();
        let request = authorized(
            client.get(cover_url(&desk.server.address.to_string(), name)),
            Some((phone_id.as_str(), server.secret.as_str())),
        );
        request.send().await.unwrap().status()
    }

    async fn offer_cover(
        phone: &Database,
        desk: &Serving,
        name: &str,
        bytes: Vec<u8>,
    ) -> StatusCode {
        let server = find_server(&phone.lock().unwrap(), &id_of(&desk.database))
            .unwrap()
            .unwrap();
        let phone_id = id_of(phone);
        let client = pinned_client(&server.fingerprint).unwrap();
        let request = authorized(
            client
                .put(cover_url(&desk.server.address.to_string(), name))
                .body(bytes),
            Some((phone_id.as_str(), server.secret.as_str())),
        );
        request.send().await.unwrap().status()
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn covers_travel_both_ways_after_the_operations() {
        let desk = serve().await;
        let desk_covers = covers_in("desk");
        assert!(desk.state.covers.set(desk_covers.clone()).is_ok());
        let library = home(&desk.database);
        let on_desk = cover(&desk_covers, 1);
        add_with_cover(&desk.database, &library, "Catan", &on_desk);
        let phone = Database::in_memory();
        let phone_covers = covers_in("phone");

        let server = pair(&phone, &desk.open_pairing(), &[]).await.unwrap();
        sync(&phone, &server.device_id).await.unwrap();
        let first = exchange_covers(&phone, &phone_covers, &server.device_id)
            .await
            .unwrap();
        assert_eq!(
            first,
            CoverReport {
                received: 1,
                sent: 0
            }
        );
        assert_eq!(
            phone_covers.read(&on_desk),
            desk_covers.read(&on_desk),
            "the very same file"
        );

        give_place(&desk, &phone, &library);
        let on_phone = cover(&phone_covers, 2);
        add_with_cover(&phone, &library, "Tehanu", &on_phone);
        sync(&phone, &server.device_id).await.unwrap();
        let second = exchange_covers(&phone, &phone_covers, &server.device_id)
            .await
            .unwrap();

        assert_eq!(
            second,
            CoverReport {
                received: 0,
                sent: 1
            }
        );
        assert!(desk_covers.has(&on_phone));
        let third = exchange_covers(&phone, &phone_covers, &server.device_id)
            .await
            .unwrap();
        assert_eq!(third, CoverReport::default(), "nothing left to swap");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_paired_device_never_gets_a_cover_of_a_library_not_shared_with_it() {
        let desk = serve().await;
        let desk_covers = covers_in("desk-secret");
        assert!(desk.state.covers.set(desk_covers.clone()).is_ok());
        let secret = {
            let mut conn = desk.database.lock().unwrap();
            crate::libraries::create_library(&mut conn, "Diario").unwrap()
        };
        let hidden = cover(&desk_covers, 3);
        add_with_cover(&desk.database, &secret, "Mi diario", &hidden);
        let phone = Database::in_memory();
        let phone_covers = covers_in("phone-secret");
        let server = pair(&phone, &desk.open_pairing(), &[]).await.unwrap();
        sync(&phone, &server.device_id).await.unwrap();

        // Knowing the name is not enough: the phone may only get covers of what it receives.
        assert_eq!(
            ask_for_cover(&phone, &desk, &hidden).await,
            StatusCode::NOT_FOUND
        );
        // Nor does saying it lacks it in the inventory.
        let report = exchange_covers(&phone, &phone_covers, &server.device_id)
            .await
            .unwrap();
        assert_eq!(report.received, 0);
        assert!(!phone_covers.has(&hidden));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_device_whose_access_was_withdrawn_gets_no_cover() {
        let desk = serve().await;
        let desk_covers = covers_in("desk-revoked");
        assert!(desk.state.covers.set(desk_covers.clone()).is_ok());
        let library = home(&desk.database);
        let shown = cover(&desk_covers, 4);
        add_with_cover(&desk.database, &library, "Catan", &shown);
        let phone = Database::in_memory();
        let server = pair(&phone, &desk.open_pairing(), &[]).await.unwrap();
        sync(&phone, &server.device_id).await.unwrap();
        assert_eq!(ask_for_cover(&phone, &desk, &shown).await, StatusCode::OK);

        desk.database
            .lock()
            .unwrap()
            .execute(
                "INSERT INTO revocations (library_id, id, device_id, device_name) VALUES (?1, ?2, ?3, 'Phone')",
                [&library, &ops::new_id(), &id_of(&phone)],
            )
            .unwrap();

        assert_eq!(
            ask_for_cover(&phone, &desk, &shown).await,
            StatusCode::NOT_FOUND
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn the_desk_only_takes_covers_it_lacks_of_its_shared_editions_and_proved_to_be_them() {
        let desk = serve().await;
        let desk_covers = covers_in("desk-take");
        assert!(desk.state.covers.set(desk_covers.clone()).is_ok());
        let library = home(&desk.database);
        let phone = Database::in_memory();
        let phone_covers = covers_in("phone-take");
        let server = pair(&phone, &desk.open_pairing(), &[]).await.unwrap();
        sync(&phone, &server.device_id).await.unwrap();
        give_place(&desk, &phone, &library);
        let real = cover(&phone_covers, 5);
        add_with_cover(&phone, &library, "Tehanu", &real);
        sync(&phone, &server.device_id).await.unwrap();
        let unrelated = cover(&phone_covers, 6);

        // Another image under the name of the real one.
        let other = phone_covers.read(&unrelated).unwrap();
        assert_eq!(
            offer_cover(&phone, &desk, &real, other).await,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        // A cover no shared edition points to: the desk is no storage for anything else.
        let bytes = phone_covers.read(&unrelated).unwrap();
        assert_eq!(
            offer_cover(&phone, &desk, &unrelated, bytes).await,
            StatusCode::NOT_FOUND
        );
        // A name that tries to leave the covers folder never reaches the disk.
        assert_ne!(
            offer_cover(&phone, &desk, "..%2F..%2Fsync-key.der", b"x".to_vec()).await,
            StatusCode::NO_CONTENT
        );
        assert!(!desk_covers.has(&real) && !desk_covers.has(&unrelated));

        // The real one, with its real bytes, is taken.
        let bytes = phone_covers.read(&real).unwrap();
        assert_eq!(
            offer_cover(&phone, &desk, &real, bytes).await,
            StatusCode::NO_CONTENT
        );
        assert!(desk_covers.has(&real));
    }

    /// Posts `body` as it is to the desk, as `auth` (device and secret) or as nobody.
    async fn post_raw(
        desk: &Serving,
        path: &str,
        auth: Option<(&str, &str)>,
        body: String,
    ) -> reqwest::Result<StatusCode> {
        let mut request = pinned_client(desk.identity.fingerprint())
            .unwrap()
            .post(format!("https://{}{path}", desk.server.address))
            .header("content-type", "application/json")
            .body(body);
        if let Some((device_id, secret)) = auth {
            request = request.header("x-device-id", device_id).bearer_auth(secret);
        }
        Ok(request.send().await?.status())
    }

    /// A push whose one change carries a value that nests past serde_json's depth limit (RUSTSEC-2026-0650).
    fn nested_push(database: &Database) -> String {
        const MARK: &str = "nested value goes here";
        let from_scratch = [(home(database), Default::default())].into();
        let mut operations =
            crate::sync::operations_since(&database.lock().unwrap(), &from_scratch).unwrap();
        operations.truncate(1);
        operations[0].operation.changes[0]
            .fields
            .insert("name".into(), MARK.into());
        let mut nested = "1".to_owned();
        for _ in 0..300 {
            let text = format!("{}{nested}{}", "[".repeat(120), "]".repeat(120))
                .replace('\\', "\\u005c")
                .replace('"', "\\u0022");
            nested = format!(r#"{{"$serde_json::private::RawValue":"{text}"}}"#);
        }
        let body = serde_json::to_string(&PushRequest { operations }).unwrap();
        assert!(body.contains(MARK));
        body.replace(&format!("\"{MARK}\""), &nested)
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn what_a_stranger_sends_is_not_even_read() {
        let desk = serve().await;
        for path in ["/v1/sync/pull", "/v1/sync/push", "/v1/covers/inventory"] {
            for auth in [None, Some(("a-stranger", "a-guess"))] {
                let status = post_raw(&desk, path, auth, "not json".into())
                    .await
                    .unwrap();
                assert_eq!(status, StatusCode::UNAUTHORIZED, "{path}");
            }
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_value_nested_without_end_does_not_bring_the_app_down() {
        let desk = serve().await;
        add(&desk.database, "On the desk");
        let (device_id, secret) = (ops::new_id(), "known to both");
        crate::lan::save_client(&desk.database.lock().unwrap(), &device_id, "Phone", secret)
            .unwrap();
        let body = nested_push(&desk.database);

        // A stranger is turned away before the body is read, so the connection may close while it still sends:
        // it sees either the refusal or a broken connection.
        if let Ok(status) = post_raw(&desk, "/v1/sync/push", None, body.clone()).await {
            assert_eq!(status, StatusCode::UNAUTHORIZED);
        }
        // A paired device whose app was modified. Its answer also shows the desk is still up.
        let status = post_raw(&desk, "/v1/sync/push", Some((&device_id, secret)), body)
            .await
            .unwrap();
        assert!(status.is_client_error(), "{status}");
        assert_eq!(titles(&desk.database), ["On the desk"]);
    }
}
