import { createSensorClient } from "$lib/grpc/sensorClient";
import { json, type RequestHandler } from "@sveltejs/kit";
import type { RaceStartedRequest } from "../../../../gen/sensor";


export const POST: RequestHandler = async ({ request }) => {
  try {
    const body = await request.json() as RaceStartedRequest

    const client = createSensorClient();
    const call = client.raceStarted({
      distance: body.distance,
      racers: body.racers
    });
    const response = await call.response;
    return json({ success: response.success });
  } catch (e) {
    return json({ error: String(e), status: 500 });
  }
};
