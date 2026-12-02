/**
 * Typed client for the WOR Rust HTTP API.
 *
 * All business rules live in Rust; this module only transports data and maps
 * errors for display.
 */

export interface Agent {
	id: string;
	name: string;
	instructions: string;
	created_at: number;
	updated_at: number;
}

export interface Conversation {
	id: string;
	agent_id: string;
	title: string;
	created_at: number;
	updated_at: number;
}

export type Role = 'user' | 'assistant' | 'system';

export interface Message {
	id: string;
	conversation_id: string;
	role: Role;
	content: string;
	created_at: number;
}

export type ProviderKind = 'demo' | 'open_ai_compatible';

export interface ProviderConfig {
	kind: ProviderKind;
	base_url: string | null;
	model: string | null;
}

export interface AppSettings {
	provider: ProviderConfig;
}

export interface AppEvent {
	type: string;
	[key: string]: unknown;
}

export class ApiError extends Error {
	constructor(
		message: string,
		readonly status: number,
		readonly kind: string
	) {
		super(message);
		this.name = 'ApiError';
	}
}

async function request<T>(path: string, init: RequestInit = {}): Promise<T> {
	const headers: HeadersInit = init.body ? { 'content-type': 'application/json' } : {};
	const response = await fetch(path, { ...init, headers: { ...headers, ...init.headers } });
	if (!response.ok) {
		let message = response.statusText || `HTTP ${response.status}`;
		let kind = 'http';
		try {
			const body = (await response.json()) as { error?: string; kind?: string };
			message = body.error ?? message;
			kind = body.kind ?? kind;
		} catch {
			// Non-JSON error body: keep the status text.
		}
		throw new ApiError(message, response.status, kind);
	}
	if (response.status === 204) {
		return undefined as T;
	}
	return (await response.json()) as T;
}

export function conversationsUrl(agentId?: string | null): string {
	return agentId
		? `/api/conversations?agent_id=${encodeURIComponent(agentId)}`
		: '/api/conversations';
}

export const api = {
	listAgents: () => request<Agent[]>('/api/agents'),
	createAgent: (name: string, instructions = '') =>
		request<Agent>('/api/agents', {
			method: 'POST',
			body: JSON.stringify({ name, instructions })
		}),
	listConversations: (agentId?: string | null) =>
		request<Conversation[]>(conversationsUrl(agentId)),
	createConversation: (agentId: string, title: string) =>
		request<Conversation>('/api/conversations', {
			method: 'POST',
			body: JSON.stringify({ agent_id: agentId, title })
		}),
	listMessages: (conversationId: string) =>
		request<Message[]>(`/api/conversations/${conversationId}/messages`),
	appendMessage: (conversationId: string, role: Role, content: string) =>
		request<Message>(`/api/conversations/${conversationId}/messages`, {
			method: 'POST',
			body: JSON.stringify({ role, content })
		}),
	runConversation: (conversationId: string) =>
		request<Message>(`/api/conversations/${conversationId}/run`, { method: 'POST' }),
	getSettings: () => request<AppSettings>('/api/settings'),
	updateSettings: (settings: AppSettings) =>
		request<AppSettings>('/api/settings', {
			method: 'PUT',
			body: JSON.stringify(settings)
		})
};

/** Parse one SSE payload, returning `null` for malformed data. */
export function parseAppEvent(data: string): AppEvent | null {
	try {
		const value = JSON.parse(data) as unknown;
		if (
			typeof value === 'object' &&
			value !== null &&
			typeof (value as AppEvent).type === 'string'
		) {
			return value as AppEvent;
		}
		return null;
	} catch {
		return null;
	}
}

/** Conversation touched by an event, or `null` for global events. */
export function eventConversationId(event: AppEvent): string | null {
	switch (event.type) {
		case 'conversation_created':
		case 'conversation_updated': {
			const conversation = event.conversation as Conversation | undefined;
			return conversation?.id ?? null;
		}
		case 'conversation_deleted':
			return (event.conversation_id as string | undefined) ?? null;
		case 'message_appended': {
			const message = event.message as Message | undefined;
			return message?.conversation_id ?? null;
		}
		case 'assistant_delta':
			return (event.conversation_id as string | undefined) ?? null;
		default:
			return null;
	}
}

export function roleLabel(role: Role): string {
	switch (role) {
		case 'user':
			return 'You';
		case 'assistant':
			return 'Assistant';
		case 'system':
			return 'System';
	}
}

export function errorText(error: unknown): string {
	if (error instanceof ApiError) {
		return error.message;
	}
	if (error instanceof Error) {
		return error.message;
	}
	return String(error);
}
