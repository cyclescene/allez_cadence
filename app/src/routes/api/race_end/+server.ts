import { createSensorClient } from "$lib/grpc/sensorClient";
import { json, type RequestHandler } from "@sveltejs/kit";


export const POST: RequestHandler = async () => {
  try {
    const client = createSensorClient();
    const call = client.raceEnded({});
    const response = await call.response;
    return json({ success: response.success });
  } catch (e) {
    return json({ error: String(e), status: 500 });
  }
};
