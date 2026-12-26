// SPDX-License-Identifier: Apache-2.0

//! First-use enrollment only. Key changes require a separate review.

use std::time::Duration;

use base64::{Engine as _, engine::general_purpose::STANDARD_NO_PAD};
use tokio::time::{Instant, timeout_at};
use uuid::Uuid;

use super::Target;
use crate::{
    connection::{
        ConnectionPlan, ConnectionRoute, HostKeyPresentation, HostKeyStatus, assess_host_key,
        path_revision, preparation::manual_host_key, probe_host_key,
        resolve_identified_connection_plan,
    },
    inventory::RouteLabel,
    repository::{Record, RecordError, Repository, TrustRecord},
    store::Store,
};

const DIRECT_ONLY: &str = "First-use trust requires a direct Login in the Local workspace.";
const STALE: &str = "The saved Login or route changed. Select it again.";
const TIMED_OUT: &str = "Host key verification timed out. Check the address and try again.";
const REVIEW: &str = "This Host has prior trust records. Review the host key in Scoplen.";

fn direct_plan(store: &Store, target: Target<'_>) -> Result<ConnectionPlan, &'static str> {
    if target.login.route != RouteLabel::Direct
        || target.login.route_id.is_some()
        || !matches!(store.account_profile_binding(), Ok(None))
        || !matches!(store.personal_record(), Ok(None))
    {
        return Err(DIRECT_ONLY);
    }
    let login = Uuid::parse_str(&target.login.id).map_err(|_| STALE)?;
    let (plan, credential, revision) =
        resolve_identified_connection_plan(store, login).map_err(|_| STALE)?;
    if plan.route != ConnectionRoute::Direct
        || [login, plan.host_id, credential]
            .iter()
            .any(|id| !matches!(store.object_vault(*id), Ok(None)))
    {
        return Err(DIRECT_ONLY);
    }
    if plan.host_id.to_string() != target.host.id
        || plan.address != target.host.address
        || plan.port != target.host.port
        || plan.username != target.login.username
        || path_revision(revision, std::iter::empty()) != target.login.revision
    {
        return Err(STALE);
    }
    Ok(plan)
}

pub(super) fn can_enroll(store: &Store, target: Target<'_>) -> bool {
    let Ok(plan) = direct_plan(store, target) else { return false };
    Repository::<TrustRecord>::new(store)
        .list()
        .is_ok_and(|records| records.iter().all(|record| record.host != Some(plan.host_id)))
}

/// Pin the first key of a saved direct Local Login without authenticating.
///
/// The caller must hold the exclusive workspace lock and supply the complete
/// OpenSSH SHA256 fingerprint obtained through an independent trusted channel.
/// Repeating the same verified key is safe. This never rotates or revives keys.
pub async fn trust_first_host_key(
    store: &Store,
    target: Target<'_>,
    fingerprint: &str,
) -> Result<(), &'static str> {
    let deadline = Instant::now() + Duration::from_secs(30);
    if !fingerprint.strip_prefix("SHA256:").is_some_and(|digest| {
        digest.len() == 43 && STANDARD_NO_PAD.decode(digest).is_ok_and(|bytes| bytes.len() == 32)
    }) {
        return Err("Supply the complete OpenSSH SHA256 fingerprint without padding.");
    }
    let plan = direct_plan(store, target)?;
    let key = timeout_at(deadline, probe_host_key(&plan))
        .await
        .map_err(|_| TIMED_OUT)?
        .map_err(|_| "Could not read the SSH host key. Check the saved address and port.")?;
    if key.fingerprint != fingerprint {
        return Err("Host key mismatch. Verify the fingerprint with the server administrator.");
    }
    if direct_plan(store, target)? != plan {
        return Err(STALE);
    }
    save_first(store, plan.host_id, &key, deadline)
}

fn save_first(
    store: &Store,
    host: Uuid,
    key: &HostKeyPresentation,
    deadline: Instant,
) -> Result<(), &'static str> {
    let device = store.device_id();
    let saved = store
        .write_batch_with_snapshot::<RecordError>(TrustRecord::TYPE, |objects| {
            // Check history under the write lock. A revoked key can appear
            // "new" to the ordinary interactive preparation flow.
            for object in &objects {
                if TrustRecord::read(object)?.host == Some(host) {
                    return Ok(Vec::new());
                }
            }
            if Instant::now() >= deadline {
                return Ok(Vec::new());
            }
            Ok(vec![manual_host_key(device, None, host, key)?])
        })
        .map_err(|_| "Could not save the verified SSH host key.")?;
    if saved.is_empty() {
        if Instant::now() >= deadline {
            return Err(TIMED_OUT);
        }
        if assess_host_key(store, host, key).map_err(|_| REVIEW)?.status != HostKeyStatus::Trusted {
            return Err(REVIEW);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, atomic::Ordering};

    use super::*;
    use crate::{
        connection::{
            preparation::{PreparationControl, PreparationEvent, prepare_connection},
            test_peer::Peer,
        },
        inventory::{HostSource, HostSummary, Inventory, NewHost, SignIn},
        repository::{
            AccessProfile, AccessProfileChange, Edit, Host, HostChange, Route, RouteChange,
            RouteChoice, RouteKind, TrustRecordChange,
        },
    };

    fn fixture(port: u16) -> (tempfile::TempDir, Arc<Store>, HostSummary) {
        let dir = tempfile::tempdir().unwrap();
        let key = scoplen_crypto::LocalDatabaseKey::new([7; 32]);
        let store = Arc::new(Store::open(&dir.path().join("local.db"), &key).unwrap());
        let host = Inventory::new(store.clone())
            .add_host(NewHost {
                name: None,
                address: "127.0.0.1".into(),
                port: Some(port),
                username: "trust-fixture".into(),
                sign_in: SignIn::Password { password: "disposable-trust-password".into() },
            })
            .unwrap()
            .summary;
        (dir, store, host)
    }

    fn target(host: &HostSummary) -> Target<'_> {
        Target { host, login: &host.connection_logins[0] }
    }

    #[tokio::test]
    async fn only_an_exact_verified_key_enables_later_authentication() {
        let peer = Peer::start().await;
        let (_dir, store, host) = fixture(peer.port);
        let target = target(&host);
        let records = Repository::<TrustRecord>::new(&store);
        let fingerprint = &peer.key.fingerprint;
        assert!(can_enroll(&store, target));
        let wrong = format!("SHA256:{}", STANDARD_NO_PAD.encode([0; 32]));
        for invalid in [wrong, format!("{fingerprint}="), fingerprint[7..].to_string()] {
            assert!(trust_first_host_key(&store, target, &invalid).await.is_err());
        }
        let id = Uuid::parse_str(&host.id).unwrap();
        assert_eq!(save_first(&store, id, &peer.key, Instant::now()), Err(TIMED_OUT));
        assert!(records.list().unwrap().is_empty());
        trust_first_host_key(&store, target, fingerprint).await.unwrap();
        trust_first_host_key(&store, target, fingerprint).await.unwrap();
        assert_eq!(records.list().unwrap().len(), 1);
        assert!(!can_enroll(&store, target));
        assert_eq!(peer.authentications.load(Ordering::SeqCst), 0);
        assert_eq!(peer.challenges.load(Ordering::SeqCst), 0);
        assert_eq!(peer.session_channels.load(Ordering::SeqCst), 0);
        let connection = prepare_connection(
            &store,
            Uuid::parse_str(&target.login.id).unwrap(),
            &PreparationControl::default(),
            |event| match event {
                PreparationEvent::Progress { .. } | PreparationEvent::Verified { .. } => Ok(()),
                _ => Err("unexpected prompt".into()),
            },
        )
        .await
        .unwrap();
        assert_eq!(peer.authentications.load(Ordering::SeqCst), 1);
        connection.close().await.unwrap();
    }

    #[tokio::test]
    async fn first_use_cannot_change_revoke_or_reconfirm_existing_keys() {
        let peer = Peer::start().await;
        let (_dir, store, host) = fixture(peer.port);
        let records = Repository::<TrustRecord>::new(&store);
        trust_first_host_key(&store, target(&host), &peer.key.fingerprint).await.unwrap();
        let original = records.list().unwrap();
        let replacement = Peer::start().await;
        Repository::<Host>::new(&store)
            .update(
                Uuid::parse_str(&host.id).unwrap(),
                HostChange { port: Edit::Set(replacement.port), ..Default::default() },
            )
            .unwrap();
        let fingerprint = &replacement.key.fingerprint;
        assert_eq!(trust_first_host_key(&store, target(&host), fingerprint).await, Err(STALE));
        let current = Inventory::new(store.clone()).hosts(HostSource::All, String::new()).unwrap();
        let updated = target(&current[0]);
        assert_eq!(trust_first_host_key(&store, updated, fingerprint).await, Err(REVIEW));
        assert_eq!(records.list().unwrap(), original);
        for change in [
            TrustRecordChange {
                key: Edit::Set(replacement.key.key.clone()),
                fingerprint: Edit::Set(fingerprint.clone()),
                accepted_by_device: Edit::Set(Uuid::now_v7()),
                ..Default::default()
            },
            TrustRecordChange { revoked: Some(true), ..Default::default() },
        ] {
            let record = records.update(original[0].meta.id, change).unwrap();
            assert!(!can_enroll(&store, updated));
            assert_eq!(trust_first_host_key(&store, updated, fingerprint).await, Err(REVIEW));
            assert_eq!(records.list().unwrap(), vec![record]);
        }
        assert_eq!(replacement.authentications.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn stale_direct_selections_cannot_authorize_routes_or_personal_inventory() {
        let peer = Peer::start().await;
        let (_dir, store, host) = fixture(peer.port);
        let target = target(&host);
        let id = Uuid::parse_str(&target.login.id).unwrap();
        let route = Repository::<Route>::new(&store)
            .create(RouteChange {
                name: Some("proxy".into()),
                kind: Some(RouteKind::Command { command: "never-run".into() }),
            })
            .unwrap();
        let profiles = Repository::<AccessProfile>::new(&store);
        let fingerprint = &peer.key.fingerprint;
        let set_route = |choice| {
            profiles
                .update(id, AccessProfileChange { route: Some(choice), ..Default::default() })
                .unwrap();
        };
        set_route(RouteChoice::Route(route.meta.id));
        assert_eq!(trust_first_host_key(&store, target, fingerprint).await, Err(DIRECT_ONLY));
        set_route(RouteChoice::Direct);
        assert!(can_enroll(&store, target));
        crate::personal_server::tests::fixture_profile(&store, "https://personal.example", true);
        assert_eq!(trust_first_host_key(&store, target, fingerprint).await, Err(DIRECT_ONLY));
        assert!(Repository::<TrustRecord>::new(&store).list().unwrap().is_empty());
    }
}
