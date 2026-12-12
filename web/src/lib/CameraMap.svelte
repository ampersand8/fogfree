<script lang="ts">
	import 'maplibre-gl/dist/maplibre-gl.css';
	import * as maplibregl from 'maplibre-gl';
	import { onMount } from 'svelte';
	import { type CameraView, imageUrl, markerState, popupText } from './cameras.js';

	/** swisstopo light base map (free; fair use, attribution required). */
	const STYLE = 'https://vectortiles.geo.admin.ch/styles/ch.swisstopo.lightbasemap.vt/style.json';

	let { views, now, baseUrl }: { views: CameraView[]; now: Date; baseUrl: string } = $props();

	let container: HTMLDivElement;
	let map: maplibregl.Map | undefined = $state();
	let markers: maplibregl.Marker[] = [];

	onMount(() => {
		map = new maplibregl.Map({
			container,
			style: STYLE,
			bounds: [
				[5.9, 45.8],
				[10.5, 47.85]
			],
			attributionControl: { customAttribution: '© swisstopo · Webcams: MeteoSwiss' }
		});
		map.addControl(new maplibregl.NavigationControl({ showCompass: false }));
		return () => map?.remove();
	});

	// Rebuild the markers whenever the data or the clock changes. With a few
	// dozen cameras this is cheaper to reason about than diffing.
	$effect(() => {
		const m = map;
		if (!m) return;
		markers.forEach((marker) => marker.remove());
		markers = views.map((view) => {
			const el = document.createElement('button');
			el.type = 'button';
			el.className = `camera-marker ${markerState(view, now)}`;
			el.setAttribute('aria-label', `Camera ${view.camera.name}`);
			return new maplibregl.Marker({ element: el })
				.setLngLat([view.camera.lon, view.camera.lat])
				.setPopup(new maplibregl.Popup({ maxWidth: '420px' }).setDOMContent(popup(view)))
				.addTo(m);
		});
	});

	/** Popup content built from DOM nodes, so source text is never parsed as HTML. */
	function popup(view: CameraView): HTMLElement {
		const text = popupText(view, now);
		const root = document.createElement('div');
		root.className = 'camera-popup';
		const add = (tag: string, content: string, className = '') => {
			const node = document.createElement(tag);
			node.textContent = content;
			if (className) node.className = className;
			root.append(node);
			return node;
		};
		add('strong', text.title);
		if (view.latest) {
			const link = document.createElement('a');
			link.href = imageUrl(baseUrl, view.latest);
			link.target = '_blank';
			link.rel = 'noopener';
			const img = document.createElement('img');
			img.src = imageUrl(baseUrl, view.latest, '400x0');
			img.alt = `Latest image of ${view.camera.name}`;
			link.append(img);
			root.append(link);
		}
		add('span', text.time + (text.stale ? ' (stale)' : ''), text.stale ? 'stale' : '');
		if (text.label) add('span', text.label, 'class-label');
		add('small', view.camera.attribution);
		return root;
	}
</script>

<div class="map" bind:this={container}></div>

<style>
	.map {
		position: absolute;
		inset: 0;
	}
	:global(.camera-marker) {
		width: 16px;
		height: 16px;
		padding: 0;
		border: 2px solid white;
		border-radius: 50%;
		box-shadow: 0 0 2px rgb(0 0 0 / 60%);
		cursor: pointer;
	}
	:global(.camera-marker.clear) {
		background: #f5b700;
	}
	:global(.camera-marker.above_fog) {
		background: #e8590c;
	}
	:global(.camera-marker.in_fog) {
		background: #6c757d;
	}
	:global(.camera-marker.unusable),
	:global(.camera-marker.unclassified) {
		background: #4dabf7;
	}
	:global(.camera-marker.stale) {
		background: #ced4da;
	}
	:global(.camera-popup) {
		display: grid;
		gap: 0.25rem;
		font-family: system-ui, sans-serif;
	}
	:global(.camera-popup img) {
		width: 100%;
		height: auto;
	}
	:global(.camera-popup .stale) {
		color: #b00020;
	}
</style>
