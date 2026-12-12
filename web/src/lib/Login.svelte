<script lang="ts">
	import { pb } from './pb.js';

	let { onlogin }: { onlogin: () => void } = $props();
	let email = $state('');
	let password = $state('');
	let error = $state('');
	let busy = $state(false);

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		error = '';
		try {
			await pb.collection('users').authWithPassword(email, password);
			onlogin();
		} catch {
			error = 'Login failed. Check email and password.';
		} finally {
			busy = false;
		}
	}
</script>

<form onsubmit={submit}>
	<h1>fogfree</h1>
	<label>Email <input type="email" bind:value={email} autocomplete="username" required /></label>
	<label>
		Password
		<input type="password" bind:value={password} autocomplete="current-password" required />
	</label>
	<button type="submit" disabled={busy}>Log in</button>
	{#if error}<p role="alert">{error}</p>{/if}
</form>

<style>
	form {
		display: grid;
		gap: 0.75rem;
		max-width: 20rem;
		margin: 15vh auto;
		padding: 1rem;
		font-family: system-ui, sans-serif;
	}
	label {
		display: grid;
		gap: 0.25rem;
	}
	input,
	button {
		font-size: 1rem;
		padding: 0.5rem;
	}
	p {
		color: #b00020;
	}
</style>
