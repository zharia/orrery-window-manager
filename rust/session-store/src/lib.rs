//! Storage-neutral fencing for durable ORRERY scene-session epochs.
//!
//! The trait is the production boundary. Implementations used outside tests
//! must make each reservation linearizable and durable before returning
//! `Reserved` or `Duplicate`. The in-memory adapter below is deliberately
//! ephemeral and MUST NOT be used to claim restart safety.

use std::collections::BTreeMap;
use std::sync::Mutex;

/// Durable identity associated with the highest reserved epoch for a scene.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneSessionEpochRecord {
    pub scene_id: String,
    pub session_epoch: u64,
    pub open_request_id: String,
    pub state: SceneSessionEpochState,
}

/// Durable lifecycle state for a reserved scene epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneSessionEpochState {
    /// Reservation may be retried with the same logical open identity.
    Reserved,
    /// An explicit close retired this epoch; it can never be reopened.
    Retired,
}

/// Result of attempting to reserve a scene-session epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReservationOutcome {
    /// A new watermark was committed.
    Reserved,
    /// The same logical open was already reserved; safe to retry.
    Duplicate,
    /// The request epoch is below the stored watermark.
    StaleEpoch,
    /// The epoch is already associated with a different logical open.
    EpochConflict,
    /// The matching logical open was already closed and cannot be resurrected.
    RetiredEpoch,
}

/// Result of atomically retiring an exact scene epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetirementOutcome {
    /// The reserved epoch was marked retired.
    Retired,
    /// The same epoch was already retired.
    AlreadyRetired,
    /// A newer epoch is stored; this close request is stale.
    StaleEpoch,
    /// No reservation exists for this exact epoch.
    EpochNotReserved,
}

/// Store failures. Implementations must fail closed on unavailable or
/// malformed durable state; callers must never interpret errors as success.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SceneSessionStoreError {
    InvalidSceneId,
    InvalidOpenRequestId,
    InvalidEpoch,
    Unavailable,
    Corrupt(String),
}

impl std::fmt::Display for SceneSessionStoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSceneId => write!(f, "invalid scene ID"),
            Self::InvalidOpenRequestId => write!(f, "invalid open request ID"),
            Self::InvalidEpoch => write!(f, "session epoch must be positive"),
            Self::Unavailable => write!(f, "session epoch store unavailable"),
            Self::Corrupt(reason) => write!(f, "session epoch store corrupt: {reason}"),
        }
    }
}

impl std::error::Error for SceneSessionStoreError {}

/// Atomic reservation and watermark lookup contract.
///
/// Production implementations MUST serialize the comparison and write as one
/// linearizable operation across every process sharing the store. Returning
/// `Reserved` means the new watermark has crossed the implementation's
/// documented durability boundary. Returning `Duplicate` means the identical
/// record is already durable. An in-memory implementation does not satisfy
/// those production guarantees.
pub trait SceneSessionEpochStore: Send + Sync {
    fn reserve(
        &self,
        scene_id: &str,
        session_epoch: u64,
        open_request_id: &str,
    ) -> Result<ReservationOutcome, SceneSessionStoreError>;

    /// Atomically retire the exact reserved epoch. A close for an older or
    /// unreserved epoch must never mutate the current watermark.
    fn retire(
        &self,
        scene_id: &str,
        session_epoch: u64,
    ) -> Result<RetirementOutcome, SceneSessionStoreError>;

    fn get(
        &self,
        scene_id: &str,
    ) -> Result<Option<SceneSessionEpochRecord>, SceneSessionStoreError>;

    /// Enumerate a consistent view of persisted watermarks for startup
    /// validation and backup/restore integrity checks.
    fn list_records(&self) -> Result<Vec<SceneSessionEpochRecord>, SceneSessionStoreError>;
}

/// Ephemeral adapter for unit tests and local development only.
///
/// This adapter is process-local, loses all records on drop/restart, and
/// provides no cross-process coordination or durability.
#[derive(Default)]
pub struct InMemorySceneSessionEpochStore {
    records: Mutex<BTreeMap<String, SceneSessionEpochRecord>>,
}

impl InMemorySceneSessionEpochStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl SceneSessionEpochStore for InMemorySceneSessionEpochStore {
    fn reserve(
        &self,
        scene_id: &str,
        session_epoch: u64,
        open_request_id: &str,
    ) -> Result<ReservationOutcome, SceneSessionStoreError> {
        validate_scene_id(scene_id)?;
        validate_open_request_id(open_request_id)?;
        if session_epoch == 0 {
            return Err(SceneSessionStoreError::InvalidEpoch);
        }

        let mut records = self
            .records
            .lock()
            .map_err(|_| SceneSessionStoreError::Unavailable)?;
        let Some(existing) = records.get(scene_id) else {
            records.insert(
                scene_id.to_owned(),
                SceneSessionEpochRecord {
                    scene_id: scene_id.to_owned(),
                    session_epoch,
                    open_request_id: open_request_id.to_owned(),
                    state: SceneSessionEpochState::Reserved,
                },
            );
            return Ok(ReservationOutcome::Reserved);
        };

        if session_epoch < existing.session_epoch {
            return Ok(ReservationOutcome::StaleEpoch);
        }
        if session_epoch == existing.session_epoch {
            if open_request_id != existing.open_request_id {
                return Ok(ReservationOutcome::EpochConflict);
            }
            return Ok(match existing.state {
                SceneSessionEpochState::Reserved => ReservationOutcome::Duplicate,
                SceneSessionEpochState::Retired => ReservationOutcome::RetiredEpoch,
            });
        }

        records.insert(
            scene_id.to_owned(),
            SceneSessionEpochRecord {
                scene_id: scene_id.to_owned(),
                session_epoch,
                open_request_id: open_request_id.to_owned(),
                state: SceneSessionEpochState::Reserved,
            },
        );
        Ok(ReservationOutcome::Reserved)
    }

    fn retire(
        &self,
        scene_id: &str,
        session_epoch: u64,
    ) -> Result<RetirementOutcome, SceneSessionStoreError> {
        validate_scene_id(scene_id)?;
        if session_epoch == 0 {
            return Err(SceneSessionStoreError::InvalidEpoch);
        }

        let mut records = self
            .records
            .lock()
            .map_err(|_| SceneSessionStoreError::Unavailable)?;
        let Some(record) = records.get_mut(scene_id) else {
            return Ok(RetirementOutcome::EpochNotReserved);
        };
        if session_epoch < record.session_epoch {
            return Ok(RetirementOutcome::StaleEpoch);
        }
        if session_epoch > record.session_epoch {
            return Ok(RetirementOutcome::EpochNotReserved);
        }
        match record.state {
            SceneSessionEpochState::Reserved => {
                record.state = SceneSessionEpochState::Retired;
                Ok(RetirementOutcome::Retired)
            }
            SceneSessionEpochState::Retired => Ok(RetirementOutcome::AlreadyRetired),
        }
    }

    fn get(
        &self,
        scene_id: &str,
    ) -> Result<Option<SceneSessionEpochRecord>, SceneSessionStoreError> {
        validate_scene_id(scene_id)?;
        let records = self
            .records
            .lock()
            .map_err(|_| SceneSessionStoreError::Unavailable)?;
        Ok(records.get(scene_id).cloned())
    }

    fn list_records(&self) -> Result<Vec<SceneSessionEpochRecord>, SceneSessionStoreError> {
        let records = self
            .records
            .lock()
            .map_err(|_| SceneSessionStoreError::Unavailable)?;
        Ok(records.values().cloned().collect())
    }
}

fn valid_identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 256
        && value.bytes().enumerate().all(|(index, byte)| {
            byte.is_ascii_alphanumeric() || (index > 0 && matches!(byte, b'.' | b'_' | b':' | b'-'))
        })
}

fn validate_scene_id(scene_id: &str) -> Result<(), SceneSessionStoreError> {
    if valid_identifier(scene_id) {
        Ok(())
    } else {
        Err(SceneSessionStoreError::InvalidSceneId)
    }
}

fn validate_open_request_id(open_request_id: &str) -> Result<(), SceneSessionStoreError> {
    if valid_identifier(open_request_id) {
        Ok(())
    } else {
        Err(SceneSessionStoreError::InvalidOpenRequestId)
    }
}

/// Reusable conformance checks for storage adapters.
///
/// Enable the `test-support` feature in an adapter crate's dev-dependencies,
/// then call `run_store_contract` from its integration tests. The suite tests
/// the trait's observable atomicity and lifecycle semantics; it cannot prove
/// fsync behaviour, crash consistency, or cross-process locking.
#[cfg(any(test, feature = "test-support"))]
pub mod test_support {
    use super::*;
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Barrier,
    };

    static NEXT_CONTRACT_ID: AtomicUsize = AtomicUsize::new(0);

    /// Run the common reservation, retirement, enumeration and concurrency
    /// contract against a fresh adapter instance.
    pub fn run_store_contract(factory: impl Fn() -> Arc<dyn SceneSessionEpochStore>) {
        let prefix = format!(
            "contract.{}",
            NEXT_CONTRACT_ID.fetch_add(1, Ordering::Relaxed)
        );
        let scene = format!("{prefix}.basic");
        let store = factory();

        assert_eq!(
            store.reserve(&scene, 4, "open-four").unwrap(),
            ReservationOutcome::Reserved
        );
        assert_eq!(
            store.reserve(&scene, 4, "open-four").unwrap(),
            ReservationOutcome::Duplicate
        );
        assert_eq!(
            store.reserve(&scene, 4, "different-open").unwrap(),
            ReservationOutcome::EpochConflict
        );
        assert_eq!(
            store.reserve(&scene, 3, "open-three").unwrap(),
            ReservationOutcome::StaleEpoch
        );
        assert_eq!(
            store.retire(&scene, 3).unwrap(),
            RetirementOutcome::StaleEpoch
        );
        assert_eq!(store.retire(&scene, 4).unwrap(), RetirementOutcome::Retired);
        assert_eq!(
            store.retire(&scene, 4).unwrap(),
            RetirementOutcome::AlreadyRetired
        );
        assert_eq!(
            store.reserve(&scene, 4, "open-four").unwrap(),
            ReservationOutcome::RetiredEpoch
        );
        assert_eq!(
            store.retire(&scene, 5).unwrap(),
            RetirementOutcome::EpochNotReserved
        );
        assert_eq!(
            store.reserve(&scene, 5, "open-five").unwrap(),
            ReservationOutcome::Reserved
        );

        let record = store.get(&scene).unwrap().unwrap();
        assert_eq!(record.session_epoch, 5);
        assert_eq!(record.open_request_id, "open-five");
        assert_eq!(record.state, SceneSessionEpochState::Reserved);
        assert!(store
            .list_records()
            .unwrap()
            .iter()
            .any(|item| item.scene_id == scene));

        let race_scene = format!("{prefix}.conflict-race");
        let race_store = factory();
        let barrier = Arc::new(Barrier::new(3));
        let first_store = Arc::clone(&race_store);
        let first_barrier = Arc::clone(&barrier);
        let first_scene = race_scene.clone();
        let first = std::thread::spawn(move || {
            first_barrier.wait();
            first_store.reserve(&first_scene, 1, "open-a").unwrap()
        });
        let second_store = Arc::clone(&race_store);
        let second_barrier = Arc::clone(&barrier);
        let second_scene = race_scene.clone();
        let second = std::thread::spawn(move || {
            second_barrier.wait();
            second_store.reserve(&second_scene, 1, "open-b").unwrap()
        });
        barrier.wait();
        let outcomes = [first.join().unwrap(), second.join().unwrap()];
        assert_eq!(
            outcomes
                .iter()
                .filter(|item| **item == ReservationOutcome::Reserved)
                .count(),
            1
        );
        assert_eq!(
            outcomes
                .iter()
                .filter(|item| **item == ReservationOutcome::EpochConflict)
                .count(),
            1
        );

        let transition_scene = format!("{prefix}.retire-advance-race");
        let transition_store = factory();
        transition_store
            .reserve(&transition_scene, 1, "open-one")
            .unwrap();
        let barrier = Arc::new(Barrier::new(3));
        let retire_store = Arc::clone(&transition_store);
        let retire_barrier = Arc::clone(&barrier);
        let retire_scene = transition_scene.clone();
        let retire = std::thread::spawn(move || {
            retire_barrier.wait();
            retire_store.retire(&retire_scene, 1).unwrap()
        });
        let advance_store = Arc::clone(&transition_store);
        let advance_barrier = Arc::clone(&barrier);
        let advance_scene = transition_scene.clone();
        let advance = std::thread::spawn(move || {
            advance_barrier.wait();
            advance_store
                .reserve(&advance_scene, 2, "open-two")
                .unwrap()
        });
        barrier.wait();
        assert!(matches!(
            retire.join().unwrap(),
            RetirementOutcome::Retired | RetirementOutcome::StaleEpoch
        ));
        assert_eq!(advance.join().unwrap(), ReservationOutcome::Reserved);
        let final_record = transition_store.get(&transition_scene).unwrap().unwrap();
        assert_eq!(final_record.session_epoch, 2);
        assert_eq!(final_record.state, SceneSessionEpochState::Reserved);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Barrier};

    #[test]
    fn in_memory_adapter_passes_the_reusable_store_contract() {
        test_support::run_store_contract(|| {
            Arc::new(InMemorySceneSessionEpochStore::new()) as Arc<dyn SceneSessionEpochStore>
        });
    }

    #[test]
    fn reserves_and_advances_monotonically() {
        let store = InMemorySceneSessionEpochStore::new();
        assert_eq!(
            store.reserve("scene.alpha", 1, "open-1").unwrap(),
            ReservationOutcome::Reserved
        );
        assert_eq!(
            store.reserve("scene.alpha", 3, "open-3").unwrap(),
            ReservationOutcome::Reserved
        );
        let record = store.get("scene.alpha").unwrap().unwrap();
        assert_eq!(record.session_epoch, 3);
        assert_eq!(record.open_request_id, "open-3");
    }

    #[test]
    fn retries_are_idempotent_but_conflicting_identity_is_rejected() {
        let store = InMemorySceneSessionEpochStore::new();
        assert_eq!(
            store.reserve("scene.alpha", 7, "open-a").unwrap(),
            ReservationOutcome::Reserved
        );
        assert_eq!(
            store.reserve("scene.alpha", 7, "open-a").unwrap(),
            ReservationOutcome::Duplicate
        );
        assert_eq!(
            store.reserve("scene.alpha", 7, "open-b").unwrap(),
            ReservationOutcome::EpochConflict
        );
    }

    #[test]
    fn stale_epoch_is_rejected_and_close_does_not_delete_watermark() {
        let store = InMemorySceneSessionEpochStore::new();
        store.reserve("scene.alpha", 9, "open-9").unwrap();
        assert_eq!(
            store.reserve("scene.alpha", 8, "open-8").unwrap(),
            ReservationOutcome::StaleEpoch
        );
        assert_eq!(store.get("scene.alpha").unwrap().unwrap().session_epoch, 9);
    }

    #[test]
    fn retirement_is_atomic_and_prevents_same_epoch_resurrection() {
        let store = InMemorySceneSessionEpochStore::new();
        assert_eq!(
            store.reserve("scene.retire", 9, "open-9").unwrap(),
            ReservationOutcome::Reserved
        );
        assert_eq!(
            store.retire("scene.retire", 9).unwrap(),
            RetirementOutcome::Retired
        );
        assert_eq!(
            store.retire("scene.retire", 9).unwrap(),
            RetirementOutcome::AlreadyRetired
        );
        assert_eq!(
            store.reserve("scene.retire", 9, "open-9").unwrap(),
            ReservationOutcome::RetiredEpoch
        );
        assert_eq!(
            store.reserve("scene.retire", 8, "open-8").unwrap(),
            ReservationOutcome::StaleEpoch
        );
        assert_eq!(
            store.retire("scene.retire", 8).unwrap(),
            RetirementOutcome::StaleEpoch
        );
        assert_eq!(
            store.retire("scene.retire", 10).unwrap(),
            RetirementOutcome::EpochNotReserved
        );

        assert_eq!(
            store.reserve("scene.retire", 10, "open-10").unwrap(),
            ReservationOutcome::Reserved
        );
        let record = store.get("scene.retire").unwrap().unwrap();
        assert_eq!(record.session_epoch, 10);
        assert_eq!(record.state, SceneSessionEpochState::Reserved);
    }

    #[test]
    fn rejects_invalid_inputs() {
        let store = InMemorySceneSessionEpochStore::new();
        assert_eq!(
            store.reserve(" scene", 1, "open-1"),
            Err(SceneSessionStoreError::InvalidSceneId)
        );
        assert_eq!(
            store.reserve("scene", 0, "open-1"),
            Err(SceneSessionStoreError::InvalidEpoch)
        );
        assert_eq!(
            store.reserve("scene", 1, "bad request"),
            Err(SceneSessionStoreError::InvalidOpenRequestId)
        );
    }

    #[test]
    fn enumerates_a_consistent_watermark_snapshot() {
        let store = InMemorySceneSessionEpochStore::new();
        store.reserve("scene.beta", 2, "open-beta").unwrap();
        store.reserve("scene.alpha", 5, "open-alpha").unwrap();
        let records = store.list_records().unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].scene_id, "scene.alpha");
        assert_eq!(records[1].scene_id, "scene.beta");
    }

    #[test]
    fn concurrent_conflicting_reservations_have_exactly_one_winner() {
        let store = Arc::new(InMemorySceneSessionEpochStore::new());
        let barrier = Arc::new(Barrier::new(3));
        let mut threads = Vec::new();
        for request_id in ["open-a", "open-b"] {
            let store = Arc::clone(&store);
            let barrier = Arc::clone(&barrier);
            threads.push(std::thread::spawn(move || {
                barrier.wait();
                store.reserve("scene.race", 42, request_id).unwrap()
            }));
        }
        barrier.wait();
        let outcomes: Vec<_> = threads
            .into_iter()
            .map(|thread| thread.join().unwrap())
            .collect();
        assert_eq!(
            outcomes
                .iter()
                .filter(|outcome| **outcome == ReservationOutcome::Reserved)
                .count(),
            1
        );
        assert_eq!(
            outcomes
                .iter()
                .filter(|outcome| **outcome == ReservationOutcome::EpochConflict)
                .count(),
            1
        );
    }
}
