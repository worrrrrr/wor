import { createChat, listChats } from '#lib/server/chats';
import type { RequestHandler } from './$types';

export const GET = () => Response.json({ data: listChats() });

export const POST: RequestHandler = async ({ request }) => {
	try {
		const body = await request.json();
		return Response.json({ data: createChat(body) }, { status: 201 });
	} catch (error) {
		return Response.json({ error: String(error instanceof Error ? error.message : error) }, { status: 400 });
	}
};