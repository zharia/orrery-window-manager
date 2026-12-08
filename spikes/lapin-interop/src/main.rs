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
            .ok_or_else(|| lapin::Error::from(std::io::Error::other("consumer ended before delivery")))??;
        if delivery.data.as_slice() != b"orrery-lapin-interop-probe" {
            return Err(lapin::Error::from(std::io::Error::other(
                "received payload did not match published probe",
            )));
        }
        if delivery.properties.correlation_id().as_ref().map(|value| value.as_str())
            != Some(correlation_id.as_str())
        {
            return Err(lapin::Error::from(std::io::Error::other(
                "correlation_id did not survive broker round trip",
            )));
        }
        delivery.ack(BasicAckOptions::default()).await?;
        eprintln!("AMQP publish/consume/correlation/ack round trip succeeded.");

        connection.close(200, "interop probe complete").await?;
        Ok(())
    })
}
