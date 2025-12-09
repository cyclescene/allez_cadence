import { json, type RequestHandler } from "@sveltejs/kit";
import { createSensorClient } from "$lib/grpc/sensorClient";

export const POST: RequestHandler = async () => {
  try {
    const client = createSensorClient();
    const call = client.startScan({});
    const response = await call.response;
    return json({ sensors: response.sensor });
  } catch (e) {
    return json({ error: String(e), status: 500 });
  }
}
