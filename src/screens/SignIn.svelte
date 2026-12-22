<script lang="ts">
  import * as api from "../lib/api";
  import { ApiError } from "../lib/api";
  import { messageFor, wasCancelled } from "../lib/errors";

  let { onDone }: { onDone: () => void } = $props();

  let step = $state<"address" | "certificate" | "browser">("address");
  let address = $state("");
  let fingerprint = $state("");
  let signInPage = $state("");
  let problem = $state("");
  let isConnecting = $state(false);

  async function connect(approvedCertificate: string | null) {
    isConnecting = true;
    problem = "";
    try {
      signInPage = (await api.startSignIn(address, approvedCertificate)).url;
      step = "browser";
      void waitForApproval();
      await api.openInBrowser(signInPage);
    } catch (error) {
      handleFailure(error);
    } finally {
      isConnecting = false;
    }
  }

  function handleFailure(error: unknown) {
    if (error instanceof ApiError && error.fingerprint) {
      fingerprint = error.fingerprint;
      step = "certificate";
    } else {
      problem = messageFor(error);
    }
  }

  async function waitForApproval() {
    try {
      await api.finishSignIn();
      onDone();
    } catch (error) {
      step = "address";
      if (!wasCancelled(error)) problem = messageFor(error);
    }
  }

  async function openPageAgain() {
    problem = "";
    try {
      await api.openInBrowser(signInPage);
    } catch (error) {
      problem = messageFor(error);
    }
  }

  async function cancel() {
    try {
      await api.cancelSignIn();
    } catch (error) {
      problem = messageFor(error);
    }
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    void connect(null);
  }
</script>

<main class="step">
  {#if step === "address"}
    <h1>Connect to your Nextcloud</h1>
    <form class="step__form" onsubmit={submit}>
      <label for="address">Address</label>
      <input
        id="address"
        name="address"
        class="input"
        type="text"
        inputmode="url"
        autocomplete="url"
        autocapitalize="none"
        spellcheck="false"
        placeholder="https://cloud.example.com"
        required
        aria-invalid={problem !== ""}
        aria-describedby="problem"
        bind:value={address}
      />
      <p id="problem" class="step__problem" role="alert">{problem}</p>
      <button type="submit" class="button button--primary" disabled={isConnecting}>
        {isConnecting ? "Connecting" : "Connect"}
      </button>
    </form>
  {:else if step === "certificate"}
    <h1>Do you trust this server?</h1>
    <p>
      Your device can’t confirm that this is your Nextcloud. Continue only if the fingerprint matches
      the one on your server.
    </p>
    <p class="step__fingerprint">{fingerprint}</p>
    <p class="step__problem" role="alert">{problem}</p>
    <button
      type="button"
      class="button button--primary"
      disabled={isConnecting}
      onclick={() => connect(fingerprint)}
    >
      Trust this server
    </button>
    <button type="button" class="button button--secondary" onclick={() => (step = "address")}>Go back</button>
  {:else}
    <h1>Allow access in your browser</h1>
    <p>This screen continues by itself.</p>
    <p class="step__problem" role="alert">{problem}</p>
    <button type="button" class="button button--primary" onclick={openPageAgain}>
      Open browser again
    </button>
    <button type="button" class="button button--secondary" onclick={cancel}>Cancel</button>
  {/if}
</main>
