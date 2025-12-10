import { createSensorClient } from "$lib/grpc/sensorClient";
import { json } from "@sveltejs/kit";

export const POST = async () => {
  try {
    const client = createSensorClient();
    const call = client.stopSubscription({});

    const response = await call.response;
    return json({ success: response.success });
  } catch (e) {
    return json({ error: String(e), status: 500 });
  }
};
