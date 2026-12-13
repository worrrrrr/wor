import { Chat, type UIMessage } from '@ai-sdk/svelte';
import { DirectChatTransport, ToolLoopAgent } from 'ai';
import { createOllama } from 'ai-sdk-ollama';

export type Settings = {
	baseUrl: string;
	model: string;
	instructions: string;
};

export const DEFAULT_SETTINGS: Settings = {
	baseUrl: 'http://127.0.0.1:11434',
	model: 'lfm3:1.7b',
	instructions:
		'You are a local personal assistant running on this machine. Be concise and honest. If you do not know, say so instead of guessing.'
};

const KEY = 'wor:web:settings:v1';

export function loadSettings(): Settings {
	try {
		const raw = JSON.parse(localStorage.getItem(KEY) ?? '{}') as Partial<Settings>;
		return { ...DEFAULT_SETTINGS, ...raw };
	} catch {
		return { ...DEFAULT_SETTINGS };
	}
}

export function saveSettings(s: Settings): void {
	localStorage.setItem(KEY, JSON.stringify(s));
}

/**
 * Everything runs in the browser: the model talks to Ollama directly from the
 * page, no SvelteKit server route and no API key involved.
 */
export function makeChat(
	s: Settings,
	options: { messages?: UIMessage[]; onFinish?: (messages: UIMessage[]) => void } = {}
): Chat<UIMessage> {
	const ollama = createOllama({ baseURL: s.baseUrl });
	const agent = new ToolLoopAgent({
		model: ollama(s.model),
		instructions: s.instructions
	});
	const init = {
		transport: new DirectChatTransport({ agent }),
		messages: options.messages ?? [],
		onFinish: options.onFinish ? ({ messages }: { messages: UIMessage[] }) => options.onFinish?.(messages) : undefined
	};
	// The SDK ties UI_MESSAGE to the transport's tool set (never/{}), which does not
	// unify with the default UIMessage. The shapes are identical at runtime.
	return new Chat(init as never) as Chat<UIMessage>;
}

/** Ollama exposes installed models on GET {baseUrl}/api/tags. */
export async function listModels(baseUrl: string): Promise<string[]> {
	const res = await fetch(`${baseUrl}/api/tags`);
	if (!res.ok) throw new Error(`HTTP ${res.status}`);
	const data = (await res.json()) as { models?: { name: string }[] };
	return (data.models ?? []).map((m) => m.name);
}

/** UIMessage -> plain text, for rendering and the transcript export. */
export function messageText(message: { parts?: { type: string; text?: string }[] }): string {
	return (message.parts ?? [])
		.filter((p) => p.type === 'text' && typeof p.text === 'string')
		.map((p) => p.text)
		.join('');
}
