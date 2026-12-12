<script lang="ts">
	import { onMount } from 'svelte';
	import CameraMap from '#lib/CameraMap.svelte';
	import Login from '#lib/Login.svelte';
	import { type Camera, type Observation, cameraViews } from '#lib/cameras.js';
	import { OBSERVATION_WINDOW_MS, pb, pbDate, pbUrl } from '#lib/pb.js';

	let loggedIn = $state(pb.authStore.isValid);
	let cameras: Camera[] = $state([]);
	let observations: Observation[] = $state([]);
	let now = $state(new Date());
	let error = $state('');

	const views = $derived(cameraViews(cameras, observations));

	async function load() {
		const since = pbDate(new Date(Date.now() - OBSERVATION_WINDOW_MS));
		[cameras, observations] = await Promise.all([
			pb.collection('cameras').getFullList<Camera>(),
			pb.collection('observations').getFullList<Observation>({
				filter: pb.filter('captured_at >= {:since}', { since }),
				sort: '-captured_at'
			})
		]);
	}

	/** Realtime: workers write new cameras and images while the map is open. */
	async function subscribe() {
		await pb.collection('observations').subscribe<Observation>('*', ({ action, record }) => {
			observations = [
				...observations.filter((o) => o.id !== record.id),
				...(action === 'delete' ? [] : [record])
			];
		});
		await pb.collection('cameras').subscribe<Camera>('*', ({ action, record }) => {
			cameras = [
				...cameras.filter((c) => c.id !== record.id),
				...(action === 'delete' ? [] : [record])
			];
		});
	}

	async function start() {
		loggedIn = true;
		try {
			await load();
			await subscribe();
		} catch (e) {
			error = `Could not load cameras: ${e instanceof Error ? e.message : String(e)}`;
		}
	}

	function logout() {
		pb.authStore.clear();
		void pb.realtime.unsubscribe();
		loggedIn = false;
	}

	onMount(() => {
		if (loggedIn) void start();
		// Re-evaluate staleness once a minute (REQ-0001/AC-05).
		const timer = setInterval(() => (now = new Date()), 60_000);
		return () => {
			clearInterval(timer);
			void pb.realtime.unsubscribe();
		};
	});
</script>

{#if loggedIn}
	<CameraMap {views} {now} baseUrl={pbUrl} />
	<div class="bar">
		{#if error}<span role="alert">{error}</span>{/if}
		<span>{views.length} cameras</span>
		<button type="button" onclick={logout}>Log out</button>
	</div>
{:else}
	<Login onlogin={start} />
{/if}

<style>
	:global(body) {
		margin: 0;
	}
	.bar {
		position: absolute;
		top: 0.5rem;
		left: 0.5rem;
		display: flex;
		gap: 0.5rem;
		align-items: center;
		padding: 0.25rem 0.5rem;
		background: rgb(255 255 255 / 90%);
		border-radius: 4px;
		font-family: system-ui, sans-serif;
		font-size: 0.875rem;
	}
</style>
