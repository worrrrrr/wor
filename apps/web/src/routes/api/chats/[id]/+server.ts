import { appendMessage, deleteChat, getChat, updateChat } from '#lib/server/chats';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = ({ params }) => {
	const chat = getChat(params.id);
	return chat ? Response.json({ data: chat }) : Response.json({ error: 'ไม่พบ chat' }, { status: 404 });
};

export const PATCH: RequestHandler = async ({ params, request }) => {
	try {
		const body = (await request.json()) as {
			message?: { role: 'user' | 'assistant'; content: string };
			title?: string;
			agentID?: string;
			providerID?: string;
			model?: string;
		};
		if (body.message) return Response.json({ data: appendMessage(params.id, body.message) });
		return Response.json({ data: updateChat(params.id, body) });
	} catch (error) {
		return Response.json({ error: String(error instanceof Error ? error.message : error) }, { status: 400 });
	}
};

export const DELETE: RequestHandler = ({ params }) => {
	deleteChat(params.id);
	return new Response(null, { status: 204 });
};