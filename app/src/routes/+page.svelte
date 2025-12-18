<script lang="ts">
  import * as Card from "$lib/components/ui/card/index";
  import Button from "$lib/components/ui/button/button.svelte";
  import type { Sensor, SpeedAndDistanceEvent } from "../../gen/sensor";
  import { source } from "sveltekit-sse";
  import type { Source } from "sveltekit-sse";

  let sensors: Sensor[] = $state([]);
  let loading = $state(false);
  let connectedAddresses: string[] = $state([]);
  let connectedNames: string[] = $state([]);
  let connectingAddress: string = $state("");
  let disconnectingAddress: string = $state("");
  let isSubscribed = $state(false);
  let isWatchingRace = $state(true);

  let eventSource: Source | undefined = $state(undefined);
  let eventData: SpeedAndDistanceEvent[] = $state([]);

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
    connectingAddress = sensor.address;
    try {
      const response = await fetch("/api/connect", {
        method: "POST",
        body: JSON.stringify({
          name: sensor.name,
          address: sensor.address,
        }),
      });
      const data = await response.json();
      console.log("Connection response", data);
      connectedAddresses.push(sensor.address);
      connectedNames.push(sensor.name);
      console.log("Connected to", sensor.address);
    } finally {
      connectingAddress = "";
    }
  }

  async function handleDisconnect(sensor: Sensor) {
    disconnectingAddress = sensor.address;
    try {
      const response = await fetch("/api/disconnect", {
        method: "POST",
        body: JSON.stringify({
          name: sensor.name,
          address: sensor.address,
        }),
      });

      const data = await response.json();
      if (data.success) {
        console.log("Disconnection response", data);
        connectedAddresses = connectedAddresses.filter(
          (a) => a !== sensor.address,
        );
        connectedNames = connectedNames.filter((a) => a !== sensor.name);
        console.log("Disconnected");
      }
    } finally {
      disconnectingAddress = "";
    }
  }

  async function handleSubscribe() {
    isSubscribed = true;

    eventSource = source("/api/event_stream");
    const eventStream = eventSource.select("events");

    eventStream.subscribe((data) => {
      try {
        const parsed = JSON.parse(data) as {
          events: SpeedAndDistanceEvent[];
        };
        eventData = parsed.events;
      } catch (e) {
        console.error("Error parsing event data", e);
      }
    });
  }

  async function handleUnsubscribe() {
    if (eventSource) {
      eventSource.close();
    }
    console.log("Stopped subscription");
    isSubscribed = false;
    eventSource = undefined;
  }

  async function handleWatchRace() {
    isWatchingRace = true;
  }
</script>

<div class="flex flex-col justify-center items-center h-screen">
  {#if sensors.length === 0}
    <Button onclick={handleScan}>
      {loading ? "Scanning..." : "Scan"}
    </Button>
  {:else}
    {#each sensors as s}
      <Card.Root class="m-2 w-full max-w-sm flex flex-row items-center">
        <Card.Header class="grow">
          <Card.Title>{s.name}</Card.Title>
          <Card.Description>{s.address}</Card.Description>
        </Card.Header>
        <Card.Content class="shrink">
          <Card.Action>
            {#if connectedAddresses.includes(s.address)}
              <Button onclick={() => handleDisconnect(s)}
                >{s.address == disconnectingAddress
                  ? "Disconnecting..."
                  : "Disconnect"}</Button
              >
            {:else}
              <Button onclick={() => handleConnect(s)}
                >{s.address && connectingAddress == s.address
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
      {#if connectedAddresses.length > 0 && connectedNames.length > 0}
        {#if !isSubscribed}
          <Button onclick={handleSubscribe}>Subscribe</Button>
        {:else}
          <Button onclick={handleUnsubscribe}>Unsubscribe</Button>
        {/if}
      {/if}
      {#if isSubscribed}
        <Button onclick={handleRaceStart}>Start Race</Button>
      {/if}
    </div>
    {#if isSubscribed}
      {#each eventData as event}
        <Card.Root class="m-2 mt-5 w-full max-w-sm">
          <Card.Header class="">
            <Card.Title>
              {event.address} - {event.speed.toFixed(2)} km/h
            </Card.Title>
          </Card.Header>
          <Card.Content>
            <div class="w-full bg-gray-200 rounded-full h-4 overflow-hidden">
              <div
                class="bg-blue-500 h-4 rounded-full transition-all duration-300"
                style={`width: ${(event.distance / TARGET_DISTANCE) * 100}%`}
              ></div>
            </div>
            <p class="text-sm text-gray-600 mt-2">
              {(event.distance / 1000) * 100}%
            </p>
          </Card.Content>
        </Card.Root>
        <!-- content here -->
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
