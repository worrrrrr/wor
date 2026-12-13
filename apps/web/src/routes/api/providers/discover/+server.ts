import { presets } from '#lib/server/presets';
import type { RequestHandler } from './$types';

type Body = { presetID?: string; baseURL?: string; apiKey?: string };

export const POST: RequestHandler = async ({ request }) => {
	const body = (await request.json()) as Body;
	const preset = presets.find((p) => p.id === body.presetID);
	const base = (preset?.baseURL || body.baseURL || '').replace(/\/+$/, '');

	if (!/^https?:\/\//.test(base)) {
		return Response.json({ error: 'baseURL ต้องเริ่มด้วย http(s)://' }, { status: 400 });
	}

	const headers: Record<string, string> = { accept: 'application/json' };
	if (body.apiKey) headers.authorization = `Bearer ${body.apiKey}`;

	const tryUrls =
		preset?.type === 'ollama'
			? [`${base}/v1/models`, `${base}/api/tags`]
			: [`${base}/models`];

	let lastErr = '';
	for (const url of tryUrls) {
		try {
			const r = await fetch(url, { headers, signal: AbortSignal.timeout(15000) });
			if (!r.ok) {
				lastErr = `${r.status} ${(await r.text()).slice(0, 200)}`;
				continue;
			}
			const j: any = await r.json();
			const raw = j?.data ?? j?.models ?? j ?? [];
			const ids: string[] = (Array.isArray(raw) ? raw : [])
				.map((m: any) => m?.id ?? m?.name ?? m?.model ?? '')
				.filter((s: string) => typeof s === 'string' && s)
				.map((s: string) => s.replace(/^models\//, ''));
			const isFree = (s: string) => /free/i.test(s);
			const models = [...new Set(ids)]
				.sort((a, b) => Number(isFree(b)) - Number(isFree(a)) || a.localeCompare(b))
				.slice(0, 400);
			if (models.length) return Response.json({ data: models });
			lastErr = 'ไม่พบ model ในคำตอบ';
		} catch (e) {
			lastErr = String(e instanceof Error ? e.message : e);
		}
	}

	return Response.json({ error: `ดึง models ไม่สำเร็จ: ${lastErr}` }, { status: 502 });
};