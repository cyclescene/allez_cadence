import { createSensorClient } from "$lib/grpc/sensorClient";
import { produce } from "sveltekit-sse";



export const POST = async () => {
  const client = createSensorClient();
  const stream = client.speedSubscription({});

  return produce(async function start({ emit }) {
    try {
      for await (const message of stream.responses) {
        console.log("Mew message: ", message);
        emit("speed", JSON.stringify(message));
      }
    } catch (e) {
      console.log("Error", e);
    }
  })
};
