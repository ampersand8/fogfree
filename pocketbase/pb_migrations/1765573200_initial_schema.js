/// <reference path="../pb_data/types.d.ts" />

// PLAN-0001 step 2: initial schema (ADR-0003, ADR-0005..0009).
//
// Access model: a single human user (Simon) in the built-in `users` collection
// can read everything; only superusers (the Rust workers) can write.

const AUTHED = '@request.auth.id != "" && @request.auth.collectionName = "users"';

const autodates = () => [
	{ name: 'created', type: 'autodate', onCreate: true, onUpdate: false },
	{ name: 'updated', type: 'autodate', onCreate: true, onUpdate: true }
];

const readOnlyForUsers = {
	listRule: AUTHED,
	viewRule: AUTHED,
	createRule: null,
	updateRule: null,
	deleteRule: null
};

const FOG_CLASSES = ['clear', 'in_fog', 'above_fog', 'unusable'];

migrate(
	(app) => {
		// No self-registration: Simon's account is created by a superuser.
		const users = app.findCollectionByNameOrId('users');
		users.createRule = null;
		app.save(users);

		const cameras = new Collection({
			type: 'base',
			name: 'cameras',
			...readOnlyForUsers,
			fields: [
				{ name: 'source', type: 'text', required: true, max: 50 },
				{ name: 'external_id', type: 'text', required: true, max: 200 },
				{ name: 'name', type: 'text', max: 200 },
				{ name: 'lat', type: 'number', required: true, min: -90, max: 90 },
				{ name: 'lon', type: 'number', required: true, min: -180, max: 180 },
				{ name: 'altitude_m', type: 'number' },
				{
					name: 'altitude_source',
					type: 'select',
					maxSelect: 1,
					values: ['source', 'dem', 'manual']
				},
				{ name: 'needs_manual_placement', type: 'bool' },
				// Hand-calibrated pose for distant-fog projection (ADR-0009).
				{ name: 'azimuth_left_deg', type: 'number', min: 0, max: 360 },
				{ name: 'azimuth_right_deg', type: 'number', min: 0, max: 360 },
				{ name: 'attribution', type: 'text', max: 500 },
				{ name: 'enabled', type: 'bool' },
				...autodates()
			],
			indexes: ['CREATE UNIQUE INDEX idx_cameras_source_ext ON cameras (source, external_id)']
		});
		app.save(cameras);

		const observations = new Collection({
			type: 'base',
			name: 'observations',
			...readOnlyForUsers,
			fields: [
				{
					name: 'camera',
					type: 'relation',
					required: true,
					maxSelect: 1,
					collectionId: cameras.id,
					cascadeDelete: true
				},
				{ name: 'captured_at', type: 'date', required: true },
				{
					name: 'image',
					type: 'file',
					maxSelect: 1,
					maxSize: 10 * 1024 * 1024,
					mimeTypes: ['image/jpeg', 'image/png', 'image/webp'],
					thumbs: ['400x0']
				},
				{ name: 'image_sha256', type: 'text', max: 64 },
				// Classification (ADR-0006); empty until classified.
				{ name: 'class', type: 'select', maxSelect: 1, values: FOG_CLASSES },
				{ name: 'confidence', type: 'number', min: 0, max: 1 },
				{ name: 'unusable_reason', type: 'text', max: 50 },
				{ name: 'fog_sea_sectors', type: 'json', maxSize: 2000 },
				{ name: 'classifier_batch_id', type: 'text', max: 100 },
				{ name: 'classified_at', type: 'date' },
				...autodates()
			],
			indexes: [
				'CREATE UNIQUE INDEX idx_obs_camera_time ON observations (camera, captured_at)',
				'CREATE INDEX idx_obs_unclassified ON observations (classified_at, classifier_batch_id)'
			]
		});
		app.save(observations);

		const regions = new Collection({
			type: 'base',
			name: 'regions',
			...readOnlyForUsers,
			fields: [
				{ name: 'name', type: 'text', required: true, max: 100 },
				// GeoJSON Polygon or MultiPolygon in WGS84 (ADR-0008).
				{ name: 'geometry', type: 'json', required: true, maxSize: 2000000 },
				...autodates()
			],
			indexes: ['CREATE UNIQUE INDEX idx_regions_name ON regions (name)']
		});
		app.save(regions);

		const fogtops = new Collection({
			type: 'base',
			name: 'fogtop_estimates',
			...readOnlyForUsers,
			fields: [
				{
					name: 'region',
					type: 'relation',
					required: true,
					maxSelect: 1,
					collectionId: regions.id,
					cascadeDelete: true
				},
				{ name: 'valid_at', type: 'date', required: true },
				{ name: 'status', type: 'select', required: true, maxSelect: 1, values: ['estimated', 'unknown'] },
				{ name: 'low_m', type: 'number' },
				{ name: 'high_m', type: 'number' },
				{
					name: 'observations',
					type: 'relation',
					maxSelect: 999,
					collectionId: observations.id
				},
				...autodates()
			],
			indexes: ['CREATE UNIQUE INDEX idx_fogtop_region_time ON fogtop_estimates (region, valid_at)']
		});
		app.save(fogtops);

		// One record per model run and valid hour; the point grid is stored as a
		// JSON file to keep row counts small (ADR-0007).
		const forecasts = new Collection({
			type: 'base',
			name: 'forecast_grids',
			...readOnlyForUsers,
			fields: [
				{ name: 'model', type: 'text', required: true, max: 50 },
				{ name: 'run_at', type: 'date', required: true },
				{ name: 'valid_at', type: 'date', required: true },
				{
					name: 'data',
					type: 'file',
					maxSelect: 1,
					maxSize: 20 * 1024 * 1024,
					mimeTypes: ['application/json']
				},
				...autodates()
			],
			indexes: [
				'CREATE UNIQUE INDEX idx_forecast_run_valid ON forecast_grids (model, run_at, valid_at)'
			]
		});
		app.save(forecasts);

		const layers = new Collection({
			type: 'base',
			name: 'layers',
			...readOnlyForUsers,
			fields: [
				{ name: 'kind', type: 'select', required: true, maxSelect: 1, values: ['now', 'forecast'] },
				{ name: 'valid_at', type: 'date', required: true },
				{
					name: 'image',
					type: 'file',
					maxSelect: 1,
					maxSize: 20 * 1024 * 1024,
					mimeTypes: ['image/png']
				},
				// [west, south, east, north] in WGS84.
				{ name: 'bounds', type: 'json', required: true, maxSize: 200 },
				...autodates()
			],
			indexes: ['CREATE INDEX idx_layers_kind_time ON layers (kind, valid_at)']
		});
		app.save(layers);

		const jobRuns = new Collection({
			type: 'base',
			name: 'job_runs',
			...readOnlyForUsers,
			fields: [
				{ name: 'job', type: 'text', required: true, max: 50 },
				{ name: 'started_at', type: 'date', required: true },
				{ name: 'finished_at', type: 'date' },
				{ name: 'status', type: 'select', required: true, maxSelect: 1, values: ['running', 'ok', 'error'] },
				{ name: 'message', type: 'text', max: 5000 },
				...autodates()
			],
			indexes: ['CREATE INDEX idx_job_runs_job_time ON job_runs (job, started_at)']
		});
		app.save(jobRuns);
	},
	(app) => {
		for (const name of [
			'job_runs',
			'layers',
			'forecast_grids',
			'fogtop_estimates',
			'regions',
			'observations',
			'cameras'
		]) {
			app.delete(app.findCollectionByNameOrId(name));
		}
		const users = app.findCollectionByNameOrId('users');
		users.createRule = '';
		app.save(users);
	}
);
