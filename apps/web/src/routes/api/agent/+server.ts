import { ollama } from 'ai-sdk-ollama';
import { createOpenAICompatible } from '@ai-sdk/openai-compatible';
import { stepCountIs, streamText } from 'ai';
import { makeTools } from '#lib/server/tools';
import { getProvider, listProviders } from '#lib/server/providers';
import { getAgent } from '#lib/server/agents';
import type { RequestHandler } from './$types';

const DEFAULT_SYSTEM = `You are a coding agent working inside a local project.
Use the tools to inspect and change files. Prefer list_dir/read_file before writing.
Reply in the user's language, short and concrete.`;

function resolveModel(providerID?: string, modelID?: string) {
	const fallback = listProviders().default;
	const p = getProvider(providerID || fallback.providerID);
	const model = modelID || p?.models[0] || fallback.model;

	if (!p || p.type === 'ollama') {
		return { language: ollama(model), label: `ollama/${model}` };
	}

	if (!p.baseURL) throw new Error(`provider ${p.id} ยังไม่ได้ตั้ง baseURL`);

	const compatible = createOpenAICompatible({
		name: p.id,
		baseURL: p.baseURL,
		apiKey: p.apiKey
	});
	return { language: compatible(model), label: `${p.id}/${model}` };
}

export const POST: RequestHandler = async ({ request }) => {
	const body = (await request.json()) as {
		messages?: any[];
		agentID?: string;
		providerID?: string;
		model?: string;
	};

	const agent = body.agentID ? getAgent(body.agentID) : undefined;

	const { language, label } = resolveModel(
		body.providerID || agent?.providerID,
		body.model || agent?.model
	);
	console.log('[agent]', agent?.id ?? '(none)', '->', label);

	const result = streamText({
		model: language,
		system: agent?.prompt || DEFAULT_SYSTEM,
		messages: (body.messages ?? []) as any,
		tools: makeTools(agent?.mode ?? 'read-only'),
		stopWhen: stepCountIs(8),
		abortSignal: request.signal,
		onStepFinish: (step) => {
			for (const call of step.toolCalls ?? []) {
				console.log('[tool]', call.toolName, JSON.stringify(call.input).slice(0, 200));
			}
		}
	});

	const encoder = new TextEncoder();
	const stream = new ReadableStream({
		async start(controller) {
			try {
				for await (const chunk of result.textStream) {
					controller.enqueue(encoder.encode(chunk));
				}
			} catch (streamError) {
				controller.enqueue(encoder.encode(`
[error] ${String(streamError)}`));
			} finally {
				controller.close();
			}
		}
	});

	return new Response(stream, { headers: { 'content-type': 'text/plain; charset=utf-8' } });
};
