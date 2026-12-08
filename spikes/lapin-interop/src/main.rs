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

fn main() -> lapin::Result<()> {
    let address = match std::env::var("AMQP_ADDR") {
        Ok(address) => address,
        Err(_) => {
            eprintln!("AMQP_ADDR is unset; compile-only Lapin feature probe succeeded.");
            eprintln!("Set AMQP_ADDR to run the broker round-trip probe.");
            return Ok(());
        }
    };

    // Lapin's Tokio default_runtime() is tokio_current(): it deliberately
    // borrows an already-running Tokio context. The standalone probe owns
    // its runtime, so construct one here. The smol profile uses its global
    // executor through Lapin's default runtime helper.
    #[cfg(feature = "runtime-tokio")]
    let runtime = async_rs::Runtime::tokio()?;
    #[cfg(feature = "runtime-smol")]
    let runtime = lapin::runtime::default_runtime()?;
    runtime.clone().block_on(async move {
        let connection = Connection::connect(&address, ConnectionProperties::default()).await?;
        let channel = connection.create_channel().await?;
        channel.basic_qos(1, BasicQosOptions::default()).await?;
        channel.confirm_select(ConfirmSelectOptions::default()).await?;

        let queue = channel
            .queue_declare(
                "".into(),
                QueueDeclareOptions {
                    exclusive: true,
                    auto_delete: true,
                    ..QueueDeclareOptions::default()
                },
                FieldTable::default(),
            )
            .await?;

        let mut consumer = channel
            .basic_consume(
                queue.name().clone(),
                "orrery-lapin-interop-spike".into(),
                BasicConsumeOptions::default(),
                FieldTable::default(),
            )
            .await?;

        let correlation_id = format!("orrery-lapin-spike-{}", std::process::id());
        let publish_confirm = channel
            .basic_publish(
                "".into(),
                queue.name().clone(),
                BasicPublishOptions::default(),
                b"orrery-lapin-interop-probe",
                BasicProperties::default()
                    .with_correlation_id(correlation_id.clone().into())
                    .with_reply_to(queue.name().clone()),
            )
            .await?;
        let confirmation = publish_confirm.await?;
        eprintln!("publisher confirmation: {confirmation:?}");

        let delivery = consumer
            .next()
            .await
            .expect("consumer ended before the published probe arrived")?;
        assert_eq!(delivery.data.as_slice(), b"orrery-lapin-interop-probe");
        let actual_correlation_id = delivery.properties.correlation_id();
        assert_eq!(
            actual_correlation_id.as_ref().map(|value| value.as_str()),
            Some(correlation_id.as_str()),
            "correlation_id did not survive the broker round trip"
        );
        let actual_reply_to = delivery.properties.reply_to();
        assert_eq!(
            actual_reply_to.as_ref().map(|value| value.as_str()),
            Some(queue.name().as_str()),
            "reply_to did not survive the broker round trip"
        );
        delivery.ack(BasicAckOptions::default()).await?;
        eprintln!("AMQP publish/consume/correlation/ack round trip succeeded.");

        connection.close(200, "interop probe complete".into()).await?;
        Ok(())
    })
}
