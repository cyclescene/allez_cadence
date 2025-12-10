<script lang="ts">
  import * as Card from "$lib/components/ui/card/index";
  import Button from "$lib/components/ui/button/button.svelte";
  import type { DiscoveredSensor, Speed } from "../../gen/sensor";
  import { source } from "sveltekit-sse";

  let sensors: DiscoveredSensor[] = $state([]);
  let loading = $state(false);
  let connectedAddress = $state("");
  let connectedName = $state("");
  let isConnecting = $state(false);
  let isDisconnecting = $state(false);
  let isSubscribed = $state(false);

  let speedData: any = $state(undefined);
  let speeds: Speed[] = $state([]);
  let currentSpeed = $state(0);

  $effect(() => {
    if ($speedData) {
      const parsed = JSON.parse($speedData) as { speed: Speed[] };
      console.log("Speed data: ", parsed);
      if (parsed.speed && parsed.speed.length > 0) {
        speeds = parsed.speed;
        currentSpeed = parsed.speed[parsed.speed.length - 1].speed;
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

  async function handleSubscribe() {
    isSubscribed = true;
    speedData = source("/api/speed_stream").select("speed");
    try {
      const response = await fetch("/api/speed_stream", {
        method: "POST",
      });
      const data = await response.json();
      console.log("Subscription response", data);
    } catch (e) {
      console.log("Error subscribing", e);
    }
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
        speedData = undefined;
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
      <Card.Root class="m-2 mt-5 w-full max-w-sm flex">
        <Card.Header class="grow">
          <Card.Title>Sensor - {connectedName}</Card.Title>
          <Card.Description>Address - {connectedAddress}</Card.Description>
        </Card.Header>
        <Card.Content>
          <Card.Description class="text-center text-xl font-bold"
            >Current Speed {currentSpeed.toFixed(2)} km/h</Card.Description
          >
        </Card.Content>
      </Card.Root>
    {/if}
  {/if}
</div>
