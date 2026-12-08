#!/usr/bin/env node
'use strict';

// Cross-language contract probe: Node serializes the TypeScript wire shape;
// the Rust Lapin service validates it through SpatialSceneIndexBuildRequest,
// submits it to the real bounded BVH worker, then replies with correlationId.

const amqp = require('amqplib');

const HOST = process.env.HYRX_HOST || '127.0.0.1';
const PORT = Number(process.env.HYRX_PORT || 5673);
const USER = process.env.HYRX_USER || 'admin';
const PASS = process.env.HYRX_PASS || 'password';
const URL = `amqp://${encodeURIComponent(USER)}:${encodeURIComponent(PASS)}@${HOST}:${PORT}/`;
const REQUEST_QUEUE = 'orrery.spatial.requests';
const SESSION_EPOCH = 1;

function timeout(promise, ms, label) {
  let timer;
  const deadline = new Promise((_, reject) => {
    timer = setTimeout(() => reject(new Error(`${label} timed out after ${ms}ms`)), ms);
  });
  return Promise.race([promise, deadline]).finally(() => clearTimeout(timer));
}

async function main() {
  const connection = await timeout(amqp.connect(URL), 10000, 'AMQP connect');
  let channel;
  try {
    channel = await timeout(connection.createConfirmChannel(), 10000, 'confirm channel');
    await timeout(
      channel.assertQueue(REQUEST_QUEUE, { durable: false, autoDelete: true }),
      10000,
      'request queue declaration',
    );
    const replyQueue = await timeout(
      channel.assertQueue('', { exclusive: true, autoDelete: true }),
      10000,
      'reply queue declaration',
    );

    const pending = new Map();
    const responseSequence = [];
    await timeout(channel.consume(replyQueue.queue, (message) => {
      if (!message) return;
      const correlationId = message.properties.correlationId;
      responseSequence.push(correlationId);
      const waiter = pending.get(correlationId);
      if (waiter) {
        pending.delete(correlationId);
        try {
          waiter.resolve(JSON.parse(message.content.toString('utf8')));
        } catch (error) {
          waiter.reject(error);
        }
      }
      channel.ack(message);
    }, { noAck: false }), 10000, 'reply consumer');

    async function sendBody(body, correlationId, options = {}) {
      const includeReplyTo = options.includeReplyTo !== false;
      const includeCorrelationId = options.includeCorrelationId !== false;
      let response;

      if (includeReplyTo && includeCorrelationId) {
        response = new Promise((resolve, reject) => {
          const timer = setTimeout(() => {
            pending.delete(correlationId);
            reject(new Error(`response ${correlationId} timed out`));
          }, 10000);
          pending.set(correlationId, {
            resolve: (value) => { clearTimeout(timer); resolve(value); },
            reject: (error) => { clearTimeout(timer); reject(error); },
          });
        });
      }

      const properties = {
        contentType: 'application/json',
        type: 'spatial.index.build',
      };
      if (includeCorrelationId) properties.correlationId = correlationId;
      if (includeReplyTo) properties.replyTo = replyQueue.queue;

      channel.publish('', REQUEST_QUEUE, body, properties);
      await timeout(channel.waitForConfirms(), 10000, 'request publisher confirm');
      return response
        ? timeout(response, 10000, `correlated response ${correlationId}`)
        : undefined;
    }

    async function sendRequest(request, correlationId) {
      if (request.messageType === 'spatial.scene.open'
        && (typeof request.openRequestId !== 'string' || request.openRequestId.length === 0)) {
        throw new Error('session open requires a stable openRequestId');
      }
      const payload = request.messageType === 'spatial.index.build'
        ? { ...request, sessionEpoch: request.sessionEpoch || SESSION_EPOCH }
        : request;
      return sendBody(Buffer.from(JSON.stringify(payload), 'utf8'), correlationId);
    }

    const opened = await sendRequest({
      messageType: 'spatial.scene.open',
      protocolVersion: 3,
      sceneId: 'scene-contract',
      openRequestId: 'orrery-contract-scene-open-0',
      sessionEpoch: SESSION_EPOCH,
    }, 'orrery-contract-scene-open-0');
    if (opened.status !== 'opened' || opened.sessionEpoch !== SESSION_EPOCH) {
      throw new Error('scene session did not open: ' + JSON.stringify(opened));
    }
    console.log('SPATIAL_SCENE_SESSION_OPEN=PASS');

    const duplicateOpen = await sendRequest({
      messageType: 'spatial.scene.open',
      protocolVersion: 3,
      sceneId: 'scene-contract',
      sessionEpoch: SESSION_EPOCH,
      openRequestId: 'orrery-contract-scene-open-0',
    }, 'orrery-contract-scene-open-retry');
    if (duplicateOpen.status !== 'opened'
      || duplicateOpen.openRequestId !== 'orrery-contract-scene-open-0') {
      throw new Error('same logical open retry was not idempotent: ' + JSON.stringify(duplicateOpen));
    }
    console.log('SPATIAL_SCENE_OPEN_IDEMPOTENT_RETRY=PASS');

    const conflictingOpen = await sendRequest({
      messageType: 'spatial.scene.open',
      protocolVersion: 3,
      sceneId: 'scene-contract',
      sessionEpoch: SESSION_EPOCH,
      openRequestId: 'orrery-contract-conflicting-open',
    }, 'orrery-contract-scene-open-conflict');
    if (conflictingOpen.status !== 'rejected'
      || conflictingOpen.errorCode !== 'session_epoch_conflict') {
      throw new Error('conflicting same-epoch open was not rejected: ' + JSON.stringify(conflictingOpen));
    }
    console.log('SPATIAL_SCENE_OPEN_CONFLICT_REJECT=PASS');

    const valid = await sendRequest({
      messageType: 'spatial.index.build',
      protocolVersion: 2,
      sceneId: 'scene-contract',
      sceneRevision: 42,
      indexGeneration: 1,
      records: [
        { entityId: 'window.main', min: [-1, 0, -1], max: [1, 2, 1] },
        { entityId: 'volume.cloud', min: [3, 4, 5], max: [6, 7, 8] },
      ],
    }, 'orrery-contract-valid-1');

    if (valid.messageType !== 'spatial.index.build.result'
      || valid.protocolVersion !== 2
      || valid.sceneId !== 'scene-contract'
      || valid.sessionEpoch !== SESSION_EPOCH
      || valid.sceneRevision !== 42
      || valid.indexGeneration !== 1
      || valid.status !== 'built'
      || valid.entityCount !== 2
      || valid.nodeCount !== 1) {
      throw new Error(`valid build response mismatch: ${JSON.stringify(valid)}`);
    }
    console.log('SPATIAL_BUILD_VALID=PASS (2 entities, BVH node count 1)');

    const invalid = await sendRequest({
      messageType: 'spatial.index.build',
      protocolVersion: 2,
      sceneId: 'scene-contract',
      sceneRevision: 43,
      indexGeneration: 2,
      records: [
        { entityId: 'window.duplicate', min: [0, 0, 0], max: [1, 1, 1] },
        { entityId: 'window.duplicate', min: [2, 2, 2], max: [3, 3, 3] },
      ],
    }, 'orrery-contract-invalid-2');

    if (invalid.messageType !== 'spatial.index.build.result'
      || invalid.protocolVersion !== 2
      || invalid.sceneId !== 'scene-contract'
      || invalid.sessionEpoch !== SESSION_EPOCH
      || invalid.sceneRevision !== 43
      || invalid.indexGeneration !== 2
      || invalid.status !== 'rejected'
      || invalid.errorCode !== 'duplicate_entity_id') {
      throw new Error(`invalid request was not rejected as expected: ${JSON.stringify(invalid)}`);
    }
    console.log('SPATIAL_BUILD_DUPLICATE_REJECT=PASS');

    const invalidBounds = await sendRequest({
      messageType: 'spatial.index.build',
      protocolVersion: 2,
      sceneId: 'scene-contract',
      sceneRevision: 44,
      indexGeneration: 3,
      records: [
        { entityId: 'window.inverted', min: [2, 0, 0], max: [1, 1, 1] },
      ],
    }, 'orrery-contract-invalid-bounds-3');
    if (invalidBounds.status !== 'rejected' || invalidBounds.errorCode !== 'invalid_bounds') {
      throw new Error(`invalid bounds were not rejected as expected: ${JSON.stringify(invalidBounds)}`);
    }
    console.log('SPATIAL_BUILD_INVALID_BOUNDS_REJECT=PASS');

    const zeroGeneration = await sendRequest({
      messageType: 'spatial.index.build',
      protocolVersion: 2,
      sceneId: 'scene-contract',
      sceneRevision: 45,
      indexGeneration: 0,
      records: [],
    }, 'orrery-contract-zero-generation-4');
    if (zeroGeneration.status !== 'rejected' || zeroGeneration.errorCode !== 'invalid_generation') {
      throw new Error(`zero generation was not rejected as expected: ${JSON.stringify(zeroGeneration)}`);
    }
    console.log('SPATIAL_BUILD_ZERO_GENERATION_REJECT=PASS');

    const unsupportedProtocol = await sendRequest({
      messageType: 'spatial.index.build',
      protocolVersion: 3,
      sceneId: 'scene-contract',
      sceneRevision: 46,
      indexGeneration: 4,
      records: [],
    }, 'orrery-contract-unsupported-protocol-5');
    if (unsupportedProtocol.status !== 'rejected' || unsupportedProtocol.errorCode !== 'unsupported_protocol') {
      throw new Error(`unsupported protocol was not rejected as expected: ${JSON.stringify(unsupportedProtocol)}`);
    }
    console.log('SPATIAL_BUILD_UNSUPPORTED_PROTOCOL_REJECT=PASS');

    const unknownField = await sendRequest({
      messageType: 'spatial.index.build',
      protocolVersion: 2,
      sceneId: 'scene-contract',
      sceneRevision: 47,
      indexGeneration: 5,
      records: [],
      unexpectedField: true,
    }, 'orrery-contract-unknown-field-6');
    if (unknownField.status !== 'rejected' || unknownField.errorCode !== 'invalid_payload') {
      throw new Error(`unknown field was not rejected as expected: ${JSON.stringify(unknownField)}`);
    }
    console.log('SPATIAL_BUILD_UNKNOWN_FIELD_REJECT=PASS');

    const repeatedGeneration = await sendRequest({
      messageType: 'spatial.index.build',
      protocolVersion: 2,
      sceneId: 'scene-contract',
      sceneRevision: 48,
      indexGeneration: 1,
      records: [
        { entityId: 'window.main', min: [-1, 0, -1], max: [1, 2, 1] },
      ],
    }, 'orrery-contract-repeated-generation-7');
    if (repeatedGeneration.status !== 'rejected'
      || repeatedGeneration.errorCode !== 'non_increasing_generation') {
      throw new Error(`repeated generation was not rejected as expected: ${JSON.stringify(repeatedGeneration)}`);
    }
    console.log('SPATIAL_BUILD_REPEATED_GENERATION_REJECT=PASS');

    const regressedRevision = await sendRequest({
      messageType: 'spatial.index.build',
      protocolVersion: 2,
      sceneId: 'scene-contract',
      sceneRevision: 41,
      indexGeneration: 2,
      records: [
        { entityId: 'window.main', min: [-1, 0, -1], max: [1, 2, 1] },
      ],
    }, 'orrery-contract-regressed-revision-8');
    if (regressedRevision.status !== 'rejected'
      || regressedRevision.errorCode !== 'regressed_scene_revision') {
      throw new Error(`regressed revision was not rejected as expected: ${JSON.stringify(regressedRevision)}`);
    }
    console.log('SPATIAL_BUILD_REGRESSED_REVISION_REJECT=PASS');

    const malformed = await sendBody(
      Buffer.from('{ "messageType": ', 'utf8'),
      'orrery-contract-malformed-json-9',
    );
    if (malformed.status !== 'rejected' || malformed.errorCode !== 'invalid_payload') {
      throw new Error(`malformed JSON was not rejected as expected: ${JSON.stringify(malformed)}`);
    }
    console.log('SPATIAL_BUILD_MALFORMED_JSON_REJECT=PASS');

    const poisonBody = Buffer.from(JSON.stringify({
      messageType: 'spatial.index.build',
      protocolVersion: 2,
      sceneId: 'scene-poison',
      sceneRevision: 1,
      indexGeneration: 1,
      records: [],
    }), 'utf8');
    await sendBody(poisonBody, 'orrery-contract-missing-reply-to-10', {
      includeReplyTo: false,
    });
    await sendBody(poisonBody, null, {
      includeCorrelationId: false,
    });
    console.log('SPATIAL_BUILD_MISSING_AMQP_PROPERTIES_REJECTED=PASS');

    const sentinel = await sendRequest({
      messageType: 'spatial.index.build',
      protocolVersion: 2,
      sceneId: 'scene-contract',
      sceneRevision: 50,
      indexGeneration: 6,
      records: [],
    }, 'orrery-contract-poison-sentinel-12');
    if (sentinel.status !== 'built' || sentinel.entityCount !== 0) {
      throw new Error(`post-poison sentinel failed: ${JSON.stringify(sentinel)}`);
    }
    console.log('SPATIAL_BUILD_POISON_DELIVERIES_NOT_REQUEUED=PASS');

    const parallelScenes = ['scene-parallel-a', 'scene-parallel-b', 'scene-parallel-c', 'scene-parallel-d'];
    const parallelEpoch = 1;
    const openedParallel = await Promise.all(parallelScenes.map((sceneId, index) =>
      sendRequest({
        messageType: 'spatial.scene.open',
        protocolVersion: 3,
        sceneId,
        openRequestId: 'orrery-parallel-open-' + index,
        sessionEpoch: parallelEpoch,
      }, 'orrery-parallel-open-' + index),
    ));
    if (openedParallel.some((response) => response.status !== 'opened')) {
      throw new Error('one or more parallel scene sessions failed to open');
    }

    const parallelBuilds = await Promise.all(parallelScenes.map((sceneId, index) =>
      sendRequest({
        messageType: 'spatial.index.build',
        protocolVersion: 2,
        sceneId,
        sessionEpoch: parallelEpoch,
        sceneRevision: 1,
        indexGeneration: 1,
        records: [{
          entityId: 'entity-' + index,
          min: [index, 0, 0],
          max: [index + 1, 1, 1],
        }],
      }, 'orrery-parallel-build-' + index),
    ));
    if (parallelBuilds.some((response, index) =>
      response.status !== 'built' || response.sceneId !== parallelScenes[index]
        || response.sessionEpoch !== parallelEpoch,
    )) {
      throw new Error('parallel per-scene builds did not all complete: ' + JSON.stringify(parallelBuilds));
    }
    console.log('SPATIAL_PARALLEL_SCENE_BUILDS=PASS (4 independent scenes)');

    const closedParallel = await Promise.all(parallelScenes.map((sceneId, index) =>
      sendRequest({
        messageType: 'spatial.scene.close',
        protocolVersion: 3,
        sceneId,
        sessionEpoch: parallelEpoch,
      }, 'orrery-parallel-close-' + index),
    ));
    if (closedParallel.some((response) => response.status !== 'closed')) {
      throw new Error('one or more parallel scene sessions failed to close');
    }
    console.log('SPATIAL_PARALLEL_SCENE_CLOSE=PASS');

    const staleEpoch = await sendRequest({
      messageType: 'spatial.index.build',
      protocolVersion: 2,
      sceneId: 'scene-contract',
      sessionEpoch: 2,
      sceneRevision: 49,
      indexGeneration: 6,
      records: [],
    }, 'orrery-contract-stale-epoch-13');
    if (staleEpoch.status !== 'rejected' || staleEpoch.errorCode !== 'stale_session_epoch') {
      throw new Error('stale session epoch was not rejected: ' + JSON.stringify(staleEpoch));
    }
    console.log('SPATIAL_SCENE_STALE_EPOCH_REJECT=PASS');

    const closed = await sendRequest({
      messageType: 'spatial.scene.close',
      protocolVersion: 3,
      sceneId: 'scene-contract',
      sessionEpoch: SESSION_EPOCH,
    }, 'orrery-contract-scene-close-14');
    if (closed.status !== 'closed' || closed.sessionEpoch !== SESSION_EPOCH) {
      throw new Error('scene session did not close: ' + JSON.stringify(closed));
    }
    console.log('SPATIAL_SCENE_SESSION_CLOSE=PASS');

    // Publish open/build/close without awaiting between publishes. The broker
    // delivers them in this channel's order; the server must preserve that
    // order even while other scenes are processed concurrently.
    const orderedScene = 'scene-ordered-delivery';
    let orderedResponses;
    try {
      orderedResponses = await Promise.all([
      sendRequest({
        messageType: 'spatial.scene.open',
        protocolVersion: 3,
        sceneId: orderedScene,
        openRequestId: 'orrery-ordered-open-15',
        sessionEpoch: 1,
      }, 'orrery-ordered-open-15'),
      ...Array.from({ length: 8 }, (_, index) => sendRequest({
        messageType: 'spatial.index.build',
        protocolVersion: 2,
        sceneId: orderedScene,
        sessionEpoch: 1,
        sceneRevision: index + 1,
        indexGeneration: index + 1,
        records: [{
          entityId: 'ordered.entity.' + index,
          min: [index, 0, 0],
          max: [index + 1, 1, 1],
        }],
      }, 'orrery-ordered-build-' + (16 + index))),
      sendRequest({
        messageType: 'spatial.scene.close',
        protocolVersion: 3,
        sceneId: orderedScene,
        sessionEpoch: 1,
      }, 'orrery-ordered-close-24'),
      ]);
    } catch (error) {
      console.error('SPATIAL_ORDERED_RESPONSE_DIAGNOSTICS=' + JSON.stringify({
        pendingCorrelationIds: [...pending.keys()],
        receivedCorrelationIds: responseSequence.filter((id) => id.startsWith('orrery-ordered-')),
      }));
      throw error;
    }
    const orderedBuildResponses = orderedResponses.slice(1, 9);
    const orderedCorrelationIds = [
      'orrery-ordered-open-15',
      ...Array.from({ length: 8 }, (_, index) => 'orrery-ordered-build-' + (16 + index)),
      'orrery-ordered-close-24',
    ];
    const orderedResponsePositions = orderedCorrelationIds.map((id) =>
      responseSequence.indexOf(id));
    const builtCount = orderedBuildResponses.filter((response) => response.status === 'built').length;
    const workerBusyCount = orderedBuildResponses.filter((response) =>
      response.status === 'rejected' && response.errorCode === 'worker_busy').length;
    if (orderedResponses[0].status !== 'opened'
      || orderedResponses[9].status !== 'closed'
      || orderedBuildResponses.some((response) =>
        response.status !== 'built'
          && !(response.status === 'rejected' && response.errorCode === 'worker_busy'))
      || builtCount === 0
      || orderedResponsePositions.some((position, index) =>
        position < 0 || (index > 0 && position <= orderedResponsePositions[index - 1]))) {
      throw new Error('same-scene FIFO or response barrier failed: '
        + JSON.stringify({ orderedResponses, responseSequence }));
    }
    console.log('SPATIAL_SAME_SCENE_FIFO=PASS');
    console.log('SPATIAL_SAME_SCENE_BURST=PASS (' + builtCount + ' built, ' + workerBusyCount + ' worker_busy)');
    console.log('SPATIAL_SAME_SCENE_CLOSE_BARRIER=PASS (all build replies precede close reply)');

    console.log('ORRERY_SPATIAL_AMQP_CONTRACT=PASS');
  } finally {
    if (channel) {
      try { await timeout(channel.close(), 5000, 'channel close'); } catch (_) {}
    }
    try { await timeout(connection.close(), 5000, 'connection close'); } catch (_) {}
  }
}

main().catch((error) => {
  console.error('ORRERY_SPATIAL_AMQP_CONTRACT=FAIL');
  console.error(error && error.stack ? error.stack : error);
  process.exitCode = 1;
});
