import { Hono } from "hono";
import { drizzle } from "drizzle-orm/node-postgres";
import { Pool } from "pg";
import {
	verifyKey,
	InteractionType,
	InteractionResponseType,
} from "discord-interactions";
import { friendsTable } from "./db/schema";
import { eq, and } from "drizzle-orm";

type Bindings = {
	HYPERDRIVE: Hyperdrive;
	DISCORD_BOT_TOKEN: string;
	DISCORD_PUBLIC_KEY: string;
};

const app = new Hono<{ Bindings: Bindings }>();

// Verify Discord request signature
async function verifyDiscordRequest(
	request: Request,
	env: Bindings,
): Promise<boolean> {
	const signature = request.headers.get("X-Signature-Ed25519");
	const timestamp = request.headers.get("X-Signature-Timestamp");

	if (!signature || !timestamp) {
		return false;
	}

	const body = await request.clone().text();
	return verifyKey(body, signature, timestamp, env.DISCORD_PUBLIC_KEY);
}

// Weighted random selection algorithm
function selectFriendWeighted(
	friends: Array<{ friendName: string; lastRemindedAt: Date }>,
	lastRecommendedFriend: string | null,
): string | null {
	if (friends.length === 0) return null;
	if (friends.length === 1) return friends[0].friendName;

	const now = new Date();
	const DAY_IN_MS = 24 * 60 * 60 * 1000;

	// Calculate weights based on days since last reminded
	const friendsWithWeights = friends
		.filter((f) => f.friendName !== lastRecommendedFriend) // Never recommend same person two days in a row
		.map((friend) => {
			const daysSince = Math.max(
				1,
				Math.floor(
					(now.getTime() - friend.lastRemindedAt.getTime()) / DAY_IN_MS,
				),
			);
			return {
				friendName: friend.friendName,
				weight: daysSince,
			};
		});

	// If all friends were filtered out (shouldn't happen but safety check)
	if (friendsWithWeights.length === 0) {
		return friends[0].friendName;
	}

	// Calculate total weight
	const totalWeight = friendsWithWeights.reduce((sum, f) => sum + f.weight, 0);

	// Select random friend based on weights
	let random = Math.random() * totalWeight;
	for (const friend of friendsWithWeights) {
		random -= friend.weight;
		if (random <= 0) {
			return friend.friendName;
		}
	}

	return friendsWithWeights[0].friendName;
}

// Discord interactions endpoint
app.post("/interactions", async (c) => {
	const isValid = await verifyDiscordRequest(c.req.raw, c.env);

	if (!isValid) {
		return c.text("Invalid request signature", 401);
	}

	const interaction = await c.req.json();

	// Handle PING
	if (interaction.type === InteractionType.PING) {
		return c.json({ type: InteractionResponseType.PONG });
	}

	// Handle APPLICATION_COMMAND
	if (interaction.type === InteractionType.APPLICATION_COMMAND) {
		const pool = new Pool({
			connectionString: c.env.HYPERDRIVE.connectionString,
		});
		const db = drizzle(pool);

		try {
			const commandName = interaction.data.name;
			const userId = interaction.member?.user?.id || interaction.user?.id;

			if (!userId) {
				return c.json({
					type: InteractionResponseType.CHANNEL_MESSAGE_WITH_SOURCE,
					data: { content: "Could not identify user." },
				});
			}

			switch (commandName) {
				case "add-friend": {
					const friendName = interaction.data.options[0].value;

					// Insert friend with current date as lastRemindedAt
					await db.insert(friendsTable).values({
						discordUserId: userId,
						friendName: friendName,
						lastRemindedAt: new Date(),
					});

					return c.json({
						type: InteractionResponseType.CHANNEL_MESSAGE_WITH_SOURCE,
						data: {
							content: `Added **${friendName}** to your friend reminder list!`,
						},
					});
				}

				case "list-friends": {
					const friends = await db
						.select()
						.from(friendsTable)
						.where(eq(friendsTable.discordUserId, userId));

					if (friends.length === 0) {
						return c.json({
							type: InteractionResponseType.CHANNEL_MESSAGE_WITH_SOURCE,
							data: {
								content:
									"You have no friends in your reminder list yet. Use `/add-friend` to add one!",
							},
						});
					}

					const friendsList = friends
						.map(
							(f) =>
								`• **${f.friendName}** (last reminded: ${f.lastRemindedAt.toLocaleDateString()})`,
						)
						.join("\n");

					return c.json({
						type: InteractionResponseType.CHANNEL_MESSAGE_WITH_SOURCE,
						data: { content: `**Your Friends:**\n${friendsList}` },
					});
				}

				case "remove-friend": {
					const friendName = interaction.data.options[0].value;

					const result = await db
						.delete(friendsTable)
						.where(
							and(
								eq(friendsTable.discordUserId, userId),
								eq(friendsTable.friendName, friendName),
							),
						);

					return c.json({
						type: InteractionResponseType.CHANNEL_MESSAGE_WITH_SOURCE,
						data: {
							content: `Removed **${friendName}** from your friend reminder list.`,
						},
					});
				}

				case "remind-me": {
					// Get all friends for this user
					const friends = await db
						.select()
						.from(friendsTable)
						.where(eq(friendsTable.discordUserId, userId));

					if (friends.length === 0) {
						return c.json({
							type: InteractionResponseType.CHANNEL_MESSAGE_WITH_SOURCE,
							data: {
								content:
									"You have no friends in your reminder list yet. Use `/add-friend` to add some!",
							},
						});
					}

					// Get last recommended friend (most recently reminded)
					const lastReminded = friends.reduce((latest, friend) =>
						!latest || friend.lastRemindedAt > latest.lastRemindedAt
							? friend
							: latest,
					);

					const selectedFriend = selectFriendWeighted(
						friends,
						// Only exclude if reminded today
						new Date().toDateString() ===
							lastReminded.lastRemindedAt.toDateString()
							? lastReminded.friendName
							: null,
					);

					if (!selectedFriend) {
						return c.json({
							type: InteractionResponseType.CHANNEL_MESSAGE_WITH_SOURCE,
							data: {
								content: "Could not select a friend to remind you about.",
							},
						});
					}

					// Update the last reminded date
					await db
						.update(friendsTable)
						.set({ lastRemindedAt: new Date() })
						.where(
							and(
								eq(friendsTable.discordUserId, userId),
								eq(friendsTable.friendName, selectedFriend),
							),
						);

					return c.json({
						type: InteractionResponseType.CHANNEL_MESSAGE_WITH_SOURCE,
						data: {
							content: `💭 Hey! Maybe reach out to **${selectedFriend}** today!`,
						},
					});
				}

				default:
					return c.json({
						type: InteractionResponseType.CHANNEL_MESSAGE_WITH_SOURCE,
						data: { content: "Unknown command" },
					});
			}
		} finally {
			await pool.end();
		}
	}

	return c.text("Unknown interaction type", 400);
});

app.get("/", (c) => c.text("Discord Reminder Bot is running!"));

// Scheduled event handler for daily reminders
async function sendDailyReminders(env: Bindings) {
	const pool = new Pool({ connectionString: env.HYPERDRIVE.connectionString });
	const db = drizzle(pool);

	try {
		console.log("[Scheduled] Starting daily reminder task");
		// Get all unique Discord user IDs
		const allFriends = await db.select().from(friendsTable);
		const userIds = [...new Set(allFriends.map((f) => f.discordUserId))];
		console.log(
			`[Scheduled] Found ${userIds.length} unique users with ${allFriends.length} total friends`,
		);

		for (const userId of userIds) {
			console.log(`[Scheduled] Processing user ${userId}`);
			// Get all friends for this user
			const friends = allFriends.filter((f) => f.discordUserId === userId);

			if (friends.length === 0) {
				console.log(`[Scheduled] User ${userId} has no friends, skipping`);
				continue;
			}

			// Get last recommended friend (most recently reminded)
			const lastReminded = friends.reduce((latest, friend) =>
				!latest || friend.lastRemindedAt > latest.lastRemindedAt
					? friend
					: latest,
			);

			const selectedFriend = selectFriendWeighted(
				friends,
				// Only exclude if reminded today
				new Date().toDateString() === lastReminded.lastRemindedAt.toDateString()
					? lastReminded.friendName
					: null,
			);

			if (!selectedFriend) {
				console.log(
					`[Scheduled] No friend selected for user ${userId}, skipping`,
				);
				continue;
			}
			console.log(
				`[Scheduled] Selected friend "${selectedFriend}" for user ${userId}`,
			);

			// Update the last reminded date
			await db
				.update(friendsTable)
				.set({ lastRemindedAt: new Date() })
				.where(
					and(
						eq(friendsTable.discordUserId, userId),
						eq(friendsTable.friendName, selectedFriend),
					),
				);
			console.log(
				`[Scheduled] Updated lastRemindedAt for user ${userId}, friend "${selectedFriend}"`,
			);

			// Send DM to user via Discord API
			try {
				// Create DM channel
				const dmChannelResponse = await fetch(
					"https://discord.com/api/v10/users/@me/channels",
					{
						method: "POST",
						headers: {
							Authorization: `Bot ${env.DISCORD_BOT_TOKEN}`,
							"Content-Type": "application/json",
						},
						body: JSON.stringify({
							recipient_id: userId,
						}),
					},
				);

				const dmChannel = (await dmChannelResponse.json()) as { id: string };
				console.log(
					`[Scheduled] Created DM channel ${dmChannel.id} for user ${userId}`,
				);

				// Send message
				await fetch(
					`https://discord.com/api/v10/channels/${dmChannel.id}/messages`,
					{
						method: "POST",
						headers: {
							Authorization: `Bot ${env.DISCORD_BOT_TOKEN}`,
							"Content-Type": "application/json",
						},
						body: JSON.stringify({
							content: `💭 Daily Reminder: Maybe reach out to **${selectedFriend}** today!`,
						}),
					},
				);
				console.log(
					`[Scheduled] Sent reminder to user ${userId} about friend "${selectedFriend}"`,
				);
			} catch (error) {
				console.error(
					`[Scheduled] Failed to send DM to user ${userId}:`,
					error,
				);
			}
		}
		console.log("[Scheduled] Daily reminder task completed");
	} finally {
		await pool.end();
	}
}

export default {
	fetch: app.fetch,
	async scheduled(
		controller: ScheduledController,
		env: Bindings,
		ctx: ExecutionContext,
	) {
		ctx.waitUntil(sendDailyReminders(env));
	},
} satisfies ExportedHandler<Bindings>;
