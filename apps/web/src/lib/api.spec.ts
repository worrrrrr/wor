import { describe, expect, it } from 'vitest';
import {
	conversationsUrl,
	eventConversationId,
	parseAppEvent,
	roleLabel,
	type Conversation,
	type Message
} from './api';

describe('conversationsUrl', () => {
	it('omits the query when no agent is selected', () => {
		expect(conversationsUrl(null)).toBe('/api/conversations');
		expect(conversationsUrl()).toBe('/api/conversations');
	});

	it('encodes the agent id', () => {
		expect(conversationsUrl('a b')).toBe('/api/conversations?agent_id=a%20b');
	});
});

describe('parseAppEvent', () => {
	it('accepts tagged server events', () => {
		expect(parseAppEvent('{"type":"assistant_delta","delta":"hi"}')).toEqual({
			type: 'assistant_delta',
			delta: 'hi'
		});
	});

	it('rejects malformed or untagged payloads', () => {
		expect(parseAppEvent('not json')).toBeNull();
		expect(parseAppEvent('{"delta":"hi"}')).toBeNull();
		expect(parseAppEvent('null')).toBeNull();
	});
});

describe('eventConversationId', () => {
	const conversation: Conversation = {
		id: 'conversation-1',
		agent_id: 'agent-1',
		title: 'Chat',
		created_at: 0,
		updated_at: 0
	};
	const message: Message = {
		id: 'message-1',
		conversation_id: 'conversation-1',
		role: 'user',
		content: 'hello',
		created_at: 0
	};

	it('maps conversation events', () => {
		expect(eventConversationId({ type: 'conversation_created', conversation })).toBe(
			'conversation-1'
		);
		expect(eventConversationId({ type: 'conversation_deleted', conversation_id: 'c' })).toBe('c');
	});

	it('maps message and delta events', () => {
		expect(eventConversationId({ type: 'message_appended', message })).toBe('conversation-1');
		expect(
			eventConversationId({ type: 'assistant_delta', conversation_id: 'conversation-1' })
		).toBe('conversation-1');
	});

	it('ignores global events', () => {
		expect(eventConversationId({ type: 'settings_updated' })).toBeNull();
	});
});

describe('roleLabel', () => {
	it('labels every role', () => {
		expect(roleLabel('user')).toBe('You');
		expect(roleLabel('assistant')).toBe('Assistant');
		expect(roleLabel('system')).toBe('System');
	});
});
