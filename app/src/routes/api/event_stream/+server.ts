import { createSensorClient } from "$lib/grpc/sensorClient";
import { produce } from "sveltekit-sse";

export const POST = async () => {
  const client = createSensorClient();
  console.log("Starting event subscription...");
  const stream = client.eventSubscription({});
  console.log("Got stream, starting produce...");

  return produce(async function start({ emit }) {
    try {
      for await (const message of stream.responses) {
        console.log("New message: ", message);
        const jsonStr = JSON.stringify(message);
        console.log("Emitting: ", jsonStr);
        emit("events", jsonStr);
      }
    } catch (e) {
      console.log("Error in event subscription", e);
    }
    console.log("Event subscription loop ended");
  }, {
    async stop() {
      console.log("Client disconnected, calling stop_subscription");
      try {
        await client.stopSubscription({});
      } catch (e) {
        console.log("Error calling stopSubscription", e);
      }
    }
  })
};
