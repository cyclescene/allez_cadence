import { json, type RequestHandler } from "@sveltejs/kit";
import { createSensorClient } from "$lib/grpc/sensorClient";

type SensorConnectRequest = {
  name: string;
  id: string;
};

export const POST: RequestHandler = async ({ request }) => {
  try {
    const body = await request.json() as SensorConnectRequest;
    const client = createSensorClient();
    const call = client.sensorDisconnect({
      sensor: {
        name: body.name,
        id: body.id,
      },
    });
    const response = await call.response;
    return json({ success: response.success });
  } catch (e) {
    return json({ error: String(e), status: 500 });
  }
}
