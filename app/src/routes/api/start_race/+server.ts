import { json, type RequestHandler } from "@sveltejs/kit";
import { createSensorClient } from "$lib/grpc/sensorClient";
import type { Sensor } from "../../../gen/sensor";

type StartRaceRequest = {
  distance: number;
  racers: Sensor[];
};

export const POST: RequestHandler = async ({ request }) => {
  try {
    const body = (await request.json()) as StartRaceRequest;
    const client = createSensorClient();
    const stream = client.watchRace({
      distance: body.distance,
      racers: body.racers,
    });

    // Wait for the first message from the stream (the winner)
    for await (const response of stream.responses) {
      console.log("Race response:", response);
      if (response.winner) {
        return json({ success: true, winner: response.winner });
      }
    }

    return json({ success: false, error: "No winner received" });
  } catch (e) {
    console.error("Error starting race", e);
    return json({ error: String(e), success: false, status: 500 });
  }
};
