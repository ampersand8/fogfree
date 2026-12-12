/// <reference path="../pb_data/types.d.ts" />

// PLAN-0001 step 4b: where a camera's latest image and its info page live,
// so the ingest job and the map can link to the source (ADR-0005).

migrate(
	(app) => {
		const cameras = app.findCollectionByNameOrId('cameras');
		cameras.fields.add(new URLField({ name: 'image_url' }));
		cameras.fields.add(new URLField({ name: 'page_url' }));
		app.save(cameras);
	},
	(app) => {
		const cameras = app.findCollectionByNameOrId('cameras');
		cameras.fields.removeByName('image_url');
		cameras.fields.removeByName('page_url');
		app.save(cameras);
	}
);
