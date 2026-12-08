use async_rs::traits::Executor;
use futures_lite::StreamExt;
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
    collections::HashMap,
    error::Error,
    sync::{mpsc::Receiver, Mutex},
};

#[allow(dead_code)]
#[path = "../../../../rust/compositor/src/spatial.rs"]
mod spatial;

const REQUEST_QUEUE: &str = "orrery.spatial.index.build";
const MESSAGE_TYPE: &str = "spatial.index.build";
const RESPONSE_TYPE: &str = "spatial.index.build.result";
const PROTOCOL_VERSION: u16 = 1;
const MAX_REQUEST_BYTES: usize = 64 * 1024 * 1024;
const MAX_SCENE_WORKERS: usize = 8;
const SCENE_QUEUE_CAPACITY: usize = 4;

fn payload_is_too_large(length: usize) -> bool {
    length > MAX_REQUEST_BYTES
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SpatialIndexBuildWireRequest {
    message_type: String,
    protocol_version: u16,
    scene_id: String,
    scene_revision: u64,
    index_generation: u64,
    records: Vec<SpatialIndexBuildWireRecord>,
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
    scene_revision: u64,
    index_generation: u64,
    status: &'static str,
    entity_count: usize,
    node_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    error_code: Option<&'static str>,
}

struct SceneWorkerRegistry {
    workers: Mutex<HashMap<String, spatial::SpatialBvhBuildWorker>>,
    max_scenes: usize,
    queue_capacity: usize,
}

impl SceneWorkerRegistry {
    fn new(max_scenes: usize, queue_capacity: usize) -> Result<Self, &'static str> {
        if max_scenes == 0 || queue_capacity == 0 {
            return Err("worker registry limits must be non-zero");
        }
        Ok(Self {
            workers: Mutex::new(HashMap::new()),
            max_scenes,
            queue_capacity,
        })
    }

    fn submit(
        &self,
        request: spatial::SpatialSceneIndexBuildRequest,
    ) -> Result<Receiver<Result<std::sync::Arc<spatial::SpatialBvhSnapshot>, spatial::SpatialBvhBuildError>>, &'static str> {
        let scene_id = request.scene_id().to_owned();
        let mut workers = self.workers.lock().map_err(|_| "worker_registry_poisoned")?;

        if !workers.contains_key(&scene_id) {
            if workers.len() >= self.max_scenes {
                return Err("scene_capacity_reached");
            }
            let worker = spatial::SpatialBvhBuildWorker::new(self.queue_capacity)
                .map_err(|_| "worker_start_failed")?;
            workers.insert(scene_id.clone(), worker);
        }

        workers
            .get(&scene_id)
            .expect("worker inserted or already present")
            .submit_request(request)
            .map_err(|error| match error {
                spatial::SpatialBvhBuildError::QueueFull => "worker_busy",
                _ => "worker_unavailable",
            })
    }

    #[cfg(test)]
    fn scene_count(&self) -> usize {
        self.workers.lock().expect("registry lock").len()
    }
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

fn rejected_response(
    scene_id: String,
    scene_revision: u64,
    index_generation: u64,
    code: &'static str,
) -> SpatialIndexBuildResponse {
    SpatialIndexBuildResponse {
        message_type: RESPONSE_TYPE,
        protocol_version: PROTOCOL_VERSION,
        scene_id,
        scene_revision,
        index_generation,
        status: "rejected",
        entity_count: 0,
        node_count: 0,
        error_code: Some(code),
    }
}

async fn handle_delivery(
    runtime: &async_rs::TokioRuntime,
    workers: &SceneWorkerRegistry,
    channel: &lapin::Channel,
    delivery: lapin::message::Delivery,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let Some(reply_to) = delivery.properties.reply_to().clone() else {
        delivery.reject(BasicRejectOptions { requeue: false }).await?;
        return Ok(());
    };
    let Some(correlation_id) = delivery.properties.correlation_id().clone() else {
        delivery.reject(BasicRejectOptions { requeue: false }).await?;
        return Ok(());
    };

    let response = if payload_is_too_large(delivery.data.len()) {
        rejected_response("unknown".to_owned(), 0, 1, "request_too_large")
    } else {
        match serde_json::from_slice::<SpatialIndexBuildWireRequest>(&delivery.data) {
            Err(_) => rejected_response("unknown".to_owned(), 0, 1, "invalid_payload"),
            Ok(wire) => {
                let scene_id = wire.scene_id.clone();
                let scene_revision = wire.scene_revision;
                let index_generation = wire.index_generation;

                if wire.message_type != MESSAGE_TYPE || wire.protocol_version != PROTOCOL_VERSION {
                    rejected_response(scene_id, scene_revision, index_generation, "unsupported_protocol")
                } else if wire.records.len() > spatial::SpatialSceneIndexBuildRequest::MAX_RECORDS {
                    rejected_response(scene_id, scene_revision, index_generation, "request_too_large")
                } else {
                    let records = wire.records
                        .into_iter()
                        .map(|record| spatial::SpatialSceneIndexBuildRecord {
                            entity_id: record.entity_id,
                            min: record.min,
                            max: record.max,
                        })
                        .collect();

                    match spatial::SpatialSceneIndexBuildRequest::new(
                        scene_id.clone(), scene_revision, index_generation, records,
                    ) {
                        Err(error) => rejected_response(
                            scene_id, scene_revision, index_generation, error_code(&error),
                        ),
                        Ok(request) => {
                            let entity_count = request.len();
                            match workers.submit(request) {
                                Err(code) => rejected_response(
                                    scene_id, scene_revision, index_generation, code,
                                ),
                                Ok(completion) => {
                                    match runtime.spawn_blocking(move || completion.recv()).await? {
                                        Ok(built) => SpatialIndexBuildResponse {
                                            message_type: RESPONSE_TYPE,
                                            protocol_version: PROTOCOL_VERSION,
                                            scene_id,
                                            scene_revision,
                                            index_generation,
                                            status: "built",
                                            entity_count,
                                            node_count: built.node_count(),
                                            error_code: None,
                                        },
                                        Err(error) => rejected_response(
                                            scene_id, scene_revision, index_generation,
                                            build_error_code(&error),
                                        ),
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    };

    let body = serde_json::to_vec(&response)?;
    let confirmation = channel.basic_publish(
        "".into(), reply_to, BasicPublishOptions::default(), &body,
        BasicProperties::default()
            .with_content_type("application/json".into())
            .with_type(RESPONSE_TYPE.into())
            .with_correlation_id(correlation_id),
    ).await?;
    confirmation.await?;
    delivery.ack(BasicAckOptions::default()).await?;
    Ok(())
}

async fn run_server(
    address: String,
    runtime: async_rs::TokioRuntime,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let connection = Connection::connect(&address, ConnectionProperties::default()).await?;
    let channel = connection.create_channel().await?;
    channel.basic_qos(1, BasicQosOptions::default()).await?;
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

    let workers = SceneWorkerRegistry::new(MAX_SCENE_WORKERS, SCENE_QUEUE_CAPACITY)
        .map_err(std::io::Error::other)?;
    eprintln!("SPATIAL_SERVER_READY");

    // This bounded request count is intentional: the executable remains an
    // interoperability probe, not a daemon or production service.
    for _ in 0..12 {
        let delivery = consumer.next().await
            .ok_or("spatial request consumer ended")??;
        handle_delivery(&runtime, &workers, &channel, delivery).await?;
    }

    connection.close(200, "spatial request probe complete".into()).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn registry_uses_independent_workers_and_publishers_per_scene() {
        let registry = SceneWorkerRegistry::new(2, 2).unwrap();
        let alpha = registry.submit(request("scene.alpha", 1)).unwrap();
        let beta = registry.submit(request("scene.beta", 1)).unwrap();

        let alpha_snapshot = alpha.recv().unwrap().unwrap();
        let beta_snapshot = beta.recv().unwrap().unwrap();

        assert_eq!(alpha_snapshot.scene_id(), Some("scene.alpha"));
        assert_eq!(beta_snapshot.scene_id(), Some("scene.beta"));
        assert_eq!(registry.scene_count(), 2);
    }

    #[test]
    fn registry_rejects_new_scenes_after_bounded_capacity() {
        let registry = SceneWorkerRegistry::new(1, 1).unwrap();
        let first = registry.submit(request("scene.alpha", 1)).unwrap();
        assert_eq!(registry.submit(request("scene.beta", 1)).unwrap_err(), "scene_capacity_reached");
        assert_eq!(first.recv().unwrap().unwrap().scene_id(), Some("scene.alpha"));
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
