import type { UIMessage } from '@ai-sdk/svelte';

const KEY = 'wor:web:chat:v1';
/** Keep the transcript small enough for localStorage (a few hundred KB). */
const MAX_MESSAGES = 100;

export type SavedChat = {
	updatedAt: number;
	messages: UIMessage[];
};

export function loadChat(): UIMessage[] {
	try {
		const raw = localStorage.getItem(KEY);
		if (!raw) return [];
		const parsed = JSON.parse(raw) as SavedChat;
		return Array.isArray(parsed.messages) ? parsed.messages : [];
	} catch {
		return [];
	}
}

export function saveChat(messages: UIMessage[]): void {
	try {
		const trimmed = messages.slice(-MAX_MESSAGES);
		const payload: SavedChat = { updatedAt: Date.now(), messages: trimmed };
		localStorage.setItem(KEY, JSON.stringify(payload));
	} catch {
		// quota or private mode: keep working in memory, never break the chat
	}
}

export function clearChat(): void {
	localStorage.removeItem(KEY);
}
