import { AllezCadenceClient } from "../../../gen/sensor.client";
import { GrpcTransport } from "@protobuf-ts/grpc-transport";
import * as grpc from "@grpc/grpc-js";

export function createSensorClient() {
  const transport = new GrpcTransport({
    host: "localhost:50051",
    channelCredentials: grpc.credentials.createInsecure(),
  })
  return new AllezCadenceClient(transport);
}
