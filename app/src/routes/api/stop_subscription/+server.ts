import { json, type RequestHandler } from "@sveltejs/kit";
import { createSensorClient } from "$lib/grpc/sensorClient";

export const POST: RequestHandler = async () => {
  try {
    const client = createSensorClient();
    await client.stopSubscription({});
    return json({ success: true });
  } catch (e) {
    console.error("Error stopping subscription", e);
    return json({ error: String(e), status: 500 });
  }
};
