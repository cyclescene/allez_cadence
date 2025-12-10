// GENERATED CODE -- DO NOT EDIT!

'use strict';
var grpc = require('grpc');
var sensor_pb = require('./sensor_pb.js');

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

function serialize_sensor_SpeedSubscriptionRequest(arg) {
  if (!(arg instanceof sensor_pb.SpeedSubscriptionRequest)) {
    throw new Error('Expected argument of type sensor.SpeedSubscriptionRequest');
  }
  return Buffer.from(arg.serializeBinary());
}

function deserialize_sensor_SpeedSubscriptionRequest(buffer_arg) {
  return sensor_pb.SpeedSubscriptionRequest.deserializeBinary(new Uint8Array(buffer_arg));
}

function serialize_sensor_SpeedSubscriptionResponse(arg) {
  if (!(arg instanceof sensor_pb.SpeedSubscriptionResponse)) {
    throw new Error('Expected argument of type sensor.SpeedSubscriptionResponse');
  }
  return Buffer.from(arg.serializeBinary());
}

function deserialize_sensor_SpeedSubscriptionResponse(buffer_arg) {
  return sensor_pb.SpeedSubscriptionResponse.deserializeBinary(new Uint8Array(buffer_arg));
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


var SensorService = exports.SensorService = {
  startScan: {
    path: '/sensor.Sensor/StartScan',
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
    path: '/sensor.Sensor/SensorConnect',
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
    path: '/sensor.Sensor/SensorDisconnect',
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
    path: '/sensor.Sensor/SetCircumference',
    requestStream: false,
    responseStream: false,
    requestType: sensor_pb.SetCircumferenceRequest,
    responseType: sensor_pb.SetCircumferenceResponse,
    requestSerialize: serialize_sensor_SetCircumferenceRequest,
    requestDeserialize: deserialize_sensor_SetCircumferenceRequest,
    responseSerialize: serialize_sensor_SetCircumferenceResponse,
    responseDeserialize: deserialize_sensor_SetCircumferenceResponse,
  },
  speedSubscription: {
    path: '/sensor.Sensor/SpeedSubscription',
    requestStream: false,
    responseStream: true,
    requestType: sensor_pb.SpeedSubscriptionRequest,
    responseType: sensor_pb.SpeedSubscriptionResponse,
    requestSerialize: serialize_sensor_SpeedSubscriptionRequest,
    requestDeserialize: deserialize_sensor_SpeedSubscriptionRequest,
    responseSerialize: serialize_sensor_SpeedSubscriptionResponse,
    responseDeserialize: deserialize_sensor_SpeedSubscriptionResponse,
  },
  stopSubscription: {
    path: '/sensor.Sensor/StopSubscription',
    requestStream: false,
    responseStream: false,
    requestType: sensor_pb.StopSubscriptionRequest,
    responseType: sensor_pb.StopSubscriptionResponse,
    requestSerialize: serialize_sensor_StopSubscriptionRequest,
    requestDeserialize: deserialize_sensor_StopSubscriptionRequest,
    responseSerialize: serialize_sensor_StopSubscriptionResponse,
    responseDeserialize: deserialize_sensor_StopSubscriptionResponse,
  },
};

exports.SensorClient = grpc.makeGenericClientConstructor(SensorService, 'Sensor');
