<script lang="ts">
  import * as Card from "$lib/components/ui/card/index";
  import Button from "$lib/components/ui/button/button.svelte";
  import type {
    DiscoveredSensor,
    SpeedAndDistanceEvent,
  } from "../../gen/sensor";
  import { source } from "sveltekit-sse";

  const TARGET_DISTANCE = 100;

  let sensors: DiscoveredSensor[] = $state([]);
  let loading = $state(false);
  let connectedAddress = $state("");
  let connectedName = $state("");
  let isConnecting = $state(false);
  let isDisconnecting = $state(false);
  let isSubscribed = $state(false);

  let eventData: any = $state(undefined);
  let events: SpeedAndDistanceEvent[] = $state([]);
  let currentSpeed = $state(0);
  let currentDistance: number = $state<number>(0);

  $effect(() => {
    if ($eventData) {
      const parsed = JSON.parse($eventData) as {
        events: SpeedAndDistanceEvent[];
      };
      console.log("Speed data: ", parsed);
      if (parsed.events && parsed.events.length > 0) {
        events = parsed.events;
        currentSpeed = parsed.events[parsed.events.length - 1].speed;
        currentDistance = parsed.events[parsed.events.length - 1].distance;
      }
    }
  });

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

  async function handleConnect(sensor: DiscoveredSensor) {
    isConnecting = true;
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
      connectedAddress = sensor.address;
      connectedName = sensor.name;
      console.log("Connected to", sensor.address);
    } finally {
      isConnecting = false;
    }
  }

  async function handleDisconnect(sensor: DiscoveredSensor) {
    isDisconnecting = true;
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
        connectedAddress = "";
        connectedName = "";
        console.log("Disconnected");
      }
    } finally {
      isDisconnecting = false;
    }
  }

  let progress: number = $derived((currentDistance / TARGET_DISTANCE) * 100);
  $effect(() => {
    console.log("Progress", progress);
  });

  async function handleSubscribe() {
    isSubscribed = true;
    eventData = source("/api/event_stream").select("event");
  }

  async function handleUnsubscribe() {
    try {
      const response = await fetch("/api/stop_stream", {
        method: "POST",
      });
      const data = await response.json();
      if (data.success) {
        console.log("Stopped subscription");
        isSubscribed = false;
        eventData = undefined;
        currentSpeed = 0;
        currentDistance = 0;
      }
      console.log("Stop subscription response", data);
    } catch (e) {
      console.log("Error stopping subscription", e);
    }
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
            {#if connectedAddress === s.address}
              <Button onclick={() => handleDisconnect(s)}
                >{isDisconnecting ? "Disconnecting..." : "Disconnect"}</Button
              >
            {:else}
              <Button onclick={() => handleConnect(s)}
                >{isConnecting ? "Connecting..." : "Connect"}</Button
              >
            {/if}
          </Card.Action>
        </Card.Content>
      </Card.Root>
    {/each}
    <br />
    <div class="flex flex-row gap-5 items-center max-w-sm">
      <Button onclick={handleScan}>Rescan</Button>
      {#if connectedAddress}
        {#if !isSubscribed}
          <Button onclick={handleSubscribe}>Subscribe</Button>
        {:else}
          <Button onclick={handleUnsubscribe}>Unsubscribe</Button>
        {/if}
      {/if}
    </div>
    {#if isSubscribed}
      <Card.Root class="m-2 mt-5 w-full max-w-sm">
        <Card.Header class=""
          >{currentDistance.toFixed(2)}m / {TARGET_DISTANCE}m</Card.Header
        >
        <Card.Content>
          <div class="w-full bg-gray-200 rounded-full h-4 overflow-hidden">
            <div
              class="bg-blue-500 h-4 rounded-full transition-all duration-300"
              style={`width: ${progress.toFixed(2)}%`}
            ></div>
          </div>
          <p class="text-sm text-gray-600 mt-2">{progress.toFixed(1)}%</p>
        </Card.Content>
      </Card.Root>
      <Card.Root class="m-2 mt-5 w-full max-w-sm flex">
        <Card.Header class="grow">
          <Card.Title>Sensor - {connectedName}</Card.Title>
          <Card.Description>Address - {connectedAddress}</Card.Description>
        </Card.Header>
        <Card.Content>
          <Card.Description class="text-center text-xl font-bold">
            <div>
              <p>
                Current Speed {currentSpeed.toFixed(2)} km/h
              </p>
              <br />
              <p>
                Current Distance {currentDistance.toFixed(2)} m
              </p>
            </div>
          </Card.Description>
        </Card.Content>
      </Card.Root>
    {/if}
  {/if}
</div>
