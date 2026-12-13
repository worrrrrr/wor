import { authHeader, engine } from '#lib/server/engine';
import type { RequestHandler } from './$types';

const proxy: RequestHandler = async ({ params, request, url }) => {
	const target = `${engine().url}/api/${params.path ?? ''}${url.search}`;

	const headers = new Headers();
	headers.set('authorization', authHeader());
	const ct = request.headers.get('content-type');
	if (ct) headers.set('content-type', ct);

	const init: RequestInit = { method: request.method, headers, signal: request.signal };
	if (request.method !== 'GET' && request.method !== 'HEAD') {
		init.body = await request.arrayBuffer();
	}

	const res = await fetch(target, init);

	const out = new Headers();
	const rct = res.headers.get('content-type');
	if (rct) out.set('content-type', rct);
	out.set('cache-control', 'no-store');
	out.set('x-accel-buffering', 'no');

	return new Response(res.body, { status: res.status, headers: out });
};

export const GET = proxy;
export const POST = proxy;
export const PUT = proxy;
export const PATCH = proxy;
export const DELETE = proxy;