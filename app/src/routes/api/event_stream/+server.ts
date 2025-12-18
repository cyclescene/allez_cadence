import { createSensorClient } from "$lib/grpc/sensorClient";
import { produce } from "sveltekit-sse";

export const POST = async () => {
  const client = createSensorClient();
  const stream = client.eventSubscription({});

  return produce(async function start({ emit }) {
    try {
      for await (const message of stream.responses) {
        console.log("Mew message: ", message);
        emit("event", JSON.stringify(message));
      }
    } catch (e) {
      console.log("Error", e);
    }
  }, {
    stop() {
      client.stopSubscription({})
      console.log("Stopped, and closed stream");
    }
  })
};
