<script lang="ts">
  import * as Card from "$lib/components/ui/card/index";
  import Button from "$lib/components/ui/button/button.svelte";
  import type { Sensor, SpeedAndDistanceEvent } from "../../gen/sensor";
  import { source } from "sveltekit-sse";
  import type { Source } from "sveltekit-sse";

  let sensors: Sensor[] = $state([]);
  let loading = $state(false);
  let connectedIds: string[] = $state([]);
  let connectedNames: string[] = $state([]);
  let connectingId: string = $state("");
  let disconnectingId: string = $state("");
  let isSubscribed = $state(false);
  // let isWatchingRace = $state(true);

  let eventSource: Source | undefined = $state(undefined);
  let eventData: SpeedAndDistanceEvent[] = $state([]);
  let raceDistance = $state(0);
  let isRacing = $state(false);
  let raceWinner = $state<{ id: string; name: string } | null>(null);

  async function handleScan() {
    loading = true;
    sensors = [];
    try {
      const response = await fetch("/api/scan", { method: "POST" });
      const data = await response.json();
      sensors = data.sensors;
    } finally {
      loading = false;
    }
  }

  async function handleConnect(sensor: Sensor) {
    connectingId = sensor.id;
    try {
      const response = await fetch("/api/connect", {
        method: "POST",
        body: JSON.stringify({
          name: sensor.name,
          id: sensor.id,
        }),
      });
      const data = await response.json();
      console.log("Connection response", data);
      connectedIds.push(sensor.id);
      connectedNames.push(sensor.name);
      console.log("Connected to", sensor.id);
    } catch (e) {
      console.error("Error connecting", e);
      connectingId = "";
      connectedIds = connectedIds.filter((a) => a !== sensor.id);
      connectedNames = connectedNames.filter((a) => a !== sensor.name);
    } finally {
      connectingId = "";
    }
  }

  async function handleDisconnect(sensor: Sensor) {
    disconnectingId = sensor.id;
    try {
      const response = await fetch("/api/disconnect", {
        method: "POST",
        body: JSON.stringify({
          name: sensor.name,
          id: sensor.id,
        }),
      });

      const data = await response.json();
      if (data.success) {
        console.log("Disconnection response", data);
        connectedIds = connectedIds.filter((a) => a !== sensor.id);
        connectedNames = connectedNames.filter((a) => a !== sensor.name);
        console.log("Disconnected");
      }
    } catch (e) {
      console.error("Error disconnecting", e);
      disconnectingId = "";
      connectedIds = connectedIds.filter((a) => a !== sensor.id);
      connectedNames = connectedNames.filter((a) => a !== sensor.name);
    } finally {
      disconnectingId = "";
    }
  }

  function handleSubscribe() {
    isSubscribed = true;
  }

  function handleUnsubscribe() {
    isSubscribed = false;
  }

  $effect(() => {
    if (!isSubscribed) {
      if (eventSource) {
        eventSource.close();
      }
      eventSource = undefined;
      return;
    }

    (async () => {
      try {
        // First make the POST request to start the subscription on the backend
        await fetch("/api/event_stream", { method: "POST" });

        // Then set up the SSE connection
        eventSource = source("/api/event_stream");
        const eventStream = eventSource.select("events");

        eventStream.subscribe((data) => {
          if (!data || data.trim() === "") {
            return;
          }
          try {
            const parsed = JSON.parse(data) as {
              events: SpeedAndDistanceEvent[];
            };
            eventData = parsed.events;
          } catch (e) {
            console.error("Error parsing event data", e, "Raw data:", data);
          }
        });
      } catch (e) {
        console.error("Error subscribing to event stream", e);
        isSubscribed = false;
      }
    })();
  });

  async function handleStartRace() {
    if (raceDistance <= 0) {
      console.error("Race distance must be greater than 0");
      return;
    }
    try {
      isRacing = true;
      raceWinner = null;

      const response = await fetch("/api/start_race", {
        method: "POST",
        body: JSON.stringify({
          distance: raceDistance,
          racers: connectedIds.map((id, index) => ({
            id,
            name: connectedNames[index],
          })),
        }),
      });
      const data = await response.json();
      console.log("Start race response", data);
      if (data.winner) {
        raceWinner = data.winner;
        isRacing = false;
      }
    } catch (e) {
      console.error("Error starting race", e);
      isRacing = false;
    }
  }

  function handleCloseWinnerAlert() {
    raceWinner = null;
  }
</script>

<div class="flex flex-col justify-center items-center h-screen">
  {#if raceWinner}
    <div class="fixed top-0 left-0 right-0 bottom-0 bg-black bg-opacity-50 flex items-center justify-center z-50">
      <Card.Root class="w-full max-w-md">
        <Card.Header>
          <Card.Title class="text-2xl text-center text-green-600">🎉 Race Winner! 🎉</Card.Title>
        </Card.Header>
        <Card.Content class="text-center">
          <p class="text-lg font-semibold mb-2">{raceWinner.name}</p>
          <p class="text-sm text-gray-600 mb-4">{raceWinner.id}</p>
          <Button onclick={handleCloseWinnerAlert}>Close</Button>
        </Card.Content>
      </Card.Root>
    </div>
  {/if}

  {#if sensors.length === 0}
    <Button onclick={handleScan}>
      {loading ? "Scanning..." : "Scan"}
    </Button>
  {:else}
    {#each sensors as s}
      <Card.Root class="m-2 w-full max-w-sm flex flex-row items-center">
        <Card.Header class="grow">
          <Card.Title>{s.name}</Card.Title>
          <Card.Description>{s.id}</Card.Description>
        </Card.Header>
        <Card.Content class="shrink">
          <Card.Action>
            {#if connectedIds.includes(s.id)}
              <Button onclick={() => handleDisconnect(s)}
                >{s.id == disconnectingId
                  ? "Disconnecting..."
                  : "Disconnect"}</Button
              >
            {:else}
              <Button onclick={() => handleConnect(s)}
                >{s.id && connectingId == s.id
                  ? "Connecting..."
                  : "Connect"}</Button
              >
            {/if}
          </Card.Action>
        </Card.Content>
      </Card.Root>
    {/each}
    <br />
    <div class="flex flex-row gap-5 items-center max-w-sm">
      <Button onclick={handleScan}>Rescan</Button>
      {#if connectedIds.length > 0 && connectedNames.length > 0}
        {#if !isSubscribed}
          <Button onclick={handleSubscribe}>Subscribe</Button>
        {:else}
          <Button onclick={handleUnsubscribe}>Unsubscribe</Button>
        {/if}
      {/if}
      {#if isSubscribed && !isRacing}
        <div class="flex flex-row gap-2 items-center">
          <input
            type="number"
            placeholder="Race distance (meters)"
            bind:value={raceDistance}
            class="px-3 py-2 border border-gray-300 rounded"
          />
          <Button onclick={handleStartRace}>Start Race</Button>
        </div>
      {/if}
    </div>
    {#if isSubscribed}
      {#each eventData as event}
        <Card.Root class="m-2 mt-5 w-full max-w-sm">
          <Card.Header class="">
            <Card.Title>
              {event.id}
            </Card.Title>
            <div class="text-sm text-gray-600">
              {event.speed.toFixed(2)} km/h | {event.distance.toFixed(2)} m
            </div>
          </Card.Header>
          <Card.Content>
            {#if isRacing}
              <div class="mb-2">
                <p class="text-sm font-semibold mb-1">
                  Progress: {(event.progess ? event.progess * 100 : 0).toFixed(1)}%
                </p>
                <div class="w-full bg-gray-200 rounded-full h-6 overflow-hidden">
                  <div
                    class="bg-green-500 h-6 rounded-full transition-all duration-300 flex items-center justify-center"
                    style={`width: ${event.progess ? Math.min(event.progess * 100, 100) : 0}%`}
                  >
                    {#if event.progess && event.progess > 0.1}
                      <span class="text-xs font-bold text-white">
                        {(event.progess * 100).toFixed(0)}%
                      </span>
                    {/if}
                  </div>
                </div>
              </div>
            {:else}
              <div class="w-full bg-gray-200 rounded-full h-4 overflow-hidden">
                <div
                  class="bg-blue-500 h-4 rounded-full transition-all duration-300"
                  style={`width: ${event.progess ? event.progess * 100 : 0}%`}
                ></div>
              </div>
            {/if}
          </Card.Content>
        </Card.Root>
      {/each}
      <!-- <Card.Root class="m-2 mt-5 w-full max-w-sm flex"> -->
      <!--   <Card.Header class="grow"> -->
      <!--     <Card.Title>Sensor - {connectedName}</Card.Title> -->
      <!--     <Card.Description>Address - {connectedAddress}</Card.Description> -->
      <!--   </Card.Header> -->
      <!--   <Card.Content> -->
      <!--     <Card.Description class="text-center text-xl font-bold"> -->
      <!--       <div> -->
      <!--         <p> -->
      <!--           Current Speed {currentSpeed.toFixed(2)} km/h -->
      <!--         </p> -->
      <!--         <br /> -->
      <!--         <p> -->
      <!--           Current Distance {currentDistance.toFixed(2)} m -->
      <!--         </p> -->
      <!--       </div> -->
      <!--     </Card.Description> -->
      <!--   </Card.Content> -->
      <!-- </Card.Root> -->
    {/if}
  {/if}
</div>
