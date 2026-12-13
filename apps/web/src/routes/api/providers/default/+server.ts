import { setDefault } from '#lib/server/providers';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ request }) => {
	try {
		const { providerID, model } = await request.json();
		return Response.json({ data: setDefault(String(providerID), String(model)) });
	} catch (e) {
		return Response.json({ error: String(e instanceof Error ? e.message : e) }, { status: 400 });
	}
};