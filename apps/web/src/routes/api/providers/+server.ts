import { addProvider, listProviders, removeProvider } from '#lib/server/providers';
import type { RequestHandler } from './$types';

export const GET = () => Response.json(listProviders());

export const POST: RequestHandler = async ({ request }) => {
	try {
		const body = await request.json();
		return Response.json({ data: addProvider(body) }, { status: 201 });
	} catch (e) {
		return Response.json({ error: String(e instanceof Error ? e.message : e) }, { status: 400 });
	}
};

export const DELETE: RequestHandler = async ({ url }) => {
	try {
		removeProvider(url.searchParams.get('id') ?? '');
		return new Response(null, { status: 204 });
	} catch (e) {
		return Response.json({ error: String(e instanceof Error ? e.message : e) }, { status: 400 });
	}
};