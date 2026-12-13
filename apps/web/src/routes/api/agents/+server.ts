import { addAgent, listAgents, removeAgent } from '#lib/server/agents';
import type { RequestHandler } from './$types';

export const GET = () => Response.json(listAgents());

export const POST: RequestHandler = async ({ request }) => {
	try {
		return Response.json({ data: addAgent(await request.json()) }, { status: 201 });
	} catch (e) {
		return Response.json({ error: String(e instanceof Error ? e.message : e) }, { status: 400 });
	}
};

export const DELETE: RequestHandler = async ({ url }) => {
	try {
		removeAgent(url.searchParams.get('id') ?? '');
		return new Response(null, { status: 204 });
	} catch (e) {
		return Response.json({ error: String(e instanceof Error ? e.message : e) }, { status: 400 });
	}
};