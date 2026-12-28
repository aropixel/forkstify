<script lang="ts">
  // A record the harvest leaves out — a compilation, a live —, added by its
  // MusicBrainz page (0101).
  import { onMount } from "svelte";
  import Dialog from "./Dialog.svelte";
  import { t } from "../lib/i18n/index.svelte";

  let { name, onsubmit, oncancel }: { name: string; onsubmit: (page: string) => void; oncancel: () => void } = $props();

  let page = $state("");
  let field = $state<HTMLInputElement | null>(null);

  onMount(() => field?.focus());
  const submit = (e: SubmitEvent) => {
    e.preventDefault();
    if (page.trim()) onsubmit(page.trim());
  };
</script>

<Dialog id="record-title" title={t("which record of {name} is missing?", { name })}
  sub={t("paste the record's page on MusicBrainz — compilations and lives are left out of a discography unless you add them.")}
  width={560} hint={t("written into the artist's discography and committed; asking MusicBrainz takes a few seconds")} onsubmit={submit} {oncancel}>
  <div class="sg-fld">
    <label class="sg-label" for="record-mb">MusicBrainz</label>
    <input id="record-mb" class="sg-in mono" type="text" placeholder="https://musicbrainz.org/release-group/…" bind:value={page} bind:this={field} />
  </div>
  {#snippet footer()}
    <button type="submit" class="sg-btn sg-btn-main" disabled={!page.trim()}>{t("add")}</button>
    <button type="button" class="sg-btn sg-btn-quiet" onclick={oncancel}>{t("cancel")}</button>
  {/snippet}
</Dialog>
