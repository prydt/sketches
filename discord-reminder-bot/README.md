# Discord Reminder Bot

A Discord bot that helps you stay in touch with friends by sending daily reminders to reach out to people. The bot uses a weighted algorithm to ensure you're reminded about friends you haven't contacted in a while.

## Features

- **Add/Remove Friends**: Manage your list of friends to be reminded about
- **Weighted Selection**: The longer you go without being reminded about someone, the more likely they'll be selected
- **Smart Algorithm**: Never recommends the same person two days in a row
- **Daily Reminders**: Automatically sends a DM every day at 9:00 AM UTC
- **Manual Reminders**: Get a recommendation anytime with `/remind-me`

## Tech Stack

- **Runtime**: Cloudflare Workers
- **Framework**: Hono
- **Database**: Neon PostgreSQL (via Hyperdrive)
- **ORM**: Drizzle ORM
- **Package Manager**: pnpm

## Setup

### Prerequisites

1. Discord Application (already created with ID: `1457963642174701762`)
2. Neon PostgreSQL database
3. Cloudflare account with Hyperdrive configured

### Installation

1. Install dependencies:
   ```bash
   pnpm install
   ```

2. Create a `.env` file for local development:
    ```
    DATABASE_URL=postgresql://user:password@host/database?sslmode=require&channel_binding=require
    DISCORD_BOT_TOKEN=your_bot_token_here
    DISCORD_APPLICATION_ID=your_application_id_here
    DISCORD_PUBLIC_KEY=your_public_key_here
    ```

3. Run database migrations:
    ```bash
    pnpm db:migrate
    ```

4. Register Discord commands:
    ```bash
    pnpm discord:register
    ```

5. Set the Discord credentials as Cloudflare secrets:
    ```bash
    wrangler secret put DISCORD_BOT_TOKEN
    wrangler secret put DISCORD_PUBLIC_KEY
    ```

6. Deploy to Cloudflare Workers:
    ```bash
    pnpm deploy
    ```

### Discord Bot Configuration

**Important**: This bot uses Discord's webhook-based interactions approach:
- **Public Key** (Cloudflare secret): Used to verify interaction requests from Discord
- **Bot Token** (Cloudflare secret): Only needed for registering commands and sending DMs

1. Go to the [Discord Developer Portal](https://discord.com/developers/applications/1457963642174701762)
2. Navigate to "General Information":
    - Application ID: `1457963642174701762` (already configured)
    - Public Key: Copy this and set it as a Cloudflare secret
3. Go to "Bot" and copy your Bot Token. Set both as Cloudflare secrets:
    ```bash
    wrangler secret put DISCORD_BOT_TOKEN
    wrangler secret put DISCORD_PUBLIC_KEY
    ```
4. Under "General Information":
    - Set the Interactions Endpoint URL to: `https://your-worker.workers.dev/interactions`
    - Discord will verify this endpoint using your public key
5. Under "OAuth2" > "URL Generator":
    - Select scopes: `bot`, `applications.commands`
    - Select bot permissions: `Send Messages` (for DMs)
    - Use the generated URL to invite the bot to your server

## Commands

- `/add-friend <name>` - Add a friend to your reminder list
- `/list-friends` - View all friends in your reminder list with last reminded dates
- `/remove-friend <name>` - Remove a friend from your reminder list
- `/remind-me` - Get an immediate friend recommendation

## How the Weighted Algorithm Works

The bot uses a weighted random selection algorithm:

1. Each friend has a weight based on the number of days since they were last recommended
2. The longer someone hasn't been recommended, the higher their weight
3. A friend is randomly selected with probability proportional to their weight
4. The bot ensures the same person is never recommended two days in a row

**Example**: If Friend A was last reminded 5 days ago and Friend B was last reminded 1 day ago, Friend A is 5x more likely to be selected than Friend B.

## Database Schema

```typescript
friendsTable {
  discordUserId: varchar(255) - Discord user ID
  friendName: varchar(255) - Friend's name
  lastRemindedAt: timestamp - When user was last reminded about this friend
}
```

## Scheduled Reminders

The bot runs a daily cron job at 9:00 AM UTC (configured in `wrangler.jsonc`). To change the schedule, modify the `triggers.crons` array:

```jsonc
"triggers": {
  "crons": ["0 9 * * *"]  // Format: minute hour day month day-of-week
}
```

## Development

Run locally:
```bash
pnpm dev
```

Generate new migrations after schema changes:
```bash
pnpm db:generate
```

## Scripts

- `pnpm dev` - Start local development server
- `pnpm deploy` - Deploy to Cloudflare Workers
- `pnpm db:generate` - Generate new migrations from schema
- `pnpm db:migrate` - Run pending migrations
- `pnpm discord:register` - Register Discord slash commands

## Project Structure

```
discord-reminder-bot/
├── src/
│   ├── db/
│   │   └── schema.ts        # Database schema definition
│   └── index.ts             # Main application code
├── scripts/
│   ├── migrate.ts           # Database migration script
│   └── register-commands.ts # Discord command registration
├── drizzle/                 # Generated migration files
├── wrangler.jsonc          # Cloudflare Workers config
└── package.json
```

## Environment Variables

**Local Development (.env):**
- `DATABASE_URL` - PostgreSQL connection string (for local migrations only)
- `DISCORD_BOT_TOKEN` - Discord bot token (for command registration and sending DMs)
- `DISCORD_APPLICATION_ID` - Discord application ID (for command registration)
- `DISCORD_PUBLIC_KEY` - Discord public key (for signature verification)

**Production (Cloudflare Secrets):**
- `DISCORD_BOT_TOKEN` - Bot token for Discord API calls
- `DISCORD_PUBLIC_KEY` - Public key for verifying Discord interactions

## Discord Credentials

This bot uses two types of Discord credentials, both stored as Cloudflare secrets:

1. **Public Key**:
   - Stored as Cloudflare secret `DISCORD_PUBLIC_KEY`
   - Used to verify that interaction requests actually come from Discord
   - Retrieved from Discord Developer Portal > General Information

2. **Bot Token**:
   - Stored as Cloudflare secret `DISCORD_BOT_TOKEN`
   - For local development, also stored in `.env`
   - Only used for:
     - Registering slash commands (`scripts/register-commands.ts`)
     - Sending daily reminder DMs (`src/index.ts` scheduled handler)
   - **Never** exposed in the code or logs

## Cloudflare Bindings & Secrets

- `HYPERDRIVE` - Hyperdrive binding for database connection (ID: `794258287b6e433e8d22a17640d44599`)
- `DISCORD_BOT_TOKEN` - Bot token for Discord API calls (set as Cloudflare secret)
- `DISCORD_PUBLIC_KEY` - Public key for verifying Discord interactions (set as Cloudflare secret)

## License

Private
