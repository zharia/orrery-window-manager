import { createRequire } from 'node:module';
import assert from 'node:assert/strict';

const require = createRequire(import.meta.url);
const amqp = require('amqplib');

const host = process.env.HYRX_HOST ?? '127.0.0.1';
const port = Number(process.env.HYRX_PORT ?? '5673');
const commandExchange = 'orrery.scene-session.epoch.commands';
const commandQueue = 'orrery.scene-session.epoch.commands';
const replyExchange = 'orrery.scene-session.epoch.replies';
const replyQueue = 'orrery.scene-session.epoch.replies';
const isolationQueue = 'orrery.scene-session.epoch.vhost-isolation';

const credentials = {
  spatialCommand: { username: 'orrery-spatial-command', password: 'spatial-command-secret', vhost: 'orrery-commands' },
  nodeCommand: { username: 'orrery-node-command', password: 'node-command-secret', vhost: 'orrery-commands' },
  nodeReply: { username: 'orrery-node-reply', password: 'node-reply-secret', vhost: 'orrery-replies' },
  spatialReply: { username: 'orrery-spatial-reply', password: 'spatial-reply-secret', vhost: 'orrery-replies' },
};

async function connect(identity) {
  const connection = await amqp.connect({
    protocol: 'amqp',
    hostname: host,
    port,
    username: identity.username,
    password: identity.password,
    vhost: identity.vhost,
    heartbeat: 10,
  });
  connection.on('error', () => {});
  return connection;
}

async function expectDenied(label, operation) {
  let timer;
  const rejected = assert.rejects(operation, (error) => {
    const message = String(error?.message ?? error);
    assert.match(message, /ACCESS_REFUSED|ACCESS-REFUSED|403|not permitted|channel closed/i, label);
    return true;
  }, label);
  const timeout = new Promise((_, reject) => {
    timer = setTimeout(() => reject(new Error(`${label}: broker did not reject the operation within 3 seconds`)), 3000);
  });
  try {
    await Promise.race([rejected, timeout]);
  } finally {
    clearTimeout(timer);
  }
}

async function closeQuietly(...resources) {
  for (const resource of resources) {
    if (resource) await resource.close().catch(() => {});
  }
}

async function main() {
  const nodeCommandConnection = await connect(credentials.nodeCommand);
  const nodeCommandChannel = await nodeCommandConnection.createChannel();
  nodeCommandChannel.on('error', () => {});
  await nodeCommandChannel.assertExchange(commandExchange, 'direct', { durable: false });
  await nodeCommandChannel.assertQueue(commandQueue, { durable: false });
  await nodeCommandChannel.bindQueue(commandQueue, commandExchange, 'reserve');

  const spatialCommandConnection = await connect(credentials.spatialCommand);
  const spatialCommandChannel = await spatialCommandConnection.createConfirmChannel();
  spatialCommandChannel.on('error', () => {});

  const receivedCommand = new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error('command delivery timed out')), 5000);
    nodeCommandChannel.consume(commandQueue, (message) => {
      if (!message) return;
      clearTimeout(timer);
      nodeCommandChannel.ack(message);
      resolve(JSON.parse(message.content.toString('utf8')));
    }, { noAck: false }).catch(reject);
  });

  spatialCommandChannel.publish(commandExchange, 'reserve', Buffer.from(JSON.stringify({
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
      channel.publish(commandExchange, 'reserve', Buffer.from('forbidden'));
      await channel.waitForConfirms();
    } finally {
      await channel.close().catch(() => {});
    }
  });
  console.log('HYRXMQ_EPOCH_COMMAND_ACL=PASS (Node command identity cannot write)');

  await expectDenied('write-only spatial command identity cannot consume', async () => {
    const channel = await spatialCommandConnection.createChannel();
    channel.on('error', () => {});
    try {
      await channel.consume(commandQueue, () => {});
    } finally {
      await channel.close().catch(() => {});
    }
  });
  console.log('HYRXMQ_EPOCH_COMMAND_ACL=PASS (spatial command identity cannot read)');

  const nodeReplyConnection = await connect(credentials.nodeReply);
  const nodeReplyChannel = await nodeReplyConnection.createConfirmChannel();
  nodeReplyChannel.on('error', () => {});
  await nodeReplyChannel.assertExchange(replyExchange, 'direct', { durable: false });
  await nodeReplyChannel.assertQueue(replyQueue, { durable: false });
  await nodeReplyChannel.bindQueue(replyQueue, replyExchange, 'reply');

  const spatialReplyConnection = await connect(credentials.spatialReply);
  const spatialReplyChannel = await spatialReplyConnection.createChannel();
  spatialReplyChannel.on('error', () => {});
  const receivedReply = new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error('reply delivery timed out')), 5000);
    spatialReplyChannel.consume(replyQueue, (message) => {
      if (!message) return;
      clearTimeout(timer);
      spatialReplyChannel.ack(message);
      resolve(message.content.toString('utf8'));
    }, { noAck: false }).catch(reject);
  });

  nodeReplyChannel.publish(replyExchange, 'reply', Buffer.from('epoch-authority-reply'), {
    contentType: 'text/plain',
    correlationId: 'authz-probe-001',
  });
  await nodeReplyChannel.waitForConfirms();
  assert.equal(await receivedReply, 'epoch-authority-reply');
  console.log('HYRXMQ_EPOCH_REPLY_WRITE_TO_READ=PASS');

  await expectDenied('read-only spatial reply identity cannot publish', async () => {
    const channel = await spatialReplyConnection.createConfirmChannel();
    channel.on('error', () => {});
    try {
      channel.publish(replyExchange, 'reply', Buffer.from('forbidden'));
      await channel.waitForConfirms();
    } finally {
      await channel.close().catch(() => {});
    }
  });
  console.log('HYRXMQ_EPOCH_REPLY_ACL=PASS (spatial reply identity cannot write)');

  await expectDenied('write-only Node reply identity cannot consume', async () => {
    const channel = await nodeReplyConnection.createChannel();
    channel.on('error', () => {});
    try {
      await channel.consume(replyQueue, () => {});
    } finally {
      await channel.close().catch(() => {});
    }
  });
  console.log('HYRXMQ_EPOCH_REPLY_ACL=PASS (Node reply identity cannot read)');

  // Same exchange/queue names in separate vhosts must denote separate resources.
  await nodeReplyChannel.assertQueue(isolationQueue, { durable: false });
  await nodeReplyChannel.bindQueue(isolationQueue, replyExchange, isolationQueue);
  nodeReplyChannel.publish(replyExchange, isolationQueue, Buffer.from('private-vhost-message'));
  await nodeReplyChannel.waitForConfirms();

  await nodeCommandChannel.assertExchange(replyExchange, 'direct', { durable: false });
  const nodeCommandIsolationQueue = await nodeCommandChannel.assertQueue(isolationQueue, { durable: false });
  assert.equal(nodeCommandIsolationQueue.queue, isolationQueue);
  await nodeCommandChannel.bindQueue(isolationQueue, replyExchange, isolationQueue);
  const isolated = await nodeCommandChannel.get(isolationQueue, { noAck: true });
  assert.equal(isolated, false);
  console.log('HYRXMQ_EPOCH_VHOST_ISOLATION=PASS');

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
