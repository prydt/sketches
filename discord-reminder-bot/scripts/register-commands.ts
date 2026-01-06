// Script to register Discord slash commands
// Run with: DISCORD_BOT_TOKEN=your_token pnpm tsx scripts/register-commands.ts
// The bot token is only needed for registering commands, not for handling interactions

import 'dotenv/config';

const DISCORD_APPLICATION_ID = process.env.DISCORD_APPLICATION_ID;
const DISCORD_BOT_TOKEN = process.env.DISCORD_BOT_TOKEN;

if (!DISCORD_BOT_TOKEN) {
	console.error('Please provide DISCORD_BOT_TOKEN environment variable');
	console.error('Get this from Discord Developer Portal > Bot > Token');
	process.exit(1);
}

const commands = [
	{
		name: 'add-friend',
		description: 'Add a friend to your reminder list',
		options: [
			{
				name: 'name',
				description: 'The name of your friend',
				type: 3, // STRING type
				required: true,
			},
		],
	},
	{
		name: 'list-friends',
		description: 'List all friends in your reminder list',
	},
	{
		name: 'remove-friend',
		description: 'Remove a friend from your reminder list',
		options: [
			{
				name: 'name',
				description: 'The name of the friend to remove',
				type: 3, // STRING type
				required: true,
			},
		],
	},
	{
		name: 'remind-me',
		description: 'Get a friend recommendation right now',
	},
];

async function registerCommands() {
	const url = `https://discord.com/api/v10/applications/${DISCORD_APPLICATION_ID}/commands`;

	try {
		const response = await fetch(url, {
			method: 'PUT',
			headers: {
				Authorization: `Bot ${DISCORD_BOT_TOKEN}`,
				'Content-Type': 'application/json',
			},
			body: JSON.stringify(commands),
		});

		if (!response.ok) {
			const error = await response.text();
			console.error('Failed to register commands:', error);
			process.exit(1);
		}

		const data = await response.json();
		console.log('Successfully registered commands:');
		console.log(JSON.stringify(data, null, 2));
	} catch (error) {
		console.error('Error registering commands:', error);
		process.exit(1);
	}
}

registerCommands();
