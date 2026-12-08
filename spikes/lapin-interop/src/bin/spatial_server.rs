use async_rs::traits::Executor;
use futures_lite::StreamExt;
use lapin::{
    options::{
        BasicAckOptions, BasicConsumeOptions, BasicPublishOptions, BasicQosOptions,
        ConfirmSelectOptions, QueueDeclareOptions,
    },
    types::FieldTable,
    BasicProperties, Connection, ConnectionProperties,
};
use serde::{Deserialize, Serialize};
use std::error::Error;

#[allow(dead_code)]
#[path = "../../../../rust/compositor/src/spatial.rs"]
mod spatial;

const REQUEST_QUEUE: &str = "orrery.spatial.index.build";
const MESSAGE_TYPE: &str = "spatial.index.build";
const RESPONSE_TYPE: &str = "spatial.index.build.result";
const PROTOCOL_VERSION: u16 = 1;
const MAX_REQUEST_BYTES: usize = 64 * 1024 * 1024;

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
    worker: &spatial::SpatialBvhBuildWorker,
    channel: &lapin::Channel,
    delivery: lapin::message::Delivery,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let reply_to = delivery
        .properties
        .reply_to()
        .ok_or("request is missing AMQP reply_to")?;
    let correlation_id = delivery
        .properties
        .correlation_id()
        .ok_or("request is missing AMQP correlation_id")?;

    let response = if delivery.data.len() > MAX_REQUEST_BYTES {
        rejected_response(
            "unknown".to_owned(),
            0,
            1,
            "request_too_large",
        )
    } else {
        match serde_json::from_slice::<SpatialIndexBuildWireRequest>(&delivery.data) {
            Err(_) => rejected_response(
                "unknown".to_owned(),
                0,
                1,
                "invalid_payload",
            ),
            Ok(wire) => {
                let scene_id = wire.scene_id.clone();
                let scene_revision = wire.scene_revision;
                let index_generation = wire.index_generation;

                if wire.message_type != MESSAGE_TYPE || wire.protocol_version != PROTOCOL_VERSION {
                    rejected_response(
                        scene_id,
                        scene_revision,
                        index_generation,
                        "unsupported_protocol",
                    )
                } else if wire.records.len() > spatial::SpatialSceneIndexBuildRequest::MAX_RECORDS {
                    rejected_response(
                        scene_id,
                        scene_revision,
                        index_generation,
                        "request_too_large",
                    )
                } else {
                    let records = wire
                        .records
                        .into_iter()
                        .map(|record| spatial::SpatialSceneIndexBuildRecord {
                            entity_id: record.entity_id,
                            min: record.min,
                            max: record.max,
                        })
                        .collect();

                    match spatial::SpatialSceneIndexBuildRequest::new(
                        scene_id.clone(),
                        scene_revision,
                        index_generation,
                        records,
                    ) {
                        Err(error) => rejected_response(
                            scene_id,
                            scene_revision,
                            index_generation,
                            error_code(&error),
                        ),
                        Ok(request) => {
                            let entity_count = request.len();
                            let completion = worker
                                .submit_request(request)
                                .map_err(|error| {
                                    std::io::Error::other(format!("spatial worker admission failed: {error:?}"))
                                })?;
                            let built = runtime
                                .spawn_blocking(move || completion.recv())
                                .await?
                                .map_err(|_| "spatial BVH worker stopped")?
                                .map_err(|error| format!("spatial BVH build failed: {error:?}"))?;

                            SpatialIndexBuildResponse {
                                message_type: RESPONSE_TYPE,
                                protocol_version: PROTOCOL_VERSION,
                                scene_id,
                                scene_revision,
                                index_generation,
                                status: "built",
                                entity_count,
                                node_count: built.node_count(),
                                error_code: None,
                            }
                        }
                    }
                }
            }
        }
    };

    let body = serde_json::to_vec(&response)?;
    let confirmation = channel
        .basic_publish(
            "".into(),
            reply_to,
            BasicPublishOptions::default(),
            &body,
            BasicProperties::default()
                .with_content_type("application/json".into())
                .with_type(RESPONSE_TYPE.into())
                .with_correlation_id(correlation_id),
        )
        .await?;
    confirmation.await?;
    delivery.ack(BasicAckOptions::default()).await?;
    Ok(())
}

async fn run_server(address: String, runtime: async_rs::TokioRuntime) -> Result<(), Box<dyn Error + Send + Sync>> {
    let connection = Connection::connect(&address, ConnectionProperties::default()).await?;
    let channel = connection.create_channel().await?;
    channel.basic_qos(1, BasicQosOptions::default()).await?;
    channel.confirm_select(ConfirmSelectOptions::default()).await?;

    let queue = channel
        .queue_declare(
            REQUEST_QUEUE.into(),
            QueueDeclareOptions {
                durable: false,
                exclusive: false,
                auto_delete: true,
                ..QueueDeclareOptions::default()
            },
            FieldTable::default(),
        )
        .await?;
    let mut consumer = channel
        .basic_consume(
            queue.name().clone(),
            "orrery-spatial-index-build-spike".into(),
            BasicConsumeOptions::default(),
            FieldTable::default(),
        )
        .await?;

    let worker = spatial::SpatialBvhBuildWorker::new(4).map_err(|error| {
        std::io::Error::other(format!("spatial worker startup failed: {error:?}"))
    })?;
    eprintln!("SPATIAL_SERVER_READY");

    for _ in 0..2 {
        let delivery = consumer
            .next()
            .await
            .ok_or("spatial request consumer ended")??;
        handle_delivery(&runtime, &worker, &channel, delivery).await?;
    }

    connection.close(200, "spatial request probe complete".into()).await?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let address = std::env::var("AMQP_ADDR")?;
    let runtime = async_rs::Runtime::tokio()?;
    runtime.clone().block_on(run_server(address, runtime))
}
