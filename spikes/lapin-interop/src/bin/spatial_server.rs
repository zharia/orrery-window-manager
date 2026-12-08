use async_rs::traits::Executor;
use futures_lite::{future::poll_once, StreamExt};
use lapin::{
    options::{
        BasicAckOptions, BasicConsumeOptions, BasicPublishOptions, BasicQosOptions,
        BasicRejectOptions, ConfirmSelectOptions, QueueDeclareOptions,
    },
    types::FieldTable,
    BasicProperties, Connection, ConnectionProperties,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    error::Error,
    sync::{mpsc::Receiver, Arc, Mutex},
};
use orrery_session_store::{
    InMemorySceneSessionEpochStore, ReservationOutcome, RetirementOutcome,
    SceneSessionEpochStore,
};

#[allow(dead_code)]
#[path = "../../../../rust/compositor/src/spatial.rs"]
mod spatial;

const REQUEST_QUEUE: &str = "orrery.spatial.requests";
const MESSAGE_TYPE: &str = "spatial.index.build";
const OPEN_TYPE: &str = "spatial.scene.open";
const CLOSE_TYPE: &str = "spatial.scene.close";
const RESPONSE_TYPE: &str = "spatial.index.build.result";
const PROTOCOL_VERSION: u16 = 2;
const SESSION_CONTROL_PROTOCOL_VERSION: u16 = 3;
const MAX_REQUEST_BYTES: usize = 64 * 1024 * 1024;
const MAX_SCENE_WORKERS: usize = 8;
const SCENE_QUEUE_CAPACITY: usize = 4;
// One active build plus the worker's bounded queue; no unbounded completion tasks.
const MAX_PENDING_BUILDS_PER_SCENE: usize = SCENE_QUEUE_CAPACITY + 1;
const MAX_IN_FLIGHT_DELIVERIES: usize = 8;

fn payload_is_too_large(length: usize) -> bool {
    length > MAX_REQUEST_BYTES
}

fn pending_build_limit_reached(pending_count: usize) -> bool {
    pending_count >= MAX_PENDING_BUILDS_PER_SCENE
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SpatialIndexBuildWireRequest {
    message_type: String,
    protocol_version: u16,
    scene_id: String,
    session_epoch: u64,
    scene_revision: u64,
    index_generation: u64,
    records: Vec<SpatialIndexBuildWireRecord>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SpatialSceneSessionWireRequest {
    message_type: String,
    protocol_version: u16,
    scene_id: String,
    session_epoch: u64,
    #[serde(default)]
    open_request_id: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SpatialSceneSessionResponse {
    message_type: &'static str,
    protocol_version: u16,
    scene_id: String,
    session_epoch: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    open_request_id: Option<String>,
    status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    error_code: Option<&'static str>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SpatialIndexBuildWireRecord {
    entity_id: String,
    min: [f64; 3],
    max: [f64; 3],
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SpatialIndexBuildResponse {
    message_type: &'static str,
    protocol_version: u16,
    scene_id: String,
    session_epoch: u64,
    scene_revision: u64,
    index_generation: u64,
    status: &'static str,
    entity_count: usize,
    node_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    error_code: Option<&'static str>,
}

struct SceneWorkerRegistry {
    state: Mutex<SceneWorkerRegistryState>,
    epoch_store: Arc<dyn SceneSessionEpochStore>,
    max_scenes: usize,
    queue_capacity: usize,
    max_tracked_scenes: usize,
    #[cfg(test)]
    worker_gate: Option<spatial::SpatialBuildGate>,
}

#[derive(Default)]
struct SceneWorkerRegistryState {
    workers: HashMap<String, spatial::SpatialBvhBuildWorker>,
    active_sessions: HashMap<String, u64>,
    last_epochs: HashMap<String, u64>,
    closing: HashSet<String>,

}

impl SceneWorkerRegistry {
    fn new(max_scenes: usize, queue_capacity: usize) -> Result<Self, &'static str> {
        if max_scenes == 0 || queue_capacity == 0 {
            return Err("worker registry limits must be non-zero");
        }
        Self::new_with_store(
            max_scenes,
            queue_capacity,
            Arc::new(InMemorySceneSessionEpochStore::new()),
        )
    }

    fn new_with_store(
        max_scenes: usize,
        queue_capacity: usize,
        epoch_store: Arc<dyn SceneSessionEpochStore>,
    ) -> Result<Self, &'static str> {
        if max_scenes == 0 || queue_capacity == 0 {
            return Err("worker registry limits must be non-zero");
        }
        Ok(Self {
            state: Mutex::new(SceneWorkerRegistryState::default()),
            epoch_store,
            max_scenes,
            queue_capacity,
            max_tracked_scenes: max_scenes.saturating_mul(128),
            #[cfg(test)]
            worker_gate: None,
        })
    }

    #[cfg(test)]
    fn new_with_gate(
        max_scenes: usize,
        queue_capacity: usize,
        gate: spatial::SpatialBuildGate,
    ) -> Result<Self, &'static str> {
        let mut registry = Self::new(max_scenes, queue_capacity)?;
        registry.worker_gate = Some(gate);
        Ok(registry)
    }

    fn open(&self, scene_id: &str, session_epoch: u64) -> Result<(), &'static str> {
        self.open_with_request(scene_id, session_epoch, &format!("legacy-open-{session_epoch}"))
    }

    fn open_with_request(
        &self,
        scene_id: &str,
        session_epoch: u64,
        open_request_id: &str,
    ) -> Result<(), &'static str> {
        if !valid_scene_id(scene_id) {
            return Err("invalid_scene_id");
        }
        if !valid_session_epoch(session_epoch) {
            return Err("invalid_session_epoch");
        }
        if !valid_stable_id(open_request_id) {
            return Err("invalid_open_request_id");
        }
        let mut state = self.state.lock().map_err(|_| "worker_registry_poisoned")?;
        if state.closing.contains(scene_id) {
            return Err("scene_closing");
        }
        if let Some(active) = state.active_sessions.get(scene_id) {
            if *active != session_epoch {
                return Err(if session_epoch < *active {
                    "stale_session_epoch"
                } else {
                    "scene_already_open"
                });
            }
        } else {
            // A closed epoch cannot be reopened within the same registry
            // lifetime. After process restart this volatile lifecycle marker
            // is absent, so the durable request identity can safely recover
            // an open whose acknowledgement may have been lost.
            if state
                .last_epochs
                .get(scene_id)
                .is_some_and(|last_epoch| session_epoch <= *last_epoch)
            {
                return Err("stale_session_epoch");
            }
            if state.active_sessions.len() >= self.max_scenes {
                return Err("scene_capacity_reached");
            }
            if !state.last_epochs.contains_key(scene_id)
                && state.last_epochs.len() >= self.max_tracked_scenes
            {
                return Err("scene_history_capacity_reached");
            }
        }

        // Reserve before activating the session. The registry lock prevents a
        // competing local open from passing this boundary; the store itself
        // must provide cross-process atomicity and durability in production.
        let outcome = self.epoch_store.reserve(scene_id, session_epoch, open_request_id)
            .map_err(|_| "session_store_unavailable")?;
        match outcome {
            ReservationOutcome::Reserved | ReservationOutcome::Duplicate => {}
            ReservationOutcome::StaleEpoch | ReservationOutcome::RetiredEpoch => {
                return Err("stale_session_epoch");
            }
            ReservationOutcome::EpochConflict => return Err("session_epoch_conflict"),
        }
        state.last_epochs.insert(scene_id.to_owned(), session_epoch);
        state.active_sessions.insert(scene_id.to_owned(), session_epoch);
        Ok(())
    }

    fn submit(
        &self,
        request: spatial::SpatialSceneIndexBuildRequest,
        session_epoch: u64,
    ) -> Result<Receiver<Result<std::sync::Arc<spatial::SpatialBvhSnapshot>, spatial::SpatialBvhBuildError>>, &'static str> {
        let scene_id = request.scene_id().to_owned();
        let mut state = self.state.lock().map_err(|_| "worker_registry_poisoned")?;
        match state.active_sessions.get(&scene_id) {
            Some(active) if *active == session_epoch => {}
            Some(_) => return Err("stale_session_epoch"),
            None => return Err("scene_not_open"),
        }
        if state.closing.contains(&scene_id) {
            return Err("scene_closing");
        }
        if !state.workers.contains_key(&scene_id) {
            if state.workers.len() >= self.max_scenes {
                return Err("scene_capacity_reached");
            }
            let worker = {
                #[cfg(test)]
                {
                    match &self.worker_gate {
                        Some(gate) => spatial::SpatialBvhBuildWorker::new_with_gate(
                            self.queue_capacity,
                            Arc::clone(gate),
                        ),
                        None => spatial::SpatialBvhBuildWorker::new(self.queue_capacity),
                    }
                }
                #[cfg(not(test))]
                {
                    spatial::SpatialBvhBuildWorker::new(self.queue_capacity)
                }
            }
            .map_err(|_| "worker_start_failed")?;
            state.workers.insert(scene_id.clone(), worker);
        }
        state.workers.get(&scene_id)
            .expect("worker inserted or already present")
            .submit_request(request)
            .map_err(|error| match error {
                spatial::SpatialBvhBuildError::QueueFull => "worker_busy",
                _ => "worker_unavailable",
            })
    }

    /// Close the exact active session, retire its epoch and drain accepted work.
    fn close(&self, scene_id: &str, session_epoch: u64) -> Result<(), &'static str> {
        if !valid_scene_id(scene_id) {
            return Err("invalid_scene_id");
        }
        if !valid_session_epoch(session_epoch) {
            return Err("invalid_session_epoch");
        }
        let worker = {
            let mut state = self.state.lock().map_err(|_| "worker_registry_poisoned")?;
            if state.closing.contains(scene_id) {
                return Err("scene_closing");
            }
            match state.active_sessions.get(scene_id) {
                Some(active) if *active == session_epoch => {}
                Some(_) => return Err("stale_session_epoch"),
                None => return Err("scene_not_open"),
            }
            match self
                .epoch_store
                .retire(scene_id, session_epoch)
                .map_err(|_| "session_store_unavailable")?
            {
                RetirementOutcome::Retired | RetirementOutcome::AlreadyRetired => {}
                RetirementOutcome::StaleEpoch => return Err("stale_session_epoch"),
                RetirementOutcome::EpochNotReserved => return Err("scene_not_open"),
            }
            state.closing.insert(scene_id.to_owned());
            state.active_sessions.remove(scene_id);
            state.workers.remove(scene_id)
        };

        // Worker destruction closes its sender and joins the thread after it
        // drains accepted builds. New opens are refused while this join runs.
        drop(worker);

        let mut state = self.state.lock().map_err(|_| "worker_registry_poisoned")?;
        state.closing.remove(scene_id);
        Ok(())
    }

    #[cfg(test)]
    fn scene_count(&self) -> usize {
        self.state.lock().expect("registry lock").workers.len()
    }
}

fn valid_stable_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 256
        && value.trim() == value
        && value.as_bytes()[0].is_ascii_alphanumeric()
        && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"._:-".contains(&byte))
}

fn valid_scene_id(value: &str) -> bool {
    valid_stable_id(value)
}

fn valid_session_epoch(value: u64) -> bool {
    value > 0
}

fn error_code(error: &spatial::SpatialIndexError) -> &'static str {
    match error {
        spatial::SpatialIndexError::DuplicateEntityId => "duplicate_entity_id",
        spatial::SpatialIndexError::InvalidBuildRequestBounds => "invalid_bounds",
        spatial::SpatialIndexError::BuildRequestTooLarge => "request_too_large",
        spatial::SpatialIndexError::InvalidIndexGeneration => "invalid_generation",
        spatial::SpatialIndexError::InvalidSceneId
        | spatial::SpatialIndexError::EmptySceneId
        | spatial::SpatialIndexError::SceneIdTooLong => "invalid_scene_id",
        spatial::SpatialIndexError::InvalidEntityId
        | spatial::SpatialIndexError::EmptyEntityId
        | spatial::SpatialIndexError::EntityIdTooLong => "invalid_entity_id",
    }
}

fn build_error_code(error: &spatial::SpatialBvhBuildError) -> &'static str {
    match error {
        spatial::SpatialBvhBuildError::QueueFull => "worker_busy",
        spatial::SpatialBvhBuildError::WorkerStopped
        | spatial::SpatialBvhBuildError::InvalidQueueCapacity => "worker_unavailable",
        spatial::SpatialBvhBuildError::InvalidSnapshot(error) => error_code(error),
        spatial::SpatialBvhBuildError::Publication(
            spatial::SpatialSnapshotPublishError::NonIncreasingGeneration,
        ) => "non_increasing_generation",
        spatial::SpatialBvhBuildError::Publication(
            spatial::SpatialSnapshotPublishError::SceneIdentityMismatch,
        ) => "scene_identity_mismatch",
        spatial::SpatialBvhBuildError::Publication(
            spatial::SpatialSnapshotPublishError::RegressedSceneRevision,
        ) => "regressed_scene_revision",
        spatial::SpatialBvhBuildError::Publication(
            spatial::SpatialSnapshotPublishError::Poisoned,
        ) => "publisher_poisoned",
    }
}

struct PendingBuildDelivery {
    delivery: lapin::message::Delivery,
    scene_id: String,
    session_epoch: u64,
    scene_revision: u64,
    index_generation: u64,
    entity_count: usize,
    completion: Receiver<Result<Arc<spatial::SpatialBvhSnapshot>, spatial::SpatialBvhBuildError>>,
}

enum PreparedBuildDelivery {
    Pending(PendingBuildDelivery),
    Rejected(lapin::message::Delivery, SpatialIndexBuildResponse),
    Unhandled(lapin::message::Delivery),
}

/// Admit a valid build synchronously, in broker delivery order. The caller
/// retains the delivery until its result is published and broker-confirmed.
fn prepare_build_delivery(
    workers: &SceneWorkerRegistry,
    delivery: lapin::message::Delivery,
    pending_count: usize,
) -> PreparedBuildDelivery {
    if delivery.properties.reply_to().is_none()
        || delivery.properties.correlation_id().is_none()
        || payload_is_too_large(delivery.data.len())
    {
        return PreparedBuildDelivery::Unhandled(delivery);
    }
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&delivery.data) else {
        return PreparedBuildDelivery::Unhandled(delivery);
    };
    if value.get("messageType").and_then(serde_json::Value::as_str) != Some(MESSAGE_TYPE) {
        return PreparedBuildDelivery::Unhandled(delivery);
    }
    let Ok(wire) = serde_json::from_value::<SpatialIndexBuildWireRequest>(value) else {
        return PreparedBuildDelivery::Unhandled(delivery);
    };

    let scene_id = wire.scene_id.clone();
    let session_epoch = wire.session_epoch;
    let scene_revision = wire.scene_revision;
    let index_generation = wire.index_generation;
    if wire.protocol_version != PROTOCOL_VERSION
        || wire.records.len() > spatial::SpatialSceneIndexBuildRequest::MAX_RECORDS
        || !valid_session_epoch(session_epoch)
    {
        return PreparedBuildDelivery::Unhandled(delivery);
    }
    let entity_count = wire.records.len();
    let records = wire.records.into_iter().map(|record| spatial::SpatialSceneIndexBuildRecord {
        entity_id: record.entity_id,
        min: record.min,
        max: record.max,
    }).collect();
    let request = match spatial::SpatialSceneIndexBuildRequest::new(
        scene_id.clone(), scene_revision, index_generation, records,
    ) {
        Ok(request) => request,
        Err(_) => return PreparedBuildDelivery::Unhandled(delivery),
    };

    if pending_build_limit_reached(pending_count) {
        return PreparedBuildDelivery::Rejected(
            delivery,
            rejected_response(scene_id, session_epoch, scene_revision, index_generation, "worker_busy"),
        );
    }

    match workers.submit(request, session_epoch) {
        Ok(completion) => PreparedBuildDelivery::Pending(PendingBuildDelivery {
            delivery,
            scene_id,
            session_epoch,
            scene_revision,
            index_generation,
            entity_count,
            completion,
        }),
        Err(code) => PreparedBuildDelivery::Rejected(
            delivery,
            rejected_response(scene_id, session_epoch, scene_revision, index_generation, code),
        ),
    }
}

fn rejected_response(
    scene_id: String,
    session_epoch: u64,
    scene_revision: u64,
    index_generation: u64,
    code: &'static str,
) -> SpatialIndexBuildResponse {
    SpatialIndexBuildResponse {
        message_type: RESPONSE_TYPE,
        protocol_version: PROTOCOL_VERSION,
        scene_id,
        session_epoch,
        scene_revision,
        index_generation,
        status: "rejected",
        entity_count: 0,
        node_count: 0,
        error_code: Some(code),
    }
}

fn session_response(
    message_type: &'static str,
    scene_id: String,
    session_epoch: u64,
    open_request_id: Option<String>,
    status: &'static str,
    error_code: Option<&'static str>,
) -> SpatialSceneSessionResponse {
    SpatialSceneSessionResponse {
        message_type,
        protocol_version: SESSION_CONTROL_PROTOCOL_VERSION,
        scene_id,
        session_epoch,
        open_request_id,
        status,
        error_code,
    }
}

async fn build_response(
    runtime: &async_rs::TokioRuntime,
    workers: &SceneWorkerRegistry,
    wire: SpatialIndexBuildWireRequest,
) -> Result<SpatialIndexBuildResponse, Box<dyn Error + Send + Sync>> {
    let scene_id = wire.scene_id.clone();
    let session_epoch = wire.session_epoch.clone();
    let scene_revision = wire.scene_revision;
    let index_generation = wire.index_generation;

    if wire.message_type != MESSAGE_TYPE || wire.protocol_version != PROTOCOL_VERSION {
        return Ok(rejected_response(scene_id, session_epoch, scene_revision, index_generation, "unsupported_protocol"));
    }
    if wire.records.len() > spatial::SpatialSceneIndexBuildRequest::MAX_RECORDS {
        return Ok(rejected_response(scene_id, session_epoch, scene_revision, index_generation, "request_too_large"));
    }
    if !valid_session_epoch(session_epoch) {
        return Ok(rejected_response(scene_id, session_epoch, scene_revision, index_generation, "invalid_session_epoch"));
    }

    let records = wire.records.into_iter().map(|record| spatial::SpatialSceneIndexBuildRecord {
        entity_id: record.entity_id,
        min: record.min,
        max: record.max,
    }).collect();

    match spatial::SpatialSceneIndexBuildRequest::new(
        scene_id.clone(), scene_revision, index_generation, records,
    ) {
        Err(error) => Ok(rejected_response(
            scene_id, session_epoch, scene_revision, index_generation, error_code(&error),
        )),
        Ok(request) => {
            let entity_count = request.len();
            match workers.submit(request, session_epoch) {
                Err(code) => Ok(rejected_response(
                    scene_id, session_epoch, scene_revision, index_generation, code,
                )),
                Ok(completion) => match runtime.spawn_blocking(move || completion.recv()).await? {
                    Ok(built) => Ok(SpatialIndexBuildResponse {
                        message_type: RESPONSE_TYPE,
                        protocol_version: PROTOCOL_VERSION,
                        scene_id,
                        session_epoch,
                        scene_revision,
                        index_generation,
                        status: "built",
                        entity_count,
                        node_count: built.node_count(),
                        error_code: None,
                    }),
                    Err(error) => Ok(rejected_response(
                        scene_id, session_epoch, scene_revision, index_generation,
                        build_error_code(&error),
                    )),
                },
            }
        }
    }
}

fn delivery_scene_id(delivery: &lapin::message::Delivery) -> Option<String> {
    if payload_is_too_large(delivery.data.len()) {
        return None;
    }
    let value = serde_json::from_slice::<serde_json::Value>(&delivery.data).ok()?;
    let scene_id = value.get("sceneId")?.as_str()?;
    valid_scene_id(scene_id).then(|| scene_id.to_owned())
}

/// Preserve first-seen scene order and message order within each scene.
/// Messages without a trustworthy scene identity remain independent.
fn group_delivery_indices(keys: &[Option<String>]) -> Vec<Vec<usize>> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut scene_positions: HashMap<String, usize> = HashMap::new();

    for (index, key) in keys.iter().enumerate() {
        if let Some(scene_id) = key {
            if let Some(group_index) = scene_positions.get(scene_id) {
                groups[*group_index].push(index);
            } else {
                let group_index = groups.len();
                scene_positions.insert(scene_id.clone(), group_index);
                groups.push(vec![index]);
            }
        } else {
            groups.push(vec![index]);
        }
    }
    groups
}

fn group_delivery_batch(
    deliveries: Vec<lapin::message::Delivery>,
) -> Vec<Vec<lapin::message::Delivery>> {
    let keys = deliveries.iter().map(delivery_scene_id).collect::<Vec<_>>();
    let groups = group_delivery_indices(&keys);
    let mut slots = deliveries.into_iter().map(Some).collect::<Vec<_>>();
    groups.into_iter().map(|indices| {
        indices.into_iter().map(|index| {
            slots[index].take().expect("delivery index belongs to one group")
        }).collect()
    }).collect()
}

async fn publish_delivery_response(
    channel: &lapin::Channel,
    delivery: lapin::message::Delivery,
    response: serde_json::Value,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let Some(reply_to) = delivery.properties.reply_to().clone() else {
        delivery.reject(BasicRejectOptions { requeue: false }).await?;
        return Ok(());
    };
    let Some(correlation_id) = delivery.properties.correlation_id().clone() else {
        delivery.reject(BasicRejectOptions { requeue: false }).await?;
        return Ok(());
    };
    let body = serde_json::to_vec(&response)?;
    let message_type = response.get("messageType")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("spatial.protocol.error");
    let confirmation = channel.basic_publish(
        "".into(), reply_to, BasicPublishOptions::default(), &body,
        BasicProperties::default()
            .with_content_type("application/json".into())
            .with_type(message_type.into())
            .with_correlation_id(correlation_id),
    ).await?;
    confirmation.await?;
    delivery.ack(BasicAckOptions::default()).await?;
    Ok(())
}

async fn finish_pending_build(
    runtime: &async_rs::TokioRuntime,
    channel: &lapin::Channel,
    pending: PendingBuildDelivery,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let PendingBuildDelivery {
        delivery,
        scene_id,
        session_epoch,
        scene_revision,
        index_generation,
        entity_count,
        completion,
    } = pending;
    let response = match runtime.spawn_blocking(move || completion.recv()).await? {
        Ok(built) => serde_json::to_value(SpatialIndexBuildResponse {
            message_type: RESPONSE_TYPE,
            protocol_version: PROTOCOL_VERSION,
            scene_id,
            session_epoch,
            scene_revision,
            index_generation,
            status: "built",
            entity_count,
            node_count: built.node_count(),
            error_code: None,
        })?,
        Err(error) => serde_json::to_value(rejected_response(
            scene_id, session_epoch, scene_revision, index_generation, build_error_code(&error),
        ))?,
    };
    publish_delivery_response(channel, delivery, response).await
}

/// Complete and publish in admission order, not worker-completion race order.
async fn flush_pending_builds(
    runtime: &async_rs::TokioRuntime,
    channel: &lapin::Channel,
    pending: &mut VecDeque<PendingBuildDelivery>,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    while let Some(build) = pending.pop_front() {
        finish_pending_build(runtime, channel, build).await?;
    }
    Ok(())
}

async fn handle_delivery(
    runtime: &async_rs::TokioRuntime,
    workers: &SceneWorkerRegistry,
    channel: &lapin::Channel,
    delivery: lapin::message::Delivery,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    if delivery.properties.reply_to().is_none()
        || delivery.properties.correlation_id().is_none()
    {
        delivery.reject(BasicRejectOptions { requeue: false }).await?;
        return Ok(());
    }

    let response = if payload_is_too_large(delivery.data.len()) {
        serde_json::json!({
            "messageType": "spatial.protocol.error",
            "protocolVersion": PROTOCOL_VERSION,
            "status": "rejected",
            "errorCode": "request_too_large"
        })
    } else {
        match serde_json::from_slice::<serde_json::Value>(&delivery.data) {
            Err(_) => serde_json::json!({
                "messageType": "spatial.protocol.error",
                "protocolVersion": PROTOCOL_VERSION,
                "status": "rejected",
                "errorCode": "invalid_payload"
            }),
            Ok(value) => match value.get("messageType").and_then(serde_json::Value::as_str) {
                Some(OPEN_TYPE) | Some(CLOSE_TYPE) => {
                    match serde_json::from_value::<SpatialSceneSessionWireRequest>(value) {
                        Err(_) => serde_json::json!({
                            "messageType": "spatial.protocol.error",
                            "protocolVersion": PROTOCOL_VERSION,
                            "status": "rejected",
                            "errorCode": "invalid_payload"
                        }),
                        Ok(wire) => {
                            let is_open = wire.message_type == OPEN_TYPE;
                            let open_request_id = wire.open_request_id.clone();
                            let result = if wire.protocol_version != SESSION_CONTROL_PROTOCOL_VERSION {
                                Err("unsupported_protocol")
                            } else if !valid_session_epoch(wire.session_epoch) {
                                Err("invalid_session_epoch")
                            } else if is_open {
                                match open_request_id.as_deref() {
                                    Some(request_id) => workers.open_with_request(
                                        &wire.scene_id, wire.session_epoch, request_id,
                                    ),
                                    None => Err("invalid_open_request_id"),
                                }
                            } else if open_request_id.is_some() {
                                Err("invalid_payload")
                            } else {
                                workers.close(&wire.scene_id, wire.session_epoch)
                            };
                            let (status, error_code) = match result {
                                Ok(()) => (if is_open { "opened" } else { "closed" }, None),
                                Err(code) => ("rejected", Some(code)),
                            };
                            serde_json::to_value(session_response(
                                if is_open { "spatial.scene.open.result" } else { "spatial.scene.close.result" },
                                wire.scene_id,
                                wire.session_epoch,
                                open_request_id,
                                status,
                                error_code,
                            ))?
                        }
                    }
                }
                Some(MESSAGE_TYPE) => {
                    match serde_json::from_value::<SpatialIndexBuildWireRequest>(value) {
                        Err(_) => serde_json::json!({
                            "messageType": "spatial.protocol.error",
                            "protocolVersion": PROTOCOL_VERSION,
                            "status": "rejected",
                            "errorCode": "invalid_payload"
                        }),
                        Ok(wire) => serde_json::to_value(build_response(runtime, workers, wire).await?)?,
                    }
                }
                _ => serde_json::json!({
                    "messageType": "spatial.protocol.error",
                    "protocolVersion": PROTOCOL_VERSION,
                    "status": "rejected",
                    "errorCode": "unsupported_message_type"
                }),
            },
        }
    };

    publish_delivery_response(channel, delivery, response).await
}

async fn process_scene_delivery_group(
    runtime: &async_rs::TokioRuntime,
    workers: &SceneWorkerRegistry,
    channel: &lapin::Channel,
    deliveries: Vec<lapin::message::Delivery>,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut pending = VecDeque::with_capacity(MAX_PENDING_BUILDS_PER_SCENE);
    for delivery in deliveries {
        match prepare_build_delivery(workers, delivery, pending.len()) {
            PreparedBuildDelivery::Pending(build) => pending.push_back(build),
            PreparedBuildDelivery::Rejected(delivery, response) => {
                // Do not let a busy response overtake earlier builds.
                flush_pending_builds(runtime, channel, &mut pending).await?;
                publish_delivery_response(
                    channel,
                    delivery,
                    serde_json::to_value(response)?,
                ).await?;
            }
            PreparedBuildDelivery::Unhandled(delivery) => {
                // Open/close and malformed requests are ordered barriers too.
                flush_pending_builds(runtime, channel, &mut pending).await?;
                handle_delivery(runtime, workers, channel, delivery).await?;
            }
        }
    }
    flush_pending_builds(runtime, channel, &mut pending).await
}

async fn run_server(
    address: String,
    runtime: async_rs::TokioRuntime,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let connection = Connection::connect(&address, ConnectionProperties::default()).await?;
    let channel = connection.create_channel().await?;
    channel.basic_qos(MAX_IN_FLIGHT_DELIVERIES as u16, BasicQosOptions::default()).await?;
    channel.confirm_select(ConfirmSelectOptions::default()).await?;

    let queue = channel.queue_declare(
        REQUEST_QUEUE.into(),
        QueueDeclareOptions {
            durable: false,
            exclusive: false,
            auto_delete: true,
            ..QueueDeclareOptions::default()
        },
        FieldTable::default(),
    ).await?;
    let mut consumer = channel.basic_consume(
        queue.name().clone(),
        "orrery-spatial-index-build-spike".into(),
        BasicConsumeOptions::default(),
        FieldTable::default(),
    ).await?;

    let workers = Arc::new(
        SceneWorkerRegistry::new(MAX_SCENE_WORKERS, SCENE_QUEUE_CAPACITY)
            .map_err(std::io::Error::other)?,
    );
    eprintln!("SPATIAL_SERVER_READY");

    // Pull a bounded batch in broker order, then serialize messages for
    // each scene while allowing independent scenes to execute concurrently.
    // Waiting for the whole batch before pulling the next preserves order
    // within a scene across batch boundaries as well.
    // Must match the complete request sequence in spatial_request_client.js.
    let mut remaining = 39usize;
    while remaining > 0 {
        // Never wait for a full batch: request/reply clients may publish the
        // next message only after receiving the previous response. Drain only
        // deliveries that are already ready, up to the prefetch bound.
        let first = consumer.next().await
            .ok_or("spatial request consumer ended")??;
        let mut deliveries = Vec::with_capacity(MAX_IN_FLIGHT_DELIVERIES);
        deliveries.push(first);
        while deliveries.len() < MAX_IN_FLIGHT_DELIVERIES {
            match poll_once(consumer.next()).await {
                Some(Some(Ok(delivery))) => deliveries.push(delivery),
                Some(Some(Err(error))) => return Err(Box::new(error)),
                Some(None) => return Err("spatial request consumer ended".into()),
                None => break,
            }
        }
        remaining -= deliveries.len();

        let groups = group_delivery_batch(deliveries);
        let mut in_flight = Vec::with_capacity(groups.len());
        for scene_deliveries in groups {
            let task_runtime = runtime.clone();
            let task_workers = Arc::clone(&workers);
            let task_channel = channel.clone();
            in_flight.push(runtime.spawn(async move {
                process_scene_delivery_group(
                    &task_runtime,
                    &task_workers,
                    &task_channel,
                    scene_deliveries,
                ).await
            }));
        }

        let mut first_error = None;
        for task in in_flight {
            if let Err(error) = task.await {
                if first_error.is_none() {
                    first_error = Some(error);
                }
            }
        }
        if let Some(error) = first_error {
            return Err(error);
        }
    }

    connection.close(200, "spatial request probe complete".into()).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPOCH: u64 = 1;

    fn request(scene_id: &str, generation: u64) -> spatial::SpatialSceneIndexBuildRequest {
        spatial::SpatialSceneIndexBuildRequest::new(
            scene_id, generation, generation,
            vec![spatial::SpatialSceneIndexBuildRecord {
                entity_id: "entity.one".into(),
                min: [0.0, 0.0, 0.0],
                max: [1.0, 1.0, 1.0],
            }],
        ).expect("valid request")
    }

    #[test]
    fn pending_build_admission_is_bounded_to_active_plus_worker_queue() {
        assert_eq!(MAX_PENDING_BUILDS_PER_SCENE, SCENE_QUEUE_CAPACITY + 1);
        for pending in 0..MAX_PENDING_BUILDS_PER_SCENE {
            assert!(!pending_build_limit_reached(pending));
        }
        assert!(pending_build_limit_reached(MAX_PENDING_BUILDS_PER_SCENE));
        assert!(pending_build_limit_reached(MAX_PENDING_BUILDS_PER_SCENE + 1));
    }

    #[test]
    fn broker_admission_rejects_saturation_deterministically_and_preserves_correlation() {
        use std::sync::{Condvar, Mutex};

        let gate = Arc::new((Mutex::new((false, false)), Condvar::new()));
        let workers = SceneWorkerRegistry::new_with_gate(1, SCENE_QUEUE_CAPACITY, Arc::clone(&gate))
            .unwrap();
        workers.open("scene.broker-backpressure", EPOCH).unwrap();

        let make_delivery = |generation: u64| {
            let payload = serde_json::json!({
                "messageType": MESSAGE_TYPE,
                "protocolVersion": PROTOCOL_VERSION,
                "sceneId": "scene.broker-backpressure",
                "sessionEpoch": EPOCH,
                "sceneRevision": generation,
                "indexGeneration": generation,
                "records": [{
                    "entityId": format!("entity.{generation}"),
                    "min": [0.0, 0.0, 0.0],
                    "max": [1.0, 1.0, 1.0]
                }]
            });
            let mut delivery = lapin::message::Delivery::mock(
                generation,
                "".into(),
                REQUEST_QUEUE.into(),
                false,
                serde_json::to_vec(&payload).unwrap(),
            );
            delivery.properties = BasicProperties::default()
                .with_reply_to("orrery.spatial.replies".into())
                .with_correlation_id(format!("build-{generation}").into());
            delivery
        };

        let mut pending = VecDeque::new();
        let first = prepare_build_delivery(&workers, make_delivery(1), pending.len());
        let PreparedBuildDelivery::Pending(first) = first else {
            panic!("first build must be admitted");
        };
        pending.push_back(first);

        // The worker has taken the first request and is now held at the gate.
        {
            let (state, changed) = &*gate;
            let mut state = state.lock().unwrap();
            while !state.0 {
                state = changed.wait(state).unwrap();
            }
        }

        let mut unexpected_admission = false;
        for generation in 2..=MAX_PENDING_BUILDS_PER_SCENE as u64 {
            match prepare_build_delivery(&workers, make_delivery(generation), pending.len()) {
                PreparedBuildDelivery::Pending(build) => pending.push_back(build),
                _ => unexpected_admission = true,
            }
        }

        let overloaded = prepare_build_delivery(
            &workers,
            make_delivery(MAX_PENDING_BUILDS_PER_SCENE as u64 + 1),
            pending.len(),
        );

        // Release the worker before assertions, including admission assertions,
        // so a regression cannot strand its worker thread during test unwinding.
        {
            let (state, changed) = &*gate;
            let mut state = state.lock().unwrap();
            state.1 = true;
            changed.notify_all();
        }

        assert!(!unexpected_admission, "all four queue slots must admit a build");
        assert_eq!(pending.len(), MAX_PENDING_BUILDS_PER_SCENE);
        let PreparedBuildDelivery::Rejected(delivery, response) = overloaded else {
            panic!("the sixth build must be rejected at the admission boundary");
        };
        assert_eq!(response.status, "rejected");
        assert_eq!(response.error_code, Some("worker_busy"));
        assert_eq!(
            delivery.properties.correlation_id().as_ref().map(|id| id.as_str()),
            Some("build-6"),
        );

        for (offset, build) in pending.into_iter().enumerate() {
            let generation = offset as u64 + 1;
            assert_eq!(build.index_generation, generation);
            assert_eq!(build.delivery.properties.correlation_id().as_ref()
                .map(|id| id.as_str()), Some(format!("build-{generation}").as_str()));
            assert_eq!(
                build.completion.recv().unwrap().unwrap().index_generation(),
                generation,
            );
        }
    }

    #[test]
    fn delivery_batch_groups_scenes_without_reordering_their_messages() {
        let keys = vec![
            Some("scene.alpha".to_owned()),
            Some("scene.beta".to_owned()),
            Some("scene.alpha".to_owned()),
            None,
            Some("scene.beta".to_owned()),
            Some("scene.alpha".to_owned()),
        ];
        assert_eq!(
            group_delivery_indices(&keys),
            vec![vec![0, 2, 5], vec![1, 4], vec![3]],
        );
    }

    #[test]
    fn registry_uses_independent_workers_and_publishers_per_scene() {
        let registry = SceneWorkerRegistry::new(2, 2).unwrap();
        registry.open("scene.alpha", EPOCH).unwrap();
        registry.open("scene.beta", EPOCH).unwrap();
        let alpha = registry.submit(request("scene.alpha", 1), EPOCH).unwrap();
        let beta = registry.submit(request("scene.beta", 1), EPOCH).unwrap();

        let alpha_snapshot = alpha.recv().unwrap().unwrap();
        let beta_snapshot = beta.recv().unwrap().unwrap();

        assert_eq!(alpha_snapshot.scene_id(), Some("scene.alpha"));
        assert_eq!(beta_snapshot.scene_id(), Some("scene.beta"));
        assert_eq!(registry.scene_count(), 2);
    }

    #[test]
    fn registry_rejects_new_scenes_after_bounded_capacity() {
        let registry = SceneWorkerRegistry::new(1, 1).unwrap();
        registry.open("scene.alpha", EPOCH).unwrap();
        assert_eq!(registry.open("scene.beta", EPOCH).unwrap_err(), "scene_capacity_reached");
        let first = registry.submit(request("scene.alpha", 1), EPOCH).unwrap();
        assert_eq!(first.recv().unwrap().unwrap().scene_id(), Some("scene.alpha"));
        assert_eq!(registry.scene_count(), 1);
    }

    #[test]
    fn close_drains_admitted_work_and_retires_scene_identity() {
        let registry = SceneWorkerRegistry::new(2, 4).unwrap();
        registry.open("scene.retire", EPOCH).unwrap();
        let first = registry.submit(request("scene.retire", 1), EPOCH).unwrap();
        let second = registry.submit(request("scene.retire", 2), EPOCH).unwrap();
        registry.close("scene.retire", EPOCH).unwrap();
        assert_eq!(first.recv().unwrap().unwrap().index_generation(), 1);
        assert_eq!(second.recv().unwrap().unwrap().index_generation(), 2);
        assert_eq!(registry.scene_count(), 0);
        assert_eq!(registry.submit(request("scene.retire", 3), EPOCH).unwrap_err(), "scene_not_open");
        assert_eq!(registry.close("scene.retire", EPOCH).unwrap_err(), "scene_not_open");
        assert_eq!(registry.open("scene.retire", EPOCH).unwrap_err(), "stale_session_epoch");
    }

    #[test]
    fn a_new_epoch_can_reopen_a_closed_scene_but_old_epoch_stays_rejected() {
        let registry = SceneWorkerRegistry::new(1, 2).unwrap();
        registry.open("scene.reopen", 1).unwrap();
        let first = registry.submit(request("scene.reopen", 1), 1).unwrap();
        registry.close("scene.reopen", 1).unwrap();
        assert_eq!(first.recv().unwrap().unwrap().index_generation(), 1);

        registry.open("scene.reopen", 2).unwrap();
        assert_eq!(
            registry.submit(request("scene.reopen", 1), 1).unwrap_err(),
            "stale_session_epoch",
        );
        let second = registry.submit(request("scene.reopen", 1), 2).unwrap();
        assert_eq!(second.recv().unwrap().unwrap().index_generation(), 1);
        registry.close("scene.reopen", 2).unwrap();
        assert_eq!(registry.open("scene.reopen", 1).unwrap_err(), "stale_session_epoch");
    }

    #[test]
    fn lifecycle_history_is_bounded_for_distinct_scene_identities() {
        let registry = SceneWorkerRegistry::new(1, 1).unwrap();
        for index in 0..128 {
            let scene_id = format!("scene.history.{index}");
            registry.open(&scene_id, 1).unwrap();
            registry.close(&scene_id, 1).unwrap();
        }
        assert_eq!(
            registry.open("scene.history.overflow", 1).unwrap_err(),
            "scene_history_capacity_reached",
        );
    }

    #[test]
    fn rejects_invalid_scene_and_session_identifiers_at_open() {
        let registry = SceneWorkerRegistry::new(1, 1).unwrap();
        assert_eq!(registry.open(" bad-scene", EPOCH).unwrap_err(), "invalid_scene_id");
        assert_eq!(registry.open("scene.valid", 0).unwrap_err(), "invalid_session_epoch");
    }

    #[test]
    fn session_open_is_idempotent_but_does_not_replace_another_epoch() {
        let registry = SceneWorkerRegistry::new(1, 1).unwrap();
        registry.open("scene.open", EPOCH).unwrap();
        registry.open("scene.open", EPOCH).unwrap();
        assert_eq!(
            registry.open("scene.open", 2).unwrap_err(),
            "scene_already_open",
        );
    }

    #[test]
    fn session_open_uses_stable_request_identity_for_retry_and_conflict() {
        let registry = SceneWorkerRegistry::new(1, 1).unwrap();
        registry.open_with_request("scene.idempotent", 12, "open-request-a").unwrap();
        // The same logical operation is accepted again, including after the
        // in-memory active session is retired and the store remains authoritative.
        registry.open_with_request("scene.idempotent", 12, "open-request-a").unwrap();
        assert_eq!(
            registry.open_with_request("scene.idempotent", 12, "open-request-b").unwrap_err(),
            "session_epoch_conflict",
        );
        assert_eq!(
            registry.open_with_request("scene.idempotent", 11, "open-request-old").unwrap_err(),
            "stale_session_epoch",
        );
    }

    #[test]
    fn registry_restart_reuses_durable_store_watermark_without_resurrecting_session() {
        let store = Arc::new(InMemorySceneSessionEpochStore::new());
        {
            let registry = SceneWorkerRegistry::new_with_store(
                1,
                1,
                Arc::clone(&store) as Arc<dyn SceneSessionEpochStore>,
            )
            .unwrap();
            registry
                .open_with_request("scene.restart", 4, "open-retry-token")
                .unwrap();
            assert_eq!(registry.scene_count(), 0);
        }

        let restarted = SceneWorkerRegistry::new_with_store(
            1,
            1,
            Arc::clone(&store) as Arc<dyn SceneSessionEpochStore>,
        )
        .unwrap();
        // The store retains the reservation, but the new registry has no
        // active session. Retrying the identical logical open reactivates it.
        restarted
            .open_with_request("scene.restart", 4, "open-retry-token")
            .unwrap();
        assert_eq!(
            restarted
                .open_with_request("scene.restart", 3, "older-open")
                .unwrap_err(),
            "stale_session_epoch",
        );
        assert_eq!(
            restarted
                .open_with_request("scene.restart", 4, "different-open")
                .unwrap_err(),
            "session_epoch_conflict",
        );
    }

    #[test]
    fn closed_epoch_remains_retired_after_registry_restart() {
        let store = Arc::new(InMemorySceneSessionEpochStore::new());
        {
            let registry = SceneWorkerRegistry::new_with_store(
                1,
                1,
                Arc::clone(&store) as Arc<dyn SceneSessionEpochStore>,
            )
            .unwrap();
            registry
                .open_with_request("scene.closed-restart", 7, "open-seven")
                .unwrap();
            registry.close("scene.closed-restart", 7).unwrap();
        }

        let restarted = SceneWorkerRegistry::new_with_store(
            1,
            1,
            Arc::clone(&store) as Arc<dyn SceneSessionEpochStore>,
        )
        .unwrap();
        assert_eq!(
            restarted
                .open_with_request("scene.closed-restart", 7, "open-seven")
                .unwrap_err(),
            "stale_session_epoch",
        );
        restarted
            .open_with_request("scene.closed-restart", 8, "open-eight")
            .unwrap();
    }

    #[test]
    fn close_unknown_scene_does_not_consume_registry_capacity() {
        let registry = SceneWorkerRegistry::new(1, 1).unwrap();
        assert_eq!(registry.close("scene.missing", EPOCH).unwrap_err(), "scene_not_open");
        registry.open("scene.live", EPOCH).unwrap();
        let response = registry.submit(request("scene.live", 1), EPOCH).unwrap();
        assert_eq!(response.recv().unwrap().unwrap().scene_id(), Some("scene.live"));
        assert_eq!(registry.scene_count(), 1);
    }

    #[test]
    fn payload_size_limit_is_inclusive_at_the_boundary() {
        assert!(!payload_is_too_large(MAX_REQUEST_BYTES));
        assert!(payload_is_too_large(MAX_REQUEST_BYTES + 1));
    }

    #[test]
    fn publication_failures_have_stable_wire_error_codes() {
        use spatial::{SpatialBvhBuildError, SpatialSnapshotPublishError};
        assert_eq!(
            build_error_code(&SpatialBvhBuildError::Publication(
                SpatialSnapshotPublishError::NonIncreasingGeneration,
            )),
            "non_increasing_generation",
        );
        assert_eq!(
            build_error_code(&SpatialBvhBuildError::Publication(
                SpatialSnapshotPublishError::RegressedSceneRevision,
            )),
            "regressed_scene_revision",
        );
        assert_eq!(
            build_error_code(&SpatialBvhBuildError::QueueFull),
            "worker_busy",
        );
    }

    #[test]
    fn registry_rejects_zero_limits() {
        assert!(SceneWorkerRegistry::new(0, 1).is_err());
        assert!(SceneWorkerRegistry::new(1, 0).is_err());
    }
}

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let address = std::env::var("AMQP_ADDR")?;
    let runtime = async_rs::Runtime::tokio()?;
    runtime.clone().block_on(run_server(address, runtime))
}
