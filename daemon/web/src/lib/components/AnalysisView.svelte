<script lang="ts">
    import { type ReportMetadata } from '$lib/analysis.svelte';
    import type { ManifestEntry } from '$lib/manifest.svelte';
    import { gps_mode_label, set_recording_metadata } from '$lib/utils.svelte';
    import { add_error } from '$lib/action_errors.svelte';
    import { AnalysisManager } from '$lib/analysisManager.svelte';
    import AnalysisTable from './AnalysisTable.svelte';
    import ReAnalyzeButton from './ReAnalyzeButton.svelte';
    let {
        entry,
        manager,
        current,
    }: {
        entry: ManifestEntry;
        manager: AnalysisManager;
        current: boolean;
    } = $props();

    const date_formatter = new Intl.DateTimeFormat(undefined, {
        timeStyle: 'long',
        dateStyle: 'short',
    });

    let editing_meta = $state(false);
    let draft_display_name = $state('');
    let draft_notes = $state('');
    let saving_meta = $state(false);

    function start_edit_meta() {
        draft_display_name = entry.display_name ?? '';
        draft_notes = entry.notes ?? '';
        editing_meta = true;
    }

    async function save_meta() {
        saving_meta = true;
        try {
            const dn = draft_display_name.trim() || null;
            const n = draft_notes.trim() || null;
            await set_recording_metadata(entry.name, dn, n);
            entry.display_name = dn ?? undefined;
            entry.notes = n ?? undefined;
            editing_meta = false;
        } catch (err) {
            if (err instanceof Error) {
                add_error(err, `Failed to save metadata for ${entry.name}`);
            }
        } finally {
            saving_meta = false;
        }
    }
</script>

<div class="container mt-2">
    {#if entry.analysis_report === undefined}
        <p>Report unavailable, try refreshing.</p>
    {:else if typeof entry.analysis_report === 'string'}
        <p>Error getting analysis report: {entry.analysis_report}</p>
    {:else}
        {@const metadata: ReportMetadata = entry.analysis_report.metadata}
        {@const numWarnings: number = entry.get_num_warnings() || 0}
        <div class="flex flex-col gap-2">
            {#if !!numWarnings || !current}
                <div class="flex flex-row justify-between items-center">
                    {#if !!numWarnings}
                        <div
                            class="text-red-700 dark:text-red-300 border-red-500 border rounded-lg text-blue-600 px-2 py-1 mr-12"
                        >
                            Your Rayhunter device raised {`${numWarnings}`} warning{`${
                                numWarnings > 1 ? 's' : ''
                            }`}!
                            <a
                                href="https://efforg.github.io/rayhunter/faq.html#red"
                                class="text-blue-600 dark:text-blue-400 underline">Read the FAQ</a
                            > to learn what you can do about it
                        </div>
                    {/if}
                    {#if !current}
                        <ReAnalyzeButton {entry} {manager} />
                    {/if}
                </div>
            {/if}
            {#if entry.analysis_report.rows.length > 0}
                <AnalysisTable report={entry.analysis_report} />
            {:else}
                <p>No warnings to display!</p>
            {/if}
            <div>
                <div class="flex flex-row items-center justify-between mb-1">
                    <p class="text-lg underline">Metadata &amp; Notes</p>
                    {#if !editing_meta}
                        <button
                            type="button"
                            onclick={start_edit_meta}
                            class="text-sm px-2 py-1 rounded-sm border border-gray-300 dark:border-gray-600 hover:bg-gray-100 dark:hover:bg-gray-700"
                        >
                            Edit Name / Notes
                        </button>
                    {/if}
                </div>
                {#if editing_meta}
                    <div class="flex flex-col gap-2 my-2 p-2 border border-gray-300 dark:border-gray-600 rounded-md max-w-lg">
                        <label class="text-sm flex flex-col gap-1">
                            <span class="font-semibold">Display Name</span>
                            <input
                                type="text"
                                bind:value={draft_display_name}
                                placeholder="e.g. Downtown commute"
                                class="form-control w-full"
                            />
                        </label>
                        <label class="text-sm flex flex-col gap-1">
                            <span class="font-semibold">Notes</span>
                            <textarea
                                rows="2"
                                bind:value={draft_notes}
                                placeholder="Optional notes about this recording..."
                                class="form-control w-full"
                            ></textarea>
                        </label>
                        <div class="flex flex-row gap-2">
                            <button
                                type="button"
                                disabled={saving_meta}
                                onclick={save_meta}
                                class="px-3 py-1 text-sm bg-blue-500 hover:bg-blue-700 disabled:opacity-50 text-white rounded-sm"
                            >
                                {saving_meta ? 'Saving...' : 'Save'}
                            </button>
                            <button
                                type="button"
                                disabled={saving_meta}
                                onclick={() => (editing_meta = false)}
                                class="px-3 py-1 text-sm border border-gray-300 dark:border-gray-600 rounded-sm"
                            >
                                Cancel
                            </button>
                        </div>
                    </div>
                {:else}
                    {#if entry.display_name}
                        <p><b>Display Name:</b> {entry.display_name}</p>
                    {/if}
                    {#if entry.notes}
                        <p><b>Notes:</b> {entry.notes}</p>
                    {/if}
                {/if}
                {#if metadata !== undefined && metadata.rayhunter !== undefined}
                    <p><b>Rayhunter version:</b> {metadata.rayhunter.rayhunter_version}</p>
                    <p><b>Device system OS:</b> {metadata.rayhunter.system_os}</p>
                {:else}
                    <p>N/A (analysis generated by an older version of rayhunter)</p>
                {/if}
                {#if entry.upload_time}
                    <p>
                        <b>WebDAV uploaded at:</b>
                        <span class="text-green-700 dark:text-green-300"
                            >{date_formatter.format(entry.upload_time)}</span
                        >
                    </p>
                {/if}
                <p>
                    <b>GPS Mode:</b>
                    {gps_mode_label(entry.gps_mode)}
                </p>
            </div>
            {#if metadata && metadata.analyzers}
                <div>
                    <p class="text-lg underline">Enabled Analyzers</p>
                    {#each metadata.analyzers as analyzer}
                        <p><b>{analyzer.name}:</b> {analyzer.description}</p>
                    {/each}
                </div>
            {/if}
        </div>
    {/if}
</div>
