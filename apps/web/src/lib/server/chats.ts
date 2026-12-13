import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';

export type ChatMessage = { role: 'user' | 'assistant'; content: string; at: number };

export type Chat = {
	id: string;
	title: string;
	agentID: string;
	providerID: string;
	model: string;
	createdAt: number;
	updatedAt: number;
	messages: ChatMessage[];
};

type Store = { chats: Chat[] };

const FILE = resolve(process.env.USERPROFILE ?? process.env.HOME ?? '.', '.wor-ui/chats.json');

function read(): Store {
	if (!existsSync(FILE)) return { chats: [] };
	try {
		const store = JSON.parse(readFileSync(FILE, 'utf8')) as Store;
		if (!Array.isArray(store.chats)) return { chats: [] };
		return store;
	} catch {
		return { chats: [] };
	}
}

function write(store: Store) {
	mkdirSync(dirname(FILE), { recursive: true });
	writeFileSync(FILE, JSON.stringify(store, null, 2), 'utf8');
}

function newID() {
	return `chat_${Date.now().toString(36)}${Math.random().toString(36).slice(2, 8)}`;
}

export function listChats() {
	return read()
		.chats.slice()
		.sort((left, right) => right.updatedAt - left.updatedAt)
		.map((chat) => ({
			id: chat.id,
			title: chat.title,
			agentID: chat.agentID,
			model: chat.model,
			updatedAt: chat.updatedAt,
			messageCount: chat.messages.length
		}));
}

export function getChat(id: string) {
	return read().chats.find((chat) => chat.id === id) ?? null;
}

export function createChat(input: {
	title?: string;
	agentID?: string;
	providerID?: string;
	model?: string;
	message?: Omit<ChatMessage, 'at'>;
}) {
	const store = read();
	const now = Date.now();
	const chat: Chat = {
		id: newID(),
		title: (input.title ?? input.message?.content ?? 'New chat').slice(0, 80),
		agentID: input.agentID ?? '',
		providerID: input.providerID ?? '',
		model: input.model ?? '',
		createdAt: now,
		updatedAt: now,
		messages: input.message ? [{ ...input.message, at: now }] : []
	};
	store.chats.push(chat);
	write(store);
	return chat;
}

export function appendMessage(id: string, message: Omit<ChatMessage, 'at'>) {
	const store = read();
	const chat = store.chats.find((entry) => entry.id === id);
	if (!chat) throw new Error('ไม่พบ chat');
	chat.messages.push({ ...message, at: Date.now() });
	chat.updatedAt = Date.now();
	if (message.role === 'user' && chat.messages.filter((entry) => entry.role === 'user').length === 1) {
		chat.title = message.content.slice(0, 80);
	}
	write(store);
	return chat;
}

export function updateChat(id: string, patch: { title?: string; agentID?: string; providerID?: string; model?: string }) {
	const store = read();
	const chat = store.chats.find((entry) => entry.id === id);
	if (!chat) throw new Error('ไม่พบ chat');
	Object.assign(chat, patch, { updatedAt: Date.now() });
	write(store);
	return chat;
}

export function deleteChat(id: string) {
	const store = read();
	store.chats = store.chats.filter((entry) => entry.id !== id);
	write(store);
}