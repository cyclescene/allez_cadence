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
};

exports.SensorClient = grpc.makeGenericClientConstructor(SensorService, 'Sensor');
