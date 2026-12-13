export type Preset = {
	id: string;
	name: string;
	type: 'ollama' | 'openai';
	baseURL: string;
	keyUrl?: string;
	hint?: string;
};

export const presets: Preset[] = [
	{
		id: 'ollama',
		name: 'Ollama (local)',
		type: 'ollama',
		baseURL: 'http://127.0.0.1:11434',
		hint: 'ไม่ต้องใช้คีย์ — ต้องรัน ollama ในเครื่อง'
	},
	{
		id: 'zen',
		name: 'OpenCode Zen',
		type: 'openai',
		baseURL: 'https://opencode.ai/zen/v1',
		keyUrl: 'https://opencode.ai/console',
		hint: 'มีโมเดล *-free'
	},
	{
		id: 'openrouter',
		name: 'OpenRouter',
		type: 'openai',
		baseURL: 'https://openrouter.ai/api/v1',
		keyUrl: 'https://openrouter.ai/keys',
		hint: 'โมเดล :free ~50 req/วัน'
	},
	{
		id: 'google',
		name: 'Google AI Studio',
		type: 'openai',
		baseURL: 'https://generativelanguage.googleapis.com/v1beta/openai',
		keyUrl: 'https://aistudio.google.com/apikey',
		hint: 'Gemini free tier'
	},
	{
		id: 'groq',
		name: 'Groq',
		type: 'openai',
		baseURL: 'https://api.groq.com/openai/v1',
		keyUrl: 'https://console.groq.com/keys',
		hint: 'free tier รายวัน'
	},
	{
		id: 'cerebras',
		name: 'Cerebras',
		type: 'openai',
		baseURL: 'https://api.cerebras.ai/v1',
		keyUrl: 'https://cloud.cerebras.ai',
		hint: 'free tier'
	},
	{
		id: 'github',
		name: 'GitHub Models',
		type: 'openai',
		baseURL: 'https://models.github.ai/inference',
		keyUrl: 'https://github.com/settings/tokens',
		hint: 'ใช้ PAT'
	},
	{
		id: 'custom',
		name: 'อื่น ๆ (กำหนด baseURL เอง)',
		type: 'openai',
		baseURL: '',
		hint: 'ต้องเป็น OpenAI-compatible /v1'
	}
];