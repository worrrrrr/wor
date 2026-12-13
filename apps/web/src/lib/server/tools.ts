import { tool } from 'ai';
import { z } from 'zod';
import { execFile } from 'node:child_process';
import { mkdir, readFile, readdir, rm, stat, writeFile } from 'node:fs/promises';
import { dirname, relative, resolve } from 'node:path';
import { promisify } from 'node:util';

const run = promisify(execFile);
const ROOT = resolve(process.env.AGENT_ROOT || process.cwd());
const MAX_OUT = 20000;
const SKIP = new Set(['node_modules', '.git', '.svelte-kit', 'build', 'dist']);

function inside(p: string) {
	const abs = resolve(ROOT, p);
	const rel = relative(ROOT, abs);
	if (rel.startsWith('..') || rel.includes(':')) return null;
	return abs;
}

/** Walk project files (bounded) for find/grep fallbacks. */
async function walk(dir: string, out: string[] = [], depth = 0): Promise<string[]> {
	if (depth > 8 || out.length > 2000) return out;
	let entries;
	try {
		entries = await readdir(dir, { withFileTypes: true });
	} catch {
		return out;
	}
	for (const e of entries) {
		if (SKIP.has(e.name)) continue;
		const abs = resolve(dir, e.name);
		if (e.isDirectory()) await walk(abs, out, depth + 1);
		else out.push(abs);
	}
	return out;
}

function globToRegExp(glob: string) {
	const esc = glob.replace(/[.+^${}()|[\]\\]/g, '\\$&');
	return new RegExp('^' + esc.replaceAll('**', '.*').replaceAll('*', '[^/\\\\]*').replaceAll('?', '.') + '$', 'i');
}

export const impl = {
	async listDir(path = '.') {
		const abs = inside(path);
		if (!abs) return 'DENIED: path อยู่นอก project root';
		const entries = await readdir(abs, { withFileTypes: true });
		return entries
			.slice(0, 300)
			.map((e) => (e.isDirectory() ? e.name + '/' : e.name))
			.join('\n');
	},

	async readText(path: string, offset = 1, limit = 400) {
		const abs = inside(path);
		if (!abs) return 'DENIED: path อยู่นอก project root';
		const s = await stat(abs);
		if (s.size > 2_000_000) return `DENIED: ไฟล์ใหญ่ ${s.size} bytes`;
		const lines = (await readFile(abs, 'utf8')).split(/\r?\n/);
		const slice = lines.slice(Math.max(0, offset - 1), Math.max(0, offset - 1) + limit);
		return slice.map((l, i) => `${offset + i}\t${l}`).join('\n').slice(0, MAX_OUT);
	},

	async writeText(path: string, content: string) {
		const abs = inside(path);
		if (!abs) return 'DENIED: path อยู่นอก project root';
		await mkdir(dirname(abs), { recursive: true });
		await writeFile(abs, content, 'utf8');
		return `wrote ${content.length} chars to ${path}`;
	},

	async editText(path: string, oldString: string, newString: string, replaceAll = false) {
		const abs = inside(path);
		if (!abs) return 'DENIED: path อยู่นอก project root';
		const cur = await readFile(abs, 'utf8');
		const count = cur.split(oldString).length - 1;
		if (count === 0) return 'EDIT_FAILED: ไม่พบข้อความที่ต้องการแทน';
		if (count > 1 && !replaceAll) return `EDIT_FAILED: พบ ${count} ที่ — ใส่บริบทเพิ่มหรือใช้ replaceAll`;
		const next = replaceAll ? cur.split(oldString).join(newString) : cur.replace(oldString, newString);
		await writeFile(abs, next, 'utf8');
		return `edited ${path} (${replaceAll ? count : 1} replacement)`;
	},

	async findFiles(glob: string, path = '.') {
		const abs = inside(path);
		if (!abs) return 'DENIED: path อยู่นอก project root';
		const re = globToRegExp(glob);
		const files = await walk(abs);
		const hits = files.map((f) => relative(ROOT, f).replaceAll('\\', '/')).filter((f) => re.test(f));
		return hits.slice(0, 200).join('\n') || '(ไม่พบไฟล์ที่ตรง)';
	},

	async searchText(pattern: string, path = '.', maxHits = 100) {
		const abs = inside(path);
		if (!abs) return 'DENIED: path อยู่นอก project root';
		let re: RegExp;
		try {
			re = new RegExp(pattern, 'i');
		} catch {
			return 'SEARCH_FAILED: regex ไม่ถูกต้อง';
		}
		const files = await walk(abs);
		const hits: string[] = [];
		for (const f of files) {
			if (hits.length >= maxHits) break;
			let text: string;
			try {
				const s = await stat(f);
				if (s.size > 1_000_000) continue;
				text = await readFile(f, 'utf8');
			} catch {
				continue;
			}
			text.split(/\r?\n/).forEach((line, i) => {
				if (hits.length < maxHits && re.test(line)) {
					hits.push(`${relative(ROOT, f).replaceAll('\\', '/')}:${i + 1}: ${line.slice(0, 200)}`);
				}
			});
		}
		return hits.join('\n') || '(ไม่พบ)';
	},

	async runShell(command: string) {
		try {
			const { stdout, stderr } = await run(
				'powershell',
				['-NoProfile', '-NonInteractive', '-Command', command],
				{ cwd: ROOT, timeout: 30000, maxBuffer: 1_000_000 }
			);
			return (stdout + stderr).slice(0, MAX_OUT) || '(no output)';
		} catch (e: any) {
			return `FAILED: ${e?.message ?? e}\n${(e?.stdout ?? '') + (e?.stderr ?? '')}`.slice(0, MAX_OUT);
		}
	},

	async removePath(path: string) {
		const abs = inside(path);
		if (!abs) return 'DENIED: path อยู่นอก project root';
		if (abs === ROOT) return 'DENIED: ลบ root ไม่ได้';
		await rm(abs, { recursive: true, force: true });
		return `removed ${path}`;
	}
};

export type ToolMode = 'read-only' | 'read-write' | 'full';

export const TOOL_NAMES_BY_MODE: Record<ToolMode, string[]> = {
	'read-only': ['list_dir', 'read_file', 'find_files', 'search_text'],
	'read-write': ['list_dir', 'read_file', 'find_files', 'search_text', 'write_file', 'edit_file'],
	full: [
		'list_dir',
		'read_file',
		'find_files',
		'search_text',
		'write_file',
		'edit_file',
		'run_shell',
		'delete_path'
	]
};

export function makeTools(mode: ToolMode | boolean) {
	const m: ToolMode = typeof mode === 'boolean' ? (mode ? 'full' : 'read-only') : mode;
	const canWrite = m !== 'read-only';
	const canDanger = m === 'full';
	const deny = (what: string) => `DENIED: ${what} — agent นี้เป็น ${m}`;

	return {
		list_dir: tool({
			description: 'แสดงรายชื่อไฟล์/โฟลเดอร์ใน path (relative จาก project root)',
			inputSchema: z.object({ path: z.string().default('.') }),
			execute: ({ path }) => impl.listDir(path)
		}),

		read_file: tool({
			description: 'อ่านไฟล์แบบมีเลขบรรทัด (offset เริ่มที่ 1, limit = จำนวนบรรทัด)',
			inputSchema: z.object({
				path: z.string(),
				offset: z.number().int().min(1).default(1),
				limit: z.number().int().min(1).max(1000).default(400)
			}),
			execute: ({ path, offset, limit }) => impl.readText(path, offset, limit)
		}),

		write_file: tool({
			description: 'สร้าง/เขียนทับไฟล์ (ต้องเปิด allow dangerous)',
			inputSchema: z.object({ path: z.string(), content: z.string() }),
			execute: async ({ path, content }) => (canWrite ? impl.writeText(path, content) : deny('write_file'))
		}),

		edit_file: tool({
			description: 'แทนที่ข้อความในไฟล์ ต้องตรง unique (ต้องเปิด allow dangerous)',
			inputSchema: z.object({
				path: z.string(),
				oldString: z.string(),
				newString: z.string(),
				replaceAll: z.boolean().default(false)
			}),
			execute: async ({ path, oldString, newString, replaceAll }) =>
				canWrite ? impl.editText(path, oldString, newString, replaceAll) : deny('edit_file')
		}),

		find_files: tool({
			description: 'หาไฟล์ตาม glob เช่น "src/**/*.ts"',
			inputSchema: z.object({ glob: z.string(), path: z.string().default('.') }),
			execute: ({ glob, path }) => impl.findFiles(glob, path)
		}),

		search_text: tool({
			description: 'ค้นข้อความ/regex ในไฟล์โปรเจกต์ (คืน path:line)',
			inputSchema: z.object({
				pattern: z.string(),
				path: z.string().default('.'),
				maxHits: z.number().int().min(1).max(300).default(100)
			}),
			execute: ({ pattern, path, maxHits }) => impl.searchText(pattern, path, maxHits)
		}),

		run_shell: tool({
			description: 'รัน PowerShell command ในโปรเจกต์ (ต้องเปิด allow dangerous)',
			inputSchema: z.object({ command: z.string() }),
			execute: async ({ command }) => (canDanger ? impl.runShell(command) : deny('run_shell'))
		}),

		delete_path: tool({
			description: 'ลบไฟล์/โฟลเดอร์ถาวร (ต้องเปิด allow dangerous)',
			inputSchema: z.object({ path: z.string() }),
			execute: async ({ path }) => (canDanger ? impl.removePath(path) : deny('delete_path'))
		})
	};
}