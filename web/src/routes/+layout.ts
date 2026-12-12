// A static single-page app served by PocketBase (ADR-0003, ADR-0010): all data
// is loaded in the browser after login, so nothing is rendered on a server.
export const prerender = true;
export const ssr = false;
