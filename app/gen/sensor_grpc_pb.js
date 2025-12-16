// GENERATED CODE -- DO NOT EDIT!

'use strict';
var grpc = require('grpc');
var sensor_pb = require('./sensor_pb.js');

function serialize_sensor_EventSubscriptionRequest(arg) {
  if (!(arg instanceof sensor_pb.EventSubscriptionRequest)) {
    throw new Error('Expected argument of type sensor.EventSubscriptionRequest');
  }
  return Buffer.from(arg.serializeBinary());
}

function deserialize_sensor_EventSubscriptionRequest(buffer_arg) {
  return sensor_pb.EventSubscriptionRequest.deserializeBinary(new Uint8Array(buffer_arg));
}

function serialize_sensor_EventSubscriptionResponse(arg) {
  if (!(arg instanceof sensor_pb.EventSubscriptionResponse)) {
    throw new Error('Expected argument of type sensor.EventSubscriptionResponse');
  }
  return Buffer.from(arg.serializeBinary());
}

function deserialize_sensor_EventSubscriptionResponse(buffer_arg) {
  return sensor_pb.EventSubscriptionResponse.deserializeBinary(new Uint8Array(buffer_arg));
}

function serialize_sensor_RaceRequest(arg) {
  if (!(arg instanceof sensor_pb.RaceRequest)) {
    throw new Error('Expected argument of type sensor.RaceRequest');
  }
  return Buffer.from(arg.serializeBinary());
}

function deserialize_sensor_RaceRequest(buffer_arg) {
  return sensor_pb.RaceRequest.deserializeBinary(new Uint8Array(buffer_arg));
}

function serialize_sensor_RaceResponse(arg) {
  if (!(arg instanceof sensor_pb.RaceResponse)) {
    throw new Error('Expected argument of type sensor.RaceResponse');
  }
  return Buffer.from(arg.serializeBinary());
}

function deserialize_sensor_RaceResponse(buffer_arg) {
  return sensor_pb.RaceResponse.deserializeBinary(new Uint8Array(buffer_arg));
}

function serialize_sensor_SensorConnectRequest(arg) {
  if (!(arg instanceof sensor_pb.SensorConnectRequest)) {
    throw new Error('Expected argument of type sensor.SensorConnectRequest');
  }
  return Buffer.from(arg.serializeBinary());
}

function deserialize_sensor_SensorConnectRequest(buffer_arg) {
  return sensor_pb.SensorConnectRequest.deserializeBinary(new Uint8Array(buffer_arg));
}

function serialize_sensor_SensorConnectResponse(arg) {
  if (!(arg instanceof sensor_pb.SensorConnectResponse)) {
    throw new Error('Expected argument of type sensor.SensorConnectResponse');
  }
  return Buffer.from(arg.serializeBinary());
}

function deserialize_sensor_SensorConnectResponse(buffer_arg) {
  return sensor_pb.SensorConnectResponse.deserializeBinary(new Uint8Array(buffer_arg));
}

function serialize_sensor_SensorScanRequest(arg) {
  if (!(arg instanceof sensor_pb.SensorScanRequest)) {
    throw new Error('Expected argument of type sensor.SensorScanRequest');
  }
  return Buffer.from(arg.serializeBinary());
}

function deserialize_sensor_SensorScanRequest(buffer_arg) {
  return sensor_pb.SensorScanRequest.deserializeBinary(new Uint8Array(buffer_arg));
}

function serialize_sensor_SensorScanResponse(arg) {
  if (!(arg instanceof sensor_pb.SensorScanResponse)) {
    throw new Error('Expected argument of type sensor.SensorScanResponse');
  }
  return Buffer.from(arg.serializeBinary());
}

function deserialize_sensor_SensorScanResponse(buffer_arg) {
  return sensor_pb.SensorScanResponse.deserializeBinary(new Uint8Array(buffer_arg));
}

function serialize_sensor_SetCircumferenceRequest(arg) {
  if (!(arg instanceof sensor_pb.SetCircumferenceRequest)) {
    throw new Error('Expected argument of type sensor.SetCircumferenceRequest');
  }
  return Buffer.from(arg.serializeBinary());
}

function deserialize_sensor_SetCircumferenceRequest(buffer_arg) {
  return sensor_pb.SetCircumferenceRequest.deserializeBinary(new Uint8Array(buffer_arg));
}

function serialize_sensor_SetCircumferenceResponse(arg) {
  if (!(arg instanceof sensor_pb.SetCircumferenceResponse)) {
    throw new Error('Expected argument of type sensor.SetCircumferenceResponse');
  }
  return Buffer.from(arg.serializeBinary());
}

function deserialize_sensor_SetCircumferenceResponse(buffer_arg) {
  return sensor_pb.SetCircumferenceResponse.deserializeBinary(new Uint8Array(buffer_arg));
}

function serialize_sensor_SetSensorNameRequest(arg) {
  if (!(arg instanceof sensor_pb.SetSensorNameRequest)) {
    throw new Error('Expected argument of type sensor.SetSensorNameRequest');
  }
  return Buffer.from(arg.serializeBinary());
}

function deserialize_sensor_SetSensorNameRequest(buffer_arg) {
  return sensor_pb.SetSensorNameRequest.deserializeBinary(new Uint8Array(buffer_arg));
}

function serialize_sensor_SetSensorNameResponse(arg) {
  if (!(arg instanceof sensor_pb.SetSensorNameResponse)) {
    throw new Error('Expected argument of type sensor.SetSensorNameResponse');
  }
  return Buffer.from(arg.serializeBinary());
}

function deserialize_sensor_SetSensorNameResponse(buffer_arg) {
  return sensor_pb.SetSensorNameResponse.deserializeBinary(new Uint8Array(buffer_arg));
}

function serialize_sensor_StopSubscriptionRequest(arg) {
  if (!(arg instanceof sensor_pb.StopSubscriptionRequest)) {
    throw new Error('Expected argument of type sensor.StopSubscriptionRequest');
  }
  return Buffer.from(arg.serializeBinary());
}

function deserialize_sensor_StopSubscriptionRequest(buffer_arg) {
  return sensor_pb.StopSubscriptionRequest.deserializeBinary(new Uint8Array(buffer_arg));
}

function serialize_sensor_StopSubscriptionResponse(arg) {
  if (!(arg instanceof sensor_pb.StopSubscriptionResponse)) {
    throw new Error('Expected argument of type sensor.StopSubscriptionResponse');
  }
  return Buffer.from(arg.serializeBinary());
}

function deserialize_sensor_StopSubscriptionResponse(buffer_arg) {
  return sensor_pb.StopSubscriptionResponse.deserializeBinary(new Uint8Array(buffer_arg));
}


var AllezCadenceService = exports.AllezCadenceService = {
  startScan: {
    path: '/sensor.AllezCadence/StartScan',
    requestStream: false,
    responseStream: false,
    requestType: sensor_pb.SensorScanRequest,
    responseType: sensor_pb.SensorScanResponse,
    requestSerialize: serialize_sensor_SensorScanRequest,
    requestDeserialize: deserialize_sensor_SensorScanRequest,
    responseSerialize: serialize_sensor_SensorScanResponse,
    responseDeserialize: deserialize_sensor_SensorScanResponse,
  },
  sensorConnect: {
    path: '/sensor.AllezCadence/SensorConnect',
    requestStream: false,
    responseStream: false,
    requestType: sensor_pb.SensorConnectRequest,
    responseType: sensor_pb.SensorConnectResponse,
    requestSerialize: serialize_sensor_SensorConnectRequest,
    requestDeserialize: deserialize_sensor_SensorConnectRequest,
    responseSerialize: serialize_sensor_SensorConnectResponse,
    responseDeserialize: deserialize_sensor_SensorConnectResponse,
  },
  sensorDisconnect: {
    path: '/sensor.AllezCadence/SensorDisconnect',
    requestStream: false,
    responseStream: false,
    requestType: sensor_pb.SensorConnectRequest,
    responseType: sensor_pb.SensorConnectResponse,
    requestSerialize: serialize_sensor_SensorConnectRequest,
    requestDeserialize: deserialize_sensor_SensorConnectRequest,
    responseSerialize: serialize_sensor_SensorConnectResponse,
    responseDeserialize: deserialize_sensor_SensorConnectResponse,
  },
  setCircumference: {
    path: '/sensor.AllezCadence/SetCircumference',
    requestStream: false,
    responseStream: false,
    requestType: sensor_pb.SetCircumferenceRequest,
    responseType: sensor_pb.SetCircumferenceResponse,
    requestSerialize: serialize_sensor_SetCircumferenceRequest,
    requestDeserialize: deserialize_sensor_SetCircumferenceRequest,
    responseSerialize: serialize_sensor_SetCircumferenceResponse,
    responseDeserialize: deserialize_sensor_SetCircumferenceResponse,
  },
  setSensorName: {
    path: '/sensor.AllezCadence/SetSensorName',
    requestStream: false,
    responseStream: false,
    requestType: sensor_pb.SetSensorNameRequest,
    responseType: sensor_pb.SetSensorNameResponse,
    requestSerialize: serialize_sensor_SetSensorNameRequest,
    requestDeserialize: deserialize_sensor_SetSensorNameRequest,
    responseSerialize: serialize_sensor_SetSensorNameResponse,
    responseDeserialize: deserialize_sensor_SetSensorNameResponse,
  },
  eventSubscription: {
    path: '/sensor.AllezCadence/EventSubscription',
    requestStream: false,
    responseStream: true,
    requestType: sensor_pb.EventSubscriptionRequest,
    responseType: sensor_pb.EventSubscriptionResponse,
    requestSerialize: serialize_sensor_EventSubscriptionRequest,
    requestDeserialize: deserialize_sensor_EventSubscriptionRequest,
    responseSerialize: serialize_sensor_EventSubscriptionResponse,
    responseDeserialize: deserialize_sensor_EventSubscriptionResponse,
  },
  stopSubscription: {
    path: '/sensor.AllezCadence/StopSubscription',
    requestStream: false,
    responseStream: false,
    requestType: sensor_pb.StopSubscriptionRequest,
    responseType: sensor_pb.StopSubscriptionResponse,
    requestSerialize: serialize_sensor_StopSubscriptionRequest,
    requestDeserialize: deserialize_sensor_StopSubscriptionRequest,
    responseSerialize: serialize_sensor_StopSubscriptionResponse,
    responseDeserialize: deserialize_sensor_StopSubscriptionResponse,
  },
  watchRace: {
    path: '/sensor.AllezCadence/WatchRace',
    requestStream: false,
    responseStream: true,
    requestType: sensor_pb.RaceRequest,
    responseType: sensor_pb.RaceResponse,
    requestSerialize: serialize_sensor_RaceRequest,
    requestDeserialize: deserialize_sensor_RaceRequest,
    responseSerialize: serialize_sensor_RaceResponse,
    responseDeserialize: deserialize_sensor_RaceResponse,
  },
};

exports.AllezCadenceClient = grpc.makeGenericClientConstructor(AllezCadenceService, 'AllezCadence');
