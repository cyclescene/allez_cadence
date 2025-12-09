<script lang="ts">
  import * as Card from "$lib/components/ui/card/index";
  import Button from "$lib/components/ui/button/button.svelte";
  import type { DiscoveredSensor } from "../../gen/sensor";

  let sensors: DiscoveredSensor[] = $state([]);
  let loading = $state(false);
  let connectedAddress = $state("");
  let isConnecting = $state(false);
  let isDisconnecting = $state(false);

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
        console.log("Disconnected");
      }
    } finally {
      isDisconnecting = false;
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
    <Button onclick={handleScan}>Rescan</Button>
  {/if}
</div>
