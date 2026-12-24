<script lang="ts">
    import { onDestroy } from 'svelte';
    import { GpsMode, post_gps } from '$lib/utils.svelte';

    let { gps_mode }: { gps_mode: GpsMode } = $props();

    let sharing = $state(false);
    let watch_id: number | null = null;
    let last_sent_ms = 0;
    let last_coords: { lat: number; lon: number } | null = $state(null);
    let error_msg: string | null = $state(null);

    const supported = typeof navigator !== 'undefined' && 'geolocation' in navigator;

    function stop_sharing() {
        if (watch_id !== null && supported) {
            navigator.geolocation.clearWatch(watch_id);
            watch_id = null;
        }
        sharing = false;
    }

    function start_sharing() {
        if (!supported) {
            error_msg = 'Browser Geolocation API is not available in this browser.';
            return;
        }
        error_msg = null;
        sharing = true;
        watch_id = navigator.geolocation.watchPosition(
            async (pos) => {
                const now = Date.now();
                // Throttle updates to at most once every 3 seconds
                if (now - last_sent_ms < 3000) return;
                last_sent_ms = now;
                const lat = pos.coords.latitude;
                const lon = pos.coords.longitude;
                try {
                    await post_gps(lat, lon);
                    last_coords = { lat, lon };
                    error_msg = null;
                } catch (err) {
                    error_msg = err instanceof Error ? err.message : String(err);
                }
            },
            (err) => {
                error_msg = err.message;
                stop_sharing();
            },
            { enableHighAccuracy: true, maximumAge: 5000, timeout: 15000 }
        );
    }

    onDestroy(() => {
        stop_sharing();
    });
</script>

{#if gps_mode === GpsMode.Api}
    <div
        class="p-3 rounded-md border border-blue-200 dark:border-blue-800 bg-blue-50 dark:bg-blue-950/40 flex flex-row flex-wrap items-center justify-between gap-2"
    >
        <div class="text-sm">
            <span class="font-semibold">Browser GPS Client:</span>
            {#if sharing && last_coords}
                <span class="text-green-700 dark:text-green-300">
                    Streaming ({last_coords.lat.toFixed(5)}, {last_coords.lon.toFixed(5)})
                </span>
            {:else if sharing}
                <span class="text-blue-700 dark:text-blue-300">Waiting for GPS fix...</span>
            {:else}
                <span class="text-gray-600 dark:text-gray-300">
                    Share your browser's location with Rayhunter (requires HTTPS or localhost).
                </span>
            {/if}
            {#if error_msg}
                <div class="text-xs text-red-600 dark:text-red-400 mt-1">{error_msg}</div>
            {/if}
        </div>
        <button
            type="button"
            onclick={() => (sharing ? stop_sharing() : start_sharing())}
            class="px-3 py-1.5 text-sm font-semibold rounded-md text-white {sharing
                ? 'bg-red-500 hover:bg-red-700'
                : 'bg-blue-500 hover:bg-blue-700'}"
        >
            {sharing ? 'Stop Browser GPS' : 'Share Browser GPS'}
        </button>
    </div>
{/if}
