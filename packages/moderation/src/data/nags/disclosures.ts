import { defineMessages } from '@modrinth/ui'

import type { NagDefinitions } from './types.ts'

const messages = defineMessages({
	aiRequiredTitle: {
		id: 'nags.ai-disclosure-required.title',
		defaultMessage: 'Mark as AI-generated',
	},
	aiRequired: {
		id: 'nags.ai-disclosure-required.description',
		defaultMessage:
			'Modsynth only accepts AI-generated projects. Turn on the "Contains AI-generated content" disclosure before submitting for review.',
	},
	checkTitle: { id: 'nags.check-disclosures.title', defaultMessage: 'Review disclosures' },
	check: {
		id: 'nags.check-disclosures.description',
		defaultMessage:
			'Make sure users are aware of any important details by filling in content disclosures that apply to your {type}.',
	},
	formattingTitle: {
		id: 'nags.disclosures-special-formatting.title',
		defaultMessage: 'Fix disclosure formatting',
	},
	formatting: {
		id: 'nags.disclosures-special-formatting.description',
		defaultMessage:
			'Content disclosures should not contain HTML, since they can only display inline Markdown and plain text.',
	},
})

export const disclosureNags = {
	'ai-disclosure-required': {
		title: messages.aiRequiredTitle,
		description: messages.aiRequired,
		destination: 'disclosures',
	},
	'check-disclosures': {
		title: messages.checkTitle,
		description: messages.check,
		destination: 'disclosures',
	},
	'disclosures-special-formatting': {
		title: messages.formattingTitle,
		description: messages.formatting,
		destination: 'disclosures',
	},
} satisfies NagDefinitions
