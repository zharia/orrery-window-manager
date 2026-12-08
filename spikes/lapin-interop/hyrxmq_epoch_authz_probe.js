import amqp from 'amqplib';
import assert from 'node:assert/strict';

const host = process.env.HYRX_HOST ?? '127.0.0.1';
const port = Number(process.env.HYRX_PORT ?? '5673');
const queue = 'orrery.scene-session.epoch.commands';
const replyQueue = 'orrery.scene-session.epoch.replies';

const credentials = {
  spatialCommand: { username: 'orrery-spatial-command', password: 'spatial-command-secret', vhost: 'orrery-commands' },
  nodeCommand: { username: 'orrery-node-command', password: 'node-command-secret', vhost: 'orrery-commands' },
  nodeReply: { username: 'orrery-node-reply', password: 'node-reply-secret', vhost: 'orrery-replies' },
  spatialReply: { username: 'orrery-spatial-reply', password: 'spatial-reply-secret', vhost: 'orrery-replies' },
};

async function connect(identity) {
  return amqp.connect({
    protocol: 'amqp',
    hostname: host,
    port,
    username: identity.username,
    password: identity.password,
    vhost: identity.vhost,
    heartbeat: 10,
  });
}

async function expectDenied(label, operation) {
  await assert.rejects(operation, (error) => {
    const message = String(error?.message ?? error);
    assert.match(message, /ACCESS_REFUSED|ACCESS-REFUSED|403|not permitted/i, label);
    return true;
  }, label);
}

async function closeQuietly(...resources) {
  for (const resource of resources.reverse()) {
    if (resource) await resource.close().catch(() => {});
  }
}

async function main() {
  const nodeCommandConnection = await connect(credentials.nodeCommand);
  const nodeCommandChannel = await nodeCommandConnection.createChannel();
  await nodeCommandChannel.assertQueue(queue, { durable: false });

  const spatialCommandConnection = await connect(credentials.spatialCommand);
  const spatialCommandChannel = await spatialCommandConnection.createConfirmChannel();

  const receivedCommand = new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error('command delivery timed out')), 5000);
    nodeCommandChannel.consume(queue, (message) => {
      if (!message) return;
      clearTimeout(timer);
      nodeCommandChannel.ack(message);
      resolve(JSON.parse(message.content.toString('utf8')));
    }, { noAck: false }).catch(reject);
  });

  spatialCommandChannel.sendToQueue(queue, Buffer.from(JSON.stringify({
    messageType: 'scene.session.epoch.reserve',
    contractVersion: 1,
    request: {
      contractVersion: 1,
      sceneId: 'scene.authz-probe',
      sessionEpoch: 1,
      openRequestId: 'authz-probe-open',
    },
  })), { contentType: 'application/json', correlationId: 'authz-probe-001' });
  await spatialCommandChannel.waitForConfirms();
  const command = await receivedCommand;
  assert.equal(command.messageType, 'scene.session.epoch.reserve');
  console.log('HYRXMQ_EPOCH_COMMAND_WRITE_TO_READ=PASS');

  await expectDenied('read-only Node command identity cannot publish', async () => {
    const channel = await nodeCommandConnection.createConfirmChannel();
    try {
      channel.sendToQueue(queue, Buffer.from('forbidden'));
      await channel.waitForConfirms();
    } finally {
      await channel.close().catch(() => {});
    }
  });
  console.log('HYRXMQ_EPOCH_COMMAND_ACL=PASS (Node command identity cannot write)');

  await expectDenied('write-only spatial command identity cannot consume', async () => {
    const channel = await spatialCommandConnection.createChannel();
    try {
      await channel.consume(queue, () => {});
    } finally {
      await channel.close().catch(() => {});
    }
  });
  console.log('HYRXMQ_EPOCH_COMMAND_ACL=PASS (spatial command identity cannot read)');

  const nodeReplyConnection = await connect(credentials.nodeReply);
  const nodeReplyChannel = await nodeReplyConnection.createConfirmChannel();
  await nodeReplyChannel.assertQueue(replyQueue, { durable: false });

  const spatialReplyConnection = await connect(credentials.spatialReply);
  const spatialReplyChannel = await spatialReplyConnection.createChannel();
  const receivedReply = new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error('reply delivery timed out')), 5000);
    spatialReplyChannel.consume(replyQueue, (message) => {
      if (!message) return;
      clearTimeout(timer);
      spatialReplyChannel.ack(message);
      resolve(message.content.toString('utf8'));
    }, { noAck: false }).catch(reject);
  });

  nodeReplyChannel.sendToQueue(replyQueue, Buffer.from('epoch-authority-reply'), {
    contentType: 'text/plain',
    correlationId: 'authz-probe-001',
  });
  await nodeReplyChannel.waitForConfirms();
  assert.equal(await receivedReply, 'epoch-authority-reply');
  console.log('HYRXMQ_EPOCH_REPLY_WRITE_TO_READ=PASS');

  await expectDenied('read-only spatial reply identity cannot publish', async () => {
    const channel = await spatialReplyConnection.createConfirmChannel();
    try {
      channel.sendToQueue(replyQueue, Buffer.from('forbidden'));
      await channel.waitForConfirms();
    } finally {
      await channel.close().catch(() => {});
    }
  });
  console.log('HYRXMQ_EPOCH_REPLY_ACL=PASS (spatial reply identity cannot write)');

  await expectDenied('write-only Node reply identity cannot consume', async () => {
    const channel = await nodeReplyConnection.createChannel();
    try {
      await channel.consume(replyQueue, () => {});
    } finally {
      await channel.close().catch(() => {});
    }
  });
  console.log('HYRXMQ_EPOCH_REPLY_ACL=PASS (Node reply identity cannot read)');

  // Same queue name in separate vhosts must denote separate resources.
  const nodeCommandReplyQueue = await nodeCommandChannel.assertQueue(replyQueue, { durable: false });
  assert.equal(nodeCommandReplyQueue.queue, replyQueue);
  const isolated = await nodeCommandChannel.get(replyQueue, { noAck: true });
  assert.equal(isolated, false);
  console.log('HYRXMQ_EPOCH_VHOST_ISOLATION=PASS');

  await expectDenied('spatial command identity cannot enter reply vhost', async () => {
    const wrongVhost = await amqp.connect({
      protocol: 'amqp',
      hostname: host,
      port,
      username: credentials.spatialCommand.username,
      password: credentials.spatialCommand.password,
      vhost: credentials.spatialReply.vhost,
      heartbeat: 10,
    });
    await wrongVhost.close();
  });
  console.log('HYRXMQ_EPOCH_IDENTITY_SCOPE=PASS');

  await closeQuietly(
    spatialReplyChannel,
    spatialCommandChannel,
    nodeCommandChannel,
    nodeReplyChannel,
    spatialCommandConnection,
    nodeCommandConnection,
    spatialReplyConnection,
    nodeReplyConnection,
  );
  console.log('HYRXMQ_EPOCH_AUTHZ_CONTRACT=PASS');
}

main().catch((error) => {
  console.error('HYRXMQ_EPOCH_AUTHZ_CONTRACT=FAIL');
  console.error(error?.stack ?? error);
  process.exitCode = 1;
});
