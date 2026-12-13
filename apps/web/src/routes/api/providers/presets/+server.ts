import { presets } from '#lib/server/presets';
export const GET = () => Response.json({ data: presets });