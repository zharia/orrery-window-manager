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

function withTimeout(promise, label, milliseconds = 5000) {
  let timer;
  return Promise.race([
    promise,
    new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error(`${label} timed out after ${milliseconds}ms`)), milliseconds);
    }),
  ]).finally(() => clearTimeout(timer));
}

async function connect(identity) {
  const connection = await withTimeout(amqp.connect({
    protocol: 'amqp',
    hostname: host,
    port,
    username: identity.username,
    password: identity.password,
    vhost: identity.vhost,
    heartbeat: 10,
  }), `connect ${identity.username}`);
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
    if (!resource) continue;
    await withTimeout(resource.close(), 'close AMQP resource', 2000).catch((error) => {
      console.warn(`HYRXMQ_EPOCH_AUTHZ_CLOSE_WARNING: ${error.message}`);
    });
  }
}

async function main() {
  console.log('HYRXMQ_EPOCH_AUTHZ: connect command identities');
  const nodeCommandConnection = await connect(credentials.nodeCommand);
  const nodeCommandChannel = await withTimeout(nodeCommandConnection.createChannel(), 'create Node command channel');
  nodeCommandChannel.on('error', () => {});
  await withTimeout(nodeCommandChannel.assertExchange(commandExchange, 'direct', { durable: false }), 'declare command exchange');
  await withTimeout(nodeCommandChannel.assertQueue(commandQueue, { durable: false }), 'declare command queue');
  await withTimeout(nodeCommandChannel.bindQueue(commandQueue, commandExchange, 'reserve'), 'bind command queue');

  const spatialCommandConnection = await connect(credentials.spatialCommand);
  const spatialCommandChannel = await withTimeout(spatialCommandConnection.createConfirmChannel(), 'create spatial command channel');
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
  await withTimeout(spatialCommandChannel.waitForConfirms(), 'confirm spatial command publish');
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

  console.log('HYRXMQ_EPOCH_AUTHZ: connect reply identities');
  const nodeReplyConnection = await connect(credentials.nodeReply);
  const nodeReplyChannel = await withTimeout(nodeReplyConnection.createConfirmChannel(), 'create Node reply channel');
  nodeReplyChannel.on('error', () => {});
  await withTimeout(nodeReplyChannel.assertExchange(replyExchange, 'direct', { durable: false }), 'declare reply exchange');
  await withTimeout(nodeReplyChannel.assertQueue(replyQueue, { durable: false }), 'declare reply queue');
  await withTimeout(nodeReplyChannel.bindQueue(replyQueue, replyExchange, 'reply'), 'bind reply queue');

  const spatialReplyConnection = await connect(credentials.spatialReply);
  const spatialReplyChannel = await withTimeout(spatialReplyConnection.createChannel(), 'create spatial reply channel');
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
  await withTimeout(nodeReplyChannel.waitForConfirms(), 'confirm Node reply publish');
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

  // ACL denials can close the entire AMQP connection. Use fresh, least-privilege
  // connections for the vhost-isolation proof rather than reusing those channels.
  const nodeReplyIsolationConnection = await connect(credentials.nodeReply);
  const nodeReplyIsolationChannel = await withTimeout(nodeReplyIsolationConnection.createConfirmChannel(), 'create reply isolation channel');
  nodeReplyIsolationChannel.on('error', () => {});
  await withTimeout(nodeReplyIsolationChannel.assertExchange(replyExchange, 'direct', { durable: false }), 'declare reply isolation exchange');
  await withTimeout(nodeReplyIsolationChannel.assertQueue(isolationQueue, { durable: false }), 'declare reply isolation queue');
  await withTimeout(nodeReplyIsolationChannel.bindQueue(isolationQueue, replyExchange, isolationQueue), 'bind reply isolation queue');
  nodeReplyIsolationChannel.publish(replyExchange, isolationQueue, Buffer.from('private-vhost-message'));
  await withTimeout(nodeReplyIsolationChannel.waitForConfirms(), 'confirm isolated reply publish');

  const nodeCommandIsolationConnection = await connect(credentials.nodeCommand);
  const nodeCommandIsolationChannel = await withTimeout(nodeCommandIsolationConnection.createChannel(), 'create command isolation channel');
  nodeCommandIsolationChannel.on('error', () => {});
  await withTimeout(nodeCommandIsolationChannel.assertExchange(replyExchange, 'direct', { durable: false }), 'declare command-side isolation exchange');
  const nodeCommandIsolationQueue = await withTimeout(nodeCommandIsolationChannel.assertQueue(isolationQueue, { durable: false }), 'declare command-side isolation queue');
  assert.equal(nodeCommandIsolationQueue.queue, isolationQueue);
  await withTimeout(nodeCommandIsolationChannel.bindQueue(isolationQueue, replyExchange, isolationQueue), 'bind command-side isolation queue');
  const isolated = await withTimeout(nodeCommandIsolationChannel.get(isolationQueue, { noAck: true }), 'read command-side isolation queue');
  assert.equal(isolated, false);
  console.log('HYRXMQ_EPOCH_VHOST_ISOLATION=PASS');

  console.log('HYRXMQ_EPOCH_AUTHZ: closing AMQP resources');
  await closeQuietly(
    spatialReplyChannel,
    spatialCommandChannel,
    nodeCommandChannel,
    nodeReplyChannel,
    nodeReplyIsolationChannel,
    nodeCommandIsolationChannel,
    spatialCommandConnection,
    nodeCommandConnection,
    spatialReplyConnection,
    nodeReplyConnection,
    nodeReplyIsolationConnection,
    nodeCommandIsolationConnection,
  );
  console.log('HYRXMQ_EPOCH_AUTHZ_CONTRACT=PASS');
}

main().catch((error) => {
  console.error('HYRXMQ_EPOCH_AUTHZ_CONTRACT=FAIL');
  console.error(error?.stack ?? error);
  process.exitCode = 1;
});
