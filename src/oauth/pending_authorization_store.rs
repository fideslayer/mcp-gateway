use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
    time::{Duration, Instant},
};

/// What the gateway must remember about one client authorization request.
#[derive(Clone)]
pub struct PendingAuthorization {
    pub client_redirect_uri: String,
    pub client_state: Option<String>,
}

pub const MAX_PENDING_AUTHORIZATIONS: usize = 10_000;

// shortcut: pending state lives in this process, so it needs max_instances_per_service = 1 (infra cloud-run/variables.tf); upgrade: carry the client redirect in an HMAC-signed state with the hmac crate.
/// In-memory gateway state -> pending authorization. Entries expire and are single use.
#[derive(Clone)]
pub struct PendingAuthorizationStore {
    entries: Arc<Mutex<HashMap<String, (PendingAuthorization, Instant)>>>,
    ttl: Duration,
}

impl Default for PendingAuthorizationStore {
    fn default() -> Self {
        Self::with_ttl(Duration::from_secs(600))
    }
}

impl PendingAuthorizationStore {
    pub(crate) fn with_ttl(ttl: Duration) -> Self {
        Self {
            entries: Arc::default(),
            ttl,
        }
    }

    /// False when the store is full of live entries; nothing is inserted then.
    pub fn insert(&self, gateway_state: String, pending: PendingAuthorization) -> bool {
        self.insert_at(gateway_state, pending, Instant::now())
    }

    pub fn take(&self, gateway_state: &str) -> Option<PendingAuthorization> {
        self.take_at(gateway_state, Instant::now())
    }

    pub(super) fn insert_at(
        &self,
        gateway_state: String,
        pending: PendingAuthorization,
        now: Instant,
    ) -> bool {
        let mut entries = self.lock();
        entries.retain(|_, (_, created)| now.duration_since(*created) < self.ttl);
        if entries.len() >= MAX_PENDING_AUTHORIZATIONS {
            return false;
        }
        entries.insert(gateway_state, (pending, now));
        true
    }

    pub(super) fn take_at(
        &self,
        gateway_state: &str,
        now: Instant,
    ) -> Option<PendingAuthorization> {
        let (pending, created) = self.lock().remove(gateway_state)?;
        (now.duration_since(created) < self.ttl).then_some(pending)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, (PendingAuthorization, Instant)>> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
